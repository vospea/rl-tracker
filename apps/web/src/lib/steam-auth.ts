import "server-only";
import { createAuthEndpoint, getSessionFromCtx } from "better-auth/api";
import { setSessionCookie } from "better-auth/cookies";
import type { BetterAuthPlugin } from "better-auth";
import { randomBytes } from "node:crypto";
import { z } from "zod";
import { db } from "@/lib/db";

/**
 * "Sign in with Steam" for better-auth.
 *
 * Steam only offers OpenID 2.0 (not OAuth), so this is a small custom plugin:
 *   GET /api/auth/steam/sign-in?callbackURL=/&link=1  -> redirect to Steam
 *   GET /api/auth/steam/callback                     -> verify, sign in, redirect
 *
 * Signing in proves the SteamID64, which is exactly the in-game ID Rocket
 * League reports for Steam players ("Steam|<id>|0"), so it is stored as a
 * verified PlayerAccount.
 */

const STEAM_OPENID = "https://steamcommunity.com/openid/login";
const OPENID_NS = "http://specs.openid.net/auth/2.0";
const CLAIMED_ID = /^https:\/\/steamcommunity\.com\/openid\/id\/(\d{17})$/;
const STATE_COOKIE = "rlt_steam_state";
const STATE_TTL_S = 600;
/** Fields that must be covered by Steam's signature. */
const MUST_BE_SIGNED = ["claimed_id", "identity", "return_to", "response_nonce", "op_endpoint"];

type StatePayload = { state: string; callbackURL: string; linkUserId: string | null };

/** Only same-site paths; anything else falls back to "/". */
function safePath(v: string | undefined, fallback = "/") {
  return v && v.startsWith("/") && !v.startsWith("//") && !v.includes("\\") ? v : fallback;
}

export const steamPlayerId = (steamId: string) => `Steam|${steamId}|0`;

async function fetchSteamProfile(steamId: string): Promise<{ name: string | null; image: string | null } | null> {
  const key = process.env.STEAM_API_KEY;
  try {
    if (key) {
      const url = new URL("https://api.steampowered.com/ISteamUser/GetPlayerSummaries/v2/");
      url.searchParams.set("key", key);
      url.searchParams.set("steamids", steamId);
      const res = await fetch(url, { signal: AbortSignal.timeout(5000) });
      const body = (await res.json()) as {
        response?: { players?: { personaname?: string; avatarfull?: string }[] };
      };
      const p = body.response?.players?.[0];
      if (p) return { name: p.personaname ?? null, image: p.avatarfull ?? null };
    }
    // No key (or no result): the public profile XML needs none.
    const res = await fetch(`https://steamcommunity.com/profiles/${steamId}?xml=1`, {
      signal: AbortSignal.timeout(5000),
    });
    const xml = await res.text();
    const field = (tag: string) =>
      xml.match(new RegExp(`<${tag}>\\s*(?:<!\\[CDATA\\[([\\s\\S]*?)\\]\\]>|([^<]*))\\s*</${tag}>`))?.slice(1).find(Boolean)?.trim() || null;
    const name = field("steamID");
    const image = field("avatarFull");
    return name ? { name, image: image?.startsWith("https://") ? image : null } : null;
  } catch {
    return null;
  }
}

/** Asks Steam whether the assertion it sent back is genuine (and unused). */
async function verifyWithSteam(params: Record<string, string>) {
  const body = new URLSearchParams();
  for (const [k, v] of Object.entries(params)) if (k.startsWith("openid.")) body.set(k, v);
  body.set("openid.mode", "check_authentication");
  const res = await fetch(STEAM_OPENID, {
    method: "POST",
    headers: { "Content-Type": "application/x-www-form-urlencoded" },
    body,
    signal: AbortSignal.timeout(10_000),
  });
  const text = await res.text();
  return res.ok && /^is_valid:true$/m.test(text);
}

/** Marks Steam|<id>|0 as this user's verified in-game ID (taking over a mere claim). */
async function verifyPlayerAccount(userId: string, steamId: string, name: string) {
  const primaryId = steamPlayerId(steamId);
  await db.playerAccount.upsert({
    where: { primaryId },
    create: { primaryId, platform: "Steam", name, userId, verified: true },
    update: { userId, verified: true },
  });
}

