// Dev-stack helper, not part of the exit test: signs in as the analyst and writes a 1-day API token for AEGIS_E2E_TOKEN to test-results/e2e-token.
// Run: AEGIS_E2E_MINT=1 npx playwright test mint-token
import { expect, test } from "@playwright/test";
import { writeFile } from "node:fs/promises";

test("mint token", async ({ page }) => {
  test.skip(!process.env.AEGIS_E2E_MINT, "set AEGIS_E2E_MINT=1 to mint a token");
  await page.goto("/");
  await page.getByRole("link", { name: "Sign in" }).click();
  await page.locator("#username").fill(process.env.AEGIS_E2E_USER ?? "analyst@aegis.test");
  await page.locator("#password").fill(process.env.AEGIS_E2E_PASSWORD ?? "dev-only-password");
  await page.locator("#kc-login").click();
  await expect(page.getByRole("heading", { level: 1, name: "Dashboard" })).toBeVisible();
  const s = await (await page.request.get("/api/v1/session")).json();
  const r = await page.request.post("/api/v1/tokens", {
    headers: { "X-CSRF-Token": s.csrf_token, Origin: new URL(page.url()).origin },
    data: { name: `e2e-${Date.now()}`, scopes: ["assets:write"], expires_in_days: 1 },
  });
  expect(r.status()).toBe(201);
  await writeFile("test-results/e2e-token", (await r.json()).secret); // gitignored; read into AEGIS_E2E_TOKEN
});
