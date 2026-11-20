import { defineConfig } from "@playwright/test";

// The exit test (handoff Part Z2) runs against the development stack: `docker compose up` in deploy/, the API
// serving the built web app, and the Keycloak dev realm. AEGIS_E2E_URL is that one origin (default http://localhost:8080).
export default defineConfig({
  testDir: "./e2e",
  timeout: 120_000,
  retries: 0,
  reporter: [["list"]],
  use: {
    baseURL: process.env.AEGIS_E2E_URL ?? "http://localhost:8080",
    acceptDownloads: true,
    trace: "retain-on-failure",
  },
  projects: [{ name: "chromium", use: { browserName: "chromium" } }],
});
