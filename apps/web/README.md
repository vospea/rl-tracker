# RL Tracker – web

Next.js site and API. Stores everyone's matches in Postgres; matches arrive
from the desktop client ([apps/desktop](../desktop)).

## Setup

```sh
cp .env.example .env        # then set BETTER_AUTH_SECRET (32+ random chars)
npm run db:up               # from the repo root: Postgres on localhost:5433
npm run db:migrate
npm run dev
```

### Steam sign-in

Works out of the box (Steam OpenID; every sign-in is confirmed with Steam).
Signing in marks your `Steam|<SteamID64>|0` in-game ID as verified and moves it
to your account. Optionally set `STEAM_API_KEY` (https://steamcommunity.com/dev/apikey)
to use your Steam name and avatar. Accounts created by Steam sign-in get the
placeholder email `<SteamID64>@steam.invalid`; use that with `import:sqlite`.

### Epic Games (optional)

1. In the Epic Developer Portal, create a client with the redirect URL
   `http://localhost:3000/api/auth/callback/epic` (and your production URL), and
   link it to your Epic Account Services application with the Basic Profile permission.
2. Put the client ID and secret in `.env` as `EPIC_CLIENT_ID` / `EPIC_CLIENT_SECRET`.

For local testing without Steam or Epic, the login page can offer an email +
password form, only in development (`DEV_PASSWORD_LOGIN=true`, never in production builds).

## How data gets in

1. **Linking** ([RFC 8628 device flow](https://www.rfc-editor.org/rfc/rfc8628)):
   - The client calls `POST /api/device/code` and shows the `user_code`.
   - You approve it at `/link`.
   - The client polls `POST /api/device/token` and receives a device token (`rlt_…`). Only its hash is stored, and you can unlink it from Settings.
2. **Uploading**: `POST /api/ingest` with `Authorization: Bearer rlt_…` and one
   match ([schema](src/lib/ingest/schema.ts), mirrors `MatchSummary` in
   `apps/desktop/src/summary.rs`).
   - A match is stored once, even when friends in the same lobby upload it.
   - Each user gets their own result and stats.
   - Uploads are idempotent.
   - Players without an account aren't stored.
3. **Identity**: the client marks the player it believes is you (`isMe`).
   - The first upload claims that in-game ID for your account.
   - An ID claimed by someone else is refused (`claimed_by_other`).
   - You can remove IDs in Settings.
4. `GET /api/me`: lets the client check its token.

## Scripts

| | |
|---|---|
| `npm run import:sqlite -- --email you@x --file dev.db` | import matches from the old single-user SQLite tracker |
| `npm run check:contract -- matches.jsonl` | check client output (`--log`) against the upload schema |
| `npm run db:studio` | browse the database |