export function steamAuth(): BetterAuthPlugin {
  return {
    id: "steam",
    endpoints: {
      steamSignIn: createAuthEndpoint(
        "/steam/sign-in",
        {
          method: "GET",
          query: z.object({ callbackURL: z.string().optional(), link: z.string().optional() }),
        },
        async (ctx) => {
          const callbackURL = safePath(ctx.query.callbackURL);
          let linkUserId: string | null = null;
          if (ctx.query.link) {
            const session = await getSessionFromCtx(ctx);
            if (!session) throw ctx.redirect(`/login?next=${encodeURIComponent(callbackURL)}`);
            linkUserId = session.user.id;
          }

          const state = randomBytes(24).toString("base64url");
          const payload: StatePayload = { state, callbackURL, linkUserId };
          await ctx.setSignedCookie(STATE_COOKIE, JSON.stringify(payload), ctx.context.secret, {
            httpOnly: true,
            sameSite: "lax",
            secure: ctx.context.baseURL.startsWith("https://"),
            path: "/",
            maxAge: STATE_TTL_S,
          });

          const returnTo = `${ctx.context.baseURL}/steam/callback?state=${state}`;
          const url = new URL(STEAM_OPENID);
          url.searchParams.set("openid.ns", OPENID_NS);
          url.searchParams.set("openid.mode", "checkid_setup");
          url.searchParams.set("openid.return_to", returnTo);
          url.searchParams.set("openid.realm", new URL(ctx.context.baseURL).origin);
          url.searchParams.set("openid.identity", `${OPENID_NS}/identifier_select`);
          url.searchParams.set("openid.claimed_id", `${OPENID_NS}/identifier_select`);
          throw ctx.redirect(url.toString());
        },
      ),

      steamCallback: createAuthEndpoint(
        "/steam/callback",
        { method: "GET", query: z.record(z.string(), z.string()) },
        async (ctx) => {
          const q = ctx.query;
          const fail = (code: string): never => {
            throw ctx.redirect(`/login?error=${code}`);
          };

          // 1. Our own state: binds the response to this browser (no login CSRF).
          const raw = await ctx.getSignedCookie(STATE_COOKIE, ctx.context.secret);
          ctx.setCookie(STATE_COOKIE, "", { path: "/", maxAge: 0 });
          let st: StatePayload | null = null;
          try {
            st = raw ? (JSON.parse(raw) as StatePayload) : null;
          } catch {
            st = null;
          }
          if (!st || !q.state || q.state !== st.state) return fail("steam_state");

          // 2. Shape of the assertion.
          if (q["openid.mode"] !== "id_res") return fail(q["openid.mode"] === "cancel" ? "steam_cancelled" : "steam_invalid");
          if (q["openid.op_endpoint"] !== STEAM_OPENID) return fail("steam_invalid");
          const expectedReturn = `${ctx.context.baseURL}/steam/callback?state=${st.state}`;
          if (q["openid.return_to"] !== expectedReturn) return fail("steam_invalid");
          const match = CLAIMED_ID.exec(q["openid.claimed_id"] ?? "");
          if (!match || q["openid.identity"] !== q["openid.claimed_id"]) return fail("steam_invalid");
          const signed = (q["openid.signed"] ?? "").split(",");
          if (!MUST_BE_SIGNED.every((f) => signed.includes(f))) return fail("steam_invalid");

          // 3. Steam confirms the signature (and that the nonce wasn't used before).
          if (!(await verifyWithSteam(q))) return fail("steam_invalid");
          const steamId = match[1];

          // 4. Link to the signed-in user, or sign in / sign up.
          const adapter = ctx.context.internalAdapter;
          const key = { providerId: "steam", accountId: steamId };
          const owner = await adapter.findAccountOwnerByKey(key);
          const profile = await fetchSteamProfile(steamId);

          if (st.linkUserId) {
            if (owner?.kind === "owned" && owner.user.id !== st.linkUserId) {
              throw ctx.redirect(`${st.callbackURL}${st.callbackURL.includes("?") ? "&" : "?"}error=steam_in_use`);
            }
            if (!owner) await adapter.linkAccount({ ...key, userId: st.linkUserId });
            await verifyPlayerAccount(st.linkUserId, steamId, profile?.name ?? "Steam player");
            throw ctx.redirect(st.callbackURL);
          }

          let user;
          if (owner?.kind === "owned") {
            user = owner.user;
            if (profile?.name && (profile.name !== user.name || profile.image !== user.image)) {
              user = await adapter.updateUser(user.id, { name: profile.name, image: profile.image });
            }
          } else if (!owner) {
            const created = await adapter.createOAuthUser(
              {
                // better-auth needs a unique email; Steam doesn't share one.
                email: `${steamId}@steam.invalid`,
                emailVerified: false,
                name: profile?.name ?? `Steam player ${steamId.slice(-4)}`,
                image: profile?.image ?? null,
              },
              key,
            );
            user = created.user;
          } else {
            return fail("steam_invalid");
          }

          await verifyPlayerAccount(user.id, steamId, profile?.name ?? user.name);
          const session = await adapter.createSession(user.id);
          await setSessionCookie(ctx, { session, user });
          throw ctx.redirect(st.callbackURL);
        },
      ),
    },
  };
}
