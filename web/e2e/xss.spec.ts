// Phase 2 gate: every stored free-text field carries a script payload; every screen shows it as text and runs nothing.
// Needs the development stack (see phase2-exit.spec.ts). Signs in as the tenant admin (default analyst@aegis.test).
import { expect, test } from "@playwright/test";

const USER = process.env.AEGIS_E2E_USER ?? "analyst@aegis.test";
const PASSWORD = process.env.AEGIS_E2E_PASSWORD ?? "dev-only-password";
const RUN = Date.now().toString(36);
const P = `<img src=x onerror="window.__xss=1"><script>window.__xss=1</script>"'>`;

test("stored payloads render as text on every screen", async ({ page }) => {
  test.skip(
    !process.env.AEGIS_E2E_XSS,
    "set AEGIS_E2E_XSS=1 to run (writes payloads into the tenant)",
  );
  const dialogs: string[] = [];
  page.on("dialog", (d) => {
    dialogs.push(d.message());
    void d.dismiss();
  });

  await page.goto("/");
  await page.getByRole("link", { name: "Sign in" }).click();
  await page.locator("#username").fill(USER);
  await page.locator("#password").fill(PASSWORD);
  await page.locator("#kc-login").click();
  await expect(page.getByRole("heading", { level: 1, name: "Dashboard" })).toBeVisible();

  const csrf = (await (await page.request.get("/api/v1/session")).json()).csrf_token as string;
  const origin = new URL(page.url()).origin;
  const api = async (method: string, path: string, data?: unknown) => {
    const r = await page.request.fetch(path, {
      method,
      data,
      headers: { "X-CSRF-Token": csrf, Origin: origin },
    });
    expect(r.status(), `${method} ${path}: ${await r.text()}`).toBeLessThan(300);
    return r.status() === 204 ? null : r.json();
  };

  // Writes: asset name, description, tags; evidence link title; evidence file title and file name; withdraw reason;
  // not-applicable note; risk acceptance reason; tenant name.
  const name = `xss-${RUN} ${P}`;
  const asset = await api("POST", "/api/v1/assets", {
    type: "model",
    name,
    description: `desc ${P}`,
    tags: [`t${RUN}<b>`],
    attributes: {
      environment: "production",
      hosting: "provider_managed",
      supplier: "third_party_vetted",
      data_sensitivity: "confidential",
      model_kind: "generative_text",
      weights_source: "vendor_api_only",
      artifact_format: "not_applicable",
      inference_api_exposure: "public",
      returns_confidence_scores: true,
      learns_from_production_data: true,
    },
  });
  await api("POST", `/api/v1/assets/${asset.id}/assessments`);
  const controls = (await api("GET", `/api/v1/controls?asset_id=${asset.id}&limit=5`)).items as {
    id: string;
  }[];
  expect(controls.length).toBeGreaterThan(1);
  const [c1, c2] = [controls[0]!.id, controls[1]!.id];
  const ev = await api("POST", `/api/v1/controls/${c1}/evidence/link`, {
    title: `link ${P}`,
    url: `https://example.com/?q=${encodeURIComponent(P)}`,
  });
  const up = await page.request.post(`/api/v1/controls/${c1}/evidence/file`, {
    headers: { "X-CSRF-Token": csrf, Origin: origin },
    multipart: {
      title: `file ${P}`,
      file: {
        name: `f<img src=x onerror=alert(1)>.txt`,
        mimeType: "text/plain",
        buffer: Buffer.from(P),
      },
    },
  });
  expect(up.status(), await up.text()).toBe(201);
  await api("POST", `/api/v1/evidence/${ev.id}/withdraw`, { reason: `withdrawn ${P}` });
  await api("PATCH", `/api/v1/controls/${c2}`, {
    status: "not_applicable",
    note: `not applicable ${P}`,
  });
  const profile = await api("GET", `/api/v1/assets/${asset.id}/profile`);
  const technique = (profile.techniques as { technique_id: string }[])[0]!.technique_id;
  const until = new Date(Date.now() + 30 * 864e5).toISOString().slice(0, 10);
  await api("POST", "/api/v1/risk-acceptances", {
    asset_id: asset.id,
    technique_id: technique,
    reason: `accepted because ${P}`,
    expires_on: until,
  });
  const tenant = await api("GET", "/api/v1/tenant");
  await api("PATCH", "/api/v1/tenant", { name: `org ${P}` });

  try {
    const screens: [string, string | null][] = [
      ["/", null],
      ["/inventory", name],
      [`/inventory/${asset.id}`, `desc ${P}`],
      [`/profile/${asset.id}`, null],
      [`/controls?asset=${asset.id}`, null],
      [`/controls/${c1}`, `file ${P}`],
      [`/controls/${c2}`, `not applicable ${P}`],
      ["/risk", `accepted because ${P}`],
      ["/heatmap", null],
      ["/trends", null],
      ["/frameworks", null],
      ["/reports", null],
      ["/settings", `org ${P}`],
      ["/settings/audit", null],
    ];
    for (const [path, text] of screens) {
      await page.goto(path);
      await page.waitForLoadState("networkidle");
      if (text) await expect(page.getByText(text, { exact: false }).first(), path).toBeVisible();
      expect(
        await page.evaluate(() => (window as unknown as { __xss?: number }).__xss),
        path,
      ).toBeUndefined();
      expect(await page.locator('main img[src="x"], main script').count(), path).toBe(0);
    }
    expect(dialogs).toEqual([]);
  } finally {
    await api("PATCH", "/api/v1/tenant", { name: tenant.name });
  }
});
