# RL Tracker

Track Rocket League win streaks, session gains and stats per playlist, and
share them with friends.

```
Rocket League ──TCP 49123──▶ desktop client ──HTTPS──▶ web server + Postgres ◀── browsers
                             (apps/desktop)            (apps/web)
```

## Layout

| Folder | What | Stack |
|---|---|---|
| [`apps/web`](apps/web) | Website and API: accounts, device linking, match uploads, dashboard | Next.js 16, Prisma 7, Postgres, better-auth, shadcn/ui |
| [`apps/desktop`](apps/desktop) | Native client next to the game: reads the Stats API, tracks matches | Rust |
| [`tools/simulator`](tools/simulator) | Fake game Stats API and fake client for testing | TypeScript |

## Quick start

Requirements: Node 22+, Docker, and for the client Rust + MinGW-w64
(see [apps/desktop/README.md](apps/desktop/README.md)).

```sh
npm install
npm run db:up          # Postgres in Docker on port 5433
npm run db:migrate     # create tables
npm run dev            # http://localhost:3000
```

Copy `apps/web/.env.example` to `apps/web/.env` first and set
`BETTER_AUTH_SECRET`. You sign in with Steam, which needs no setup; it also
verifies which in-game player is yours. Discord can be linked as an extra once
`DISCORD_CLIENT_ID` and `DISCORD_CLIENT_SECRET` are set. Signing in with Epic
Games appears once `EPIC_CLIENT_ID` and `EPIC_CLIENT_SECRET` are set (redirect
URL on the Epic client: `<BETTER_AUTH_URL>/api/auth/callback/epic`).

## Root scripts

| Script | |
|---|---|
| `npm run dev` / `build` / `lint` | web app |
| `npm run db:up` / `db:down` / `db:migrate` | local Postgres |
| `npm run client -- [options]` | build and run the command-line client |
| `npm run app` | build and run the tray app |
| `npm run client:install` | install `rl-tracker` and `rl-tracker-app` on `PATH` |
| `npm run docker:build` | build the production images |
| `npm run docker` | build and push them to Docker Hub |
| `npm run simulate -- [options]` | fake Rocket League Stats API (TCP) |
| `npm run fake-client -w tools/simulator` | link via device flow and upload fake matches |

## Production (Docker)

`apps/web/Dockerfile` builds two images: `rl-tracker-web` (the site, a
standalone Next.js server) and `rl-tracker-migrate` (applies database
migrations, then exits). `docker-compose.prod.yml` runs them from Docker Hub
with their own Postgres and runs migrations on every start, behind your
Traefik (external `proxy` network, `websecure` entrypoint, `cloudflare` cert
resolver; host from `DOMAIN`). It's a separate compose project (`rl-tracker-prod`),
so it never touches the dev database.

**On your PC: build and push**

1. Put your Docker Hub user in the root `.env`: `DOCKERHUB_USER=yourname`
   (optionally `TAG=…`, default `latest`).
2. `docker login`, then `npm run docker` (build + push). `npm run docker:build`
   only builds.

The images are built for your PC's architecture (amd64). For an ARM server,
build with `DOCKER_DEFAULT_PLATFORM=linux/arm64`.

**On the server** (only `docker-compose.prod.yml` and `.env.production` needed):

```sh
cp .env.production.example .env.production   # DOCKERHUB_USER, DOMAIN, both secrets
docker compose -f docker-compose.prod.yml --env-file .env.production pull
docker compose -f docker-compose.prod.yml --env-file .env.production up -d
```

To update: `npm run docker` on your PC, then `pull` and
`up -d` again on the server.

- Logs: `docker compose -f docker-compose.prod.yml --env-file .env.production logs -f web`
- Backup: `docker compose -f docker-compose.prod.yml --env-file .env.production exec db pg_dump -U rltracker rltracker > backup.sql`
- Build the desktop client for others with `RL_TRACKER_DEFAULT_SERVER=https://your-domain`
  (see `apps/desktop/README.md`).
