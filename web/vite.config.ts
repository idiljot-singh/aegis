/// <reference types="vitest/config" />
import path from "node:path";
import { defineConfig, type Plugin } from "vite";
import react from "@vitejs/plugin-react";
import tailwindcss from "@tailwindcss/vite";

// The dev server injects an inline HMR preamble, which the strict CSP forbids.
// So the CSP meta tag is removed in dev and kept in production builds.
const devNoCsp = (): Plugin => ({
  name: "dev-no-csp",
  apply: "serve",
  transformIndexHtml: (html) =>
    html.replace(/<meta\s+http-equiv="Content-Security-Policy"[^>]*>/s, ""),
});

export default defineConfig({
  plugins: [react(), tailwindcss(), devNoCsp()],
  // ADR 0020: one origin. In development the API is reached through this proxy.
  server: { proxy: { "/api": "http://localhost:8080" } },
  resolve: { alias: { "@": path.resolve(import.meta.dirname, "src") } },
  test: {
    environment: "jsdom",
    globals: true,
    include: ["src/**/*.test.{ts,tsx}"],
    setupFiles: ["src/test/setup.ts"],
    // Screen tests render the whole router; under CPU load (cargo build) the 5 s default timed out (WP 2.4 flake).
    testTimeout: 20_000,
  },
});
