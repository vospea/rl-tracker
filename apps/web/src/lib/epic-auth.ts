import "server-only";
import { genericOAuth } from "better-auth/plugins/generic-oauth";
import type { OAuth2Tokens } from "better-auth";
import { db } from "@/lib/db";

/**
 * "Sign in with Epic Games" through Epic Account Services (OAuth 2.0).
 *
 * Redirect URL to register on the Epic client:
 *   <BETTER_AUTH_URL>/api/auth/callback/epic
 *
 * Epic shares no email or picture: the user gets a placeholder email (like
 * Steam) and the Epic display name. The Epic account ID is the in-game ID
 * Rocket League reports for Epic players ("Epic|<id>|0"), so signing in marks
 * it as a verified PlayerAccount.
 */

export const epicEnabled = !!(process.env.EPIC_CLIENT_ID && process.env.EPIC_CLIENT_SECRET);

const TOKEN_URL = "https://api.epicgames.dev/epic/oauth/v2/token";
const USERINFO_URL = "https://api.epicgames.dev/epic/oauth/v2/userInfo";
const ACCOUNTS_URL = "https://api.epicgames.dev/epic/id/v2/accounts";

export const epicPlayerId = (accountId: string) => `Epic|${accountId}|0`;

/** The Epic display name, from userInfo or (failing that) the accounts API. */
async function displayName(accessToken: string, accountId: string): Promise<string | null> {
  const headers = { Authorization: `Bearer ${accessToken}` };
  try {
    const res = await fetch(USERINFO_URL, { headers, signal: AbortSignal.timeout(5000) });
    if (res.ok) {
      const info = (await res.json()) as { preferred_username?: string };
      if (info.preferred_username) return info.preferred_username;
    }
    const url = `${ACCOUNTS_URL}?accountId=${encodeURIComponent(accountId)}`;
    const acc = await fetch(url, { headers, signal: AbortSignal.timeout(5000) });
    if (acc.ok) {
      const list = (await acc.json()) as { accountId?: string; displayName?: string }[];
      return list.find((a) => a.accountId === accountId)?.displayName ?? null;
    }
  } catch {
    // Name is optional: fall through.
  }
  return null;
}

/**
 * Swaps the authorization code for tokens. Done by hand because Epic wants the
 * client ID and secret in a plain Basic header: better-auth form-encodes them
 * first (as the OAuth spec says), which turns a "/" in the secret into "%2F"
 * and makes Epic reject the credentials.
 */
async function exchangeCode({ code, redirectURI }: { code: string; redirectURI: string }): Promise<OAuth2Tokens> {
  const credentials = Buffer.from(`${process.env.EPIC_CLIENT_ID}:${process.env.EPIC_CLIENT_SECRET}`).toString("base64");
  const res = await fetch(TOKEN_URL, {
    method: "POST",
    headers: {
      Authorization: `Basic ${credentials}`,
      "Content-Type": "application/x-www-form-urlencoded",
      Accept: "application/json",
    },
    body: new URLSearchParams({ grant_type: "authorization_code", code, redirect_uri: redirectURI }),
    signal: AbortSignal.timeout(10_000),
  });
  const data = (await res.json().catch(() => ({}))) as Record<string, unknown>;
  if (!res.ok || typeof data.access_token !== "string") {
    throw new Error(`Epic token exchange failed (${res.status}): ${String(data.errorCode ?? data.error ?? "unknown error")}`);
  }
  const expiresIn = typeof data.expires_in === "number" ? data.expires_in : undefined;
  return {
    tokenType: typeof data.token_type === "string" ? data.token_type : "bearer",
    accessToken: data.access_token,
    refreshToken: typeof data.refresh_token === "string" ? data.refresh_token : undefined,
    accessTokenExpiresAt: expiresIn ? new Date(Date.now() + expiresIn * 1000) : undefined,
    scopes: typeof data.scope === "string" ? data.scope.split(" ") : undefined,
    idToken: typeof data.id_token === "string" ? data.id_token : undefined,
    raw: data,
  };
}

/** Marks Epic|<id>|0 as this user's verified in-game ID (taking over a mere claim). */
export async function verifyEpicPlayerAccount(userId: string, accountId: string, name: string) {
  const primaryId = epicPlayerId(accountId);
  await db.playerAccount.upsert({
    where: { primaryId },
    create: { primaryId, platform: "Epic", name, userId, verified: true },
    update: { userId, verified: true },
  });
}

export function epicAuth() {
  return genericOAuth({
    config: [
      {
        providerId: "epic",
        name: "Epic Games",
        clientId: process.env.EPIC_CLIENT_ID ?? "",
        clientSecret: process.env.EPIC_CLIENT_SECRET ?? "",
        authorizationUrl: "https://www.epicgames.com/id/authorize",
        tokenUrl: TOKEN_URL,
        scopes: ["basic_profile"],
        pkce: false,
        getToken: exchangeCode,
        async getUserInfo(tokens) {
          // Epic returns the account ID with the token itself.
          const accountId = typeof tokens.raw?.account_id === "string" ? tokens.raw.account_id : null;
          if (!accountId || !tokens.accessToken) return null;
          const name = (await displayName(tokens.accessToken, accountId)) ?? `Epic player ${accountId.slice(-4)}`;
          return {
            id: accountId,
            name,
            // better-auth needs a unique email; Epic doesn't share one.
            email: `${accountId}@epic.invalid`,
            emailVerified: false,
            image: undefined,
          };
        },
      },
    ],
  });
}
