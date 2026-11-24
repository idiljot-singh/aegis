// Shared sign-in for the dev-stack specs. A user in several tenants gets the chooser; take the first (oldest).
import { expect, type Page } from "@playwright/test";

export async function signIn(page: Page) {
  await page.goto("/");
  await page.getByRole("link", { name: "Sign in" }).click();
  await page.locator("#username").fill(process.env.AEGIS_E2E_USER ?? "analyst@aegis.test");
  await page.locator("#password").fill(process.env.AEGIS_E2E_PASSWORD ?? "dev-only-password");
  await page.locator("#kc-login").click();
  const pick = page.getByRole("heading", { level: 1, name: "Choose an organisation" });
  const dash = page.getByRole("heading", { level: 1, name: "Dashboard" });
  await expect(pick.or(dash)).toBeVisible();
  if (await pick.isVisible()) await page.getByRole("listitem").first().getByRole("button").click();
  await expect(dash).toBeVisible();
}
