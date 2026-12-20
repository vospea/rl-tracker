import "server-only";
import { betterAuth } from "better-auth";
import { prismaAdapter } from "better-auth/adapters/prisma";
import { nextCookies } from "better-auth/next-js";
import { db } from "@/lib/db";
import { epicAuth, epicEnabled, verifyEpicPlayerAccount } from "@/lib/epic-auth";
import { steamAuth } from "@/lib/steam-auth";

export { epicEnabled };

/** Discord is an optional extra you link in Settings (for friends later), not a sign-in method. */
export const discordEnabled = !!(process.env.DISCORD_CLIENT_ID && process.env.DISCORD_CLIENT_SECRET);

/** Email + password login, for local testing only. Never on in production. */
export const passwordLoginEnabled =
  process.env.NODE_ENV !== "production" && process.env.DEV_PASSWORD_LOGIN === "true";

export const auth = betterAuth({
  database: prismaAdapter(db, { provider: "postgresql" }),
  emailAndPassword: { enabled: passwordLoginEnabled },
  socialProviders: discordEnabled
    ? {
        discord: {
          clientId: process.env.DISCORD_CLIENT_ID!,
          clientSecret: process.env.DISCORD_CLIENT_SECRET!,
        },
      }
    : {},
  account: {
    accountLinking: {
      // Steam accounts have a placeholder email, so a linked Discord account
      // never matches it. Linking only happens from a signed-in session.
      allowDifferentEmails: true,
    },
  },
  databaseHooks: {
    account: {
      create: {
        // Signing in with (or linking) Epic proves the in-game Epic ID.
        after: async (account) => {
          if (account.providerId !== "epic") return;
          const user = await db.user.findUnique({ where: { id: account.userId }, select: { name: true } });
          await verifyEpicPlayerAccount(account.userId, account.accountId, user?.name ?? "Epic player");
        },
      },
    },
  },
  // nextCookies must be last: lets server actions set auth cookies.
  plugins: [steamAuth(), ...(epicEnabled ? [epicAuth()] : []), nextCookies()],
});
