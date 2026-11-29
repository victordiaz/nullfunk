# NULLFUNK NF-01 web studio (apps/web) — static Vite build served by nginx.
# Built from the repo root because apps/web imports the local packages/ workspace.

# ── build ────────────────────────────────────────────────────────────────────
FROM node:22-alpine AS build
WORKDIR /repo

# dependencies first (cached unless the lockfile changes)
COPY apps/web/package.json apps/web/package-lock.json apps/web/
COPY packages/screen/package.json packages/screen/
COPY packages/inference/package.json packages/inference/
RUN cd apps/web && npm ci --no-audit --no-fund

# sources
COPY packages/ packages/
COPY apps/web/ apps/web/
RUN cd apps/web && npm run build

# ── serve ────────────────────────────────────────────────────────────────────
FROM nginx:1.27-alpine
COPY deploy/nginx.conf /etc/nginx/conf.d/default.conf
COPY --from=build /repo/apps/web/dist /usr/share/nginx/html
EXPOSE 80
