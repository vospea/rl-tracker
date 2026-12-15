# RL Tracker web app. Build from the repo root (npm workspaces):
#   docker build -f apps/web/Dockerfile -t rl-tracker-web .
# Targets: `runner` (the site, default) and `migrate` (applies Prisma migrations).
# Secrets are passed at run time; .env files are not copied (see .dockerignore).

ARG NODE_IMAGE=node:24-bookworm-slim

# ---- dependencies (whole workspace, incl. dev deps for the build and Prisma CLI)
FROM ${NODE_IMAGE} AS deps
WORKDIR /repo
# Prisma's migration engine needs OpenSSL.
RUN apt-get update && apt-get install -y --no-install-recommends openssl ca-certificates \
    && rm -rf /var/lib/apt/lists/*
COPY package.json package-lock.json ./
COPY apps/web/package.json apps/web/
COPY tools/simulator/package.json tools/simulator/
# `postinstall` runs `prisma generate`, which needs the schema and config.
COPY apps/web/prisma apps/web/prisma
COPY apps/web/prisma.config.ts apps/web/
RUN npm ci --workspace apps/web --include-workspace-root

# ---- build
FROM deps AS builder
COPY apps/web apps/web
ENV NEXT_TELEMETRY_DISABLED=1 \
    NEXT_OUTPUT=standalone \
    NODE_ENV=production \
    # Placeholders so modules load during the build; never used at run time.
    DATABASE_URL=postgresql://build:build@localhost:5432/build \
    BETTER_AUTH_SECRET=build-time-placeholder-not-a-secret \
    BETTER_AUTH_URL=http://localhost:3000
RUN npm run build -w apps/web

# ---- migrations: run once before the site starts. Only the Prisma CLI (same
# version as the app) plus the schema and migrations.
FROM ${NODE_IMAGE} AS migrate
WORKDIR /migrate
RUN apt-get update && apt-get install -y --no-install-recommends openssl ca-certificates \
    && rm -rf /var/lib/apt/lists/*
COPY apps/web/package.json /tmp/web-package.json
RUN echo '{"private":true}' > package.json \
    && npm install --no-audit --no-fund \
       "prisma@$(node -p "require('/tmp/web-package.json').devDependencies.prisma")" \
       "dotenv@$(node -p "require('/tmp/web-package.json').dependencies.dotenv ?? require('/tmp/web-package.json').devDependencies.dotenv")" \
    && npm cache clean --force
COPY apps/web/prisma ./prisma
COPY apps/web/prisma.config.ts ./
USER node
CMD ["npx", "prisma", "migrate", "deploy"]

# ---- the site
FROM ${NODE_IMAGE} AS runner
WORKDIR /app
ENV NODE_ENV=production \
    NEXT_TELEMETRY_DISABLED=1 \
    HOSTNAME=0.0.0.0 \
    PORT=3000
COPY --from=builder --chown=node:node /repo/apps/web/.next/standalone ./
COPY --from=builder --chown=node:node /repo/apps/web/.next/static ./apps/web/.next/static
COPY --from=builder --chown=node:node /repo/apps/web/public ./apps/web/public
USER node
EXPOSE 3000
HEALTHCHECK --interval=30s --timeout=5s --start-period=20s \
  CMD node -e "fetch('http://127.0.0.1:3000/login').then(r=>process.exit(r.ok?0:1)).catch(()=>process.exit(1))"
CMD ["node", "apps/web/server.js"]
