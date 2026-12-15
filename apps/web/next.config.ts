import path from "node:path";
import type { NextConfig } from "next";

// The Docker build sets NEXT_OUTPUT=standalone: a self-contained server in
// .next/standalone. Tracing starts at the repo root because npm workspaces
// keep node_modules there.
const standalone = process.env.NEXT_OUTPUT === "standalone";

const nextConfig: NextConfig = {
  ...(standalone ? { output: "standalone", outputFileTracingRoot: path.join(__dirname, "../..") } : {}),
  cacheComponents: true,
  partialPrefetching: true,
  turbopack: {
    rules: {
      "*.css": {
        loaders: ["@tailwindcss/turbopack"],
        as: "*.css",
      },
    },
  },
};

export default nextConfig;
