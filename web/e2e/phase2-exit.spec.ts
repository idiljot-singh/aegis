// Phase 2 exit test, browser form (handoff Part Z2). Not run in unit tests; run with `npm run e2e`.
//
// Needs the development stack: deploy/docker-compose.yml up, the API serving the built web app at AEGIS_E2E_URL
// (default http://localhost:8080), and Keycloak's dev realm. Environment:
//   AEGIS_E2E_TOKEN      API token with assets:write for the analyst's tenant (setup of the model, tools and knowledge base)
//   AEGIS_E2E_USER       default analyst@aegis.test
//   AEGIS_E2E_PASSWORD   default dev-only-password (dev realm only)
// Setup goes through the API with the token; everything else happens in the browser as the analyst.
import { expect, test, type APIRequestContext } from "@playwright/test";
import { readFile } from "node:fs/promises";

const USER = process.env.AEGIS_E2E_USER ?? "analyst@aegis.test";
const PASSWORD = process.env.AEGIS_E2E_PASSWORD ?? "dev-only-password";
const TOKEN = process.env.AEGIS_E2E_TOKEN ?? "";
const RUN = Date.now().toString(36);

// RA-1 case (phase 1 handoff D5): the agent is entered in the browser, the rest through the API.
const SETUP = [
  {
    type: "model",
    name: `ra1-model-${RUN}`,
    attributes: {
      environment: "production",
      hosting: "provider_managed",
      supplier: "third_party_vetted",
      data_sensitivity: "confidential",
      model_kind: "generative_text",
      weights_source: "vendor_api_only",
      artifact_format: "not_applicable",
      inference_api_exposure: "none",
      returns_confidence_scores: false,
      learns_from_production_data: false,
    },
  },
  {
    type: "tool",
    name: `ra1-crm-${RUN}`,
    attributes: {
      capabilities: ["database_read", "database_write"],
      requires_human_approval: false,
      sandboxed: false,
    },
  },
  {
    type: "tool",
    name: `ra1-reply-${RUN}`,
    attributes: {
      capabilities: ["send_message"],
      requires_human_approval: false,
      sandboxed: false,
    },
  },
  {
    type: "knowledge_base",
    name: `ra1-kb-${RUN}`,
    attributes: {
      content_sources: ["internal_curated", "email_or_chat"],
      retrieval_access_control: false,
      write_access: "broad",
    },
  },
] as const;

async function setup(request: APIRequestContext) {
  for (const a of SETUP) {
    const r = await request.post("/api/v1/assets", {
      headers: { Authorization: `Bearer ${TOKEN}` },
      data: a,
    });
    expect(r.status(), `create ${a.name}`).toBe(201);
  }
}

test("analyst runs the core workflow", async ({ page, request }) => {
  test.skip(!TOKEN, "set AEGIS_E2E_TOKEN to run the exit test");
  await setup(request);
  const agent = `ra1-agent-${RUN}`;

  // 1. Sign in through Keycloak; the dashboard loads.
  await page.goto("/");
  await expect(page).toHaveURL(/sign-in/);
  await page.getByRole("link", { name: "Sign in" }).click();
  await page.locator("#username").fill(USER);
  await page.locator("#password").fill(PASSWORD);
  await page.locator("#kc-login").click();
  await expect(page.getByRole("heading", { level: 1, name: "Dashboard" })).toBeVisible();

  // 2. Inventory: new agent with the RA-1 facts, four links, assess.
  await page.getByRole("link", { name: "Inventory" }).click();
  await page.getByRole("link", { name: "Add asset" }).click();
  await page.getByLabel("Name", { exact: true }).fill(agent);
  const answer = async (label: string | RegExp, value: string) =>
    page.getByLabel(label).selectOption(value);
  await answer(/Where is it used/, "production");
  await answer(/Who runs it and where/, "provider_managed");
  await answer(/reached from the public internet/, "false");
  await answer(/most sensitive information/, "confidential");
  await answer(/identifiable people/, "true");
  await answer(/autonomy|independently|on its own/i, "autonomous");
  await answer(/outside your organisation/, "true");
  await page.getByRole("button", { name: "Create asset" }).click();
  await expect(page.getByRole("heading", { level: 1, name: agent })).toBeVisible();

  for (const [kind, name] of [
    ["uses AI model", `ra1-model-${RUN}`],
    ["uses Agent tool", `ra1-crm-${RUN}`],
    ["uses Agent tool", `ra1-reply-${RUN}`],
    ["uses Knowledge base", `ra1-kb-${RUN}`],
  ]) {
    await page.getByLabel("Add a link").selectOption({ label: kind! });
    await page.getByLabel("Asset", { exact: true }).selectOption({ label: name! });
    await page.getByRole("button", { name: "Add link" }).click();
    await expect(page.getByRole("link", { name: name! })).toBeVisible();
  }
  await page.getByRole("button", { name: "Assess now" }).click();

  // 3. Profile: verdict, fix-first list and techniques; expand one technique and see the rule rationale.
  await expect(page.getByRole("heading", { name: "Decision" })).toBeVisible();
  await expect(page.getByText(/^(No-go|Go with conditions|Go)$/).first()).toBeVisible();
  await expect(page.getByRole("heading", { name: "Fix first" })).toBeVisible();
  const firstTechnique = page.locator('li[id^="tech-"]').first();
  await firstTechnique.getByRole("button").first().click();
  await expect(firstTechnique.getByText(/R-\d{4}/).first()).toBeVisible();

  // Heatmap for this agent before any control is in place: nothing defended.
  const profileUrl = page.url();
  const defendedCells = async () => {
    await page.getByRole("link", { name: "Heatmap" }).click();
    await expect(page.getByRole("heading", { level: 1, name: "Heatmap" })).toBeVisible();
    await page.getByLabel("Scope").selectOption({ label: agent });
    await expect(page.getByRole("button", { name: /Applies/ }).first()).toBeVisible();
    return page.getByRole("button", { name: /, defended$/ }).count();
  };
  expect(await defendedCells()).toBe(0);
  await page.goto(profileUrl);

  // 4. Top fix control: add a link as evidence, mark implemented.
  await page.locator('#fix-first a[href^="/controls/"]').first().click();
  await page.getByRole("button", { name: "Add link", exact: true }).click();
  await page.getByLabel("Title").fill("Pipeline run");
  await page.getByLabel(/URL/i).fill("https://example.com/runs/1");
  await page.getByRole("button", { name: "Save link" }).click();
  await expect(page.getByText("Pipeline run")).toBeVisible();
  await page.getByRole("button", { name: "Mark implemented" }).click();
  await expect(page.getByText(/implemented/i).first()).toBeVisible();

  // 5. Heatmap changed: the agent now has defended technique cells.
  expect(await defendedCells()).toBeGreaterThan(0);

  // 6. Reports: organisation PDF starts with %PDF-.
  await page.getByRole("link", { name: "Reports" }).click();
  const [download] = await Promise.all([
    page.waitForEvent("download"),
    page.getByRole("link", { name: /organisation.*pdf/i }).click(),
  ]);
  const bytes = await readFile((await download.path())!);
  expect(bytes.subarray(0, 5).toString("latin1")).toBe("%PDF-");
});
