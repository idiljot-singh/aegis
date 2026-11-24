// Phase 2 gate: axe (WCAG 2.1 A and AA) on every phase 2 screen, light and dark theme. Needs the development stack
// with at least one assessed asset and control (run phase2-exit.spec.ts first).
import AxeBuilder from "@axe-core/playwright";
import { expect, test } from "@playwright/test";

test("no WCAG 2.1 A/AA violations", async ({ page }) => {
  await page.goto("/");
  await page.getByRole("link", { name: "Sign in" }).click();
  await page.locator("#username").fill(process.env.AEGIS_E2E_USER ?? "analyst@aegis.test");
  await page.locator("#password").fill(process.env.AEGIS_E2E_PASSWORD ?? "dev-only-password");
  await page.locator("#kc-login").click();
  await expect(page.getByRole("heading", { level: 1, name: "Dashboard" })).toBeVisible();

  const assets = (await (await page.request.get("/api/v1/assets?limit=1")).json()).items as {
    id: string;
  }[];
  const controls = (await (await page.request.get("/api/v1/controls?limit=1")).json()).items as {
    id: string;
  }[];
  test.skip(!assets.length || !controls.length, "needs an assessed asset; run the exit test first");
  const [a, c] = [assets[0]!.id, controls[0]!.id];
  const screens = [
    "/",
    "/inventory",
    "/inventory/new",
    "/imports",
    `/inventory/${a}`,
    `/profile/${a}`,
    "/controls",
    `/controls/${c}`,
    "/risk",
    "/heatmap",
    "/trends",
    "/frameworks",
    "/reports",
    "/settings",
    "/settings/members",
    "/settings/audit",
    "/sign-in",
  ];

  const found: string[] = [];
  for (const theme of ["light", "dark"]) {
    for (const path of screens) {
      await page.goto(path);
      await page.evaluate(
        (t) => document.documentElement.classList.toggle("dark", t === "dark"),
        theme,
      );
      await page.waitForLoadState("networkidle");
      const r = await new AxeBuilder({ page })
        .withTags(["wcag2a", "wcag2aa", "wcag21a", "wcag21aa"])
        .analyze();
      for (const v of r.violations)
        found.push(
          `${theme} ${path}: ${v.id} (${v.impact}) x${v.nodes.length} ${v.nodes[0]?.target.join(" ")}`,
        );
    }
  }
  expect(found, found.join("\n")).toEqual([]);
});
