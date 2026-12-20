import "server-only";
import { betterAuth } from "better-auth";
import { prismaAdapter } from "better-auth/adapters/prisma";
import { nextCookies } from "better-auth/next-js";
import { db } from "@/lib/db";
import { epicAuth, epicEnabled, verifyEpicPlayerAccount } from "@/lib/epic-auth";
import { steamAuth } from "@/lib/steam-auth";

export { epicEnabled };

/** Email + password login, for local testing only. Never on in production. */
export const passwordLoginEnabled =
  process.env.NODE_ENV !== "production" && process.env.DEV_PASSWORD_LOGIN === "true";

export const auth = betterAuth({
  database: prismaAdapter(db, { provider: "postgresql" }),
  emailAndPassword: { enabled: passwordLoginEnabled },
  account: {
    accountLinking: {
      // Steam and Epic accounts have placeholder emails that never match each
      // other. Linking only happens from a signed-in session.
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
