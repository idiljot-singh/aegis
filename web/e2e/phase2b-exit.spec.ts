// Phase 2b exit test, browser form (handoff Part Z). Same stack and environment as phase2-exit.spec.ts.
// Needs the signed capability catalogue (WP 2b.2b).
import { expect, test, type APIRequestContext, type Page } from "@playwright/test";

const USER = process.env.AEGIS_E2E_USER ?? "analyst@aegis.test";
const PASSWORD = process.env.AEGIS_E2E_PASSWORD ?? "dev-only-password";
const TOKEN = process.env.AEGIS_E2E_TOKEN ?? "";
const RUN = Date.now().toString(36);
const CANARY = `AEGIS-CANARY-${RUN}`;
const auth = { Authorization: `Bearer ${TOKEN}` };

const MCP = JSON.stringify({
  mcpServers: {
    [`local-shell-${RUN}`]: { command: "npx", args: ["-y", "shell-server", "--token", CANARY], env: { SHELL_API_TOKEN: CANARY } },
    [`remote-docs-${RUN}`]: { type: "http", url: "https://docs.example.test/mcp", headers: { Authorization: "Bearer ${input:docs_token}" } },
  },
});
const TOOLS = JSON.stringify({
  jsonrpc: "2.0",
  id: 1,
  result: { tools: [{ name: "execute_command", description: "Run a command. <script>alert(1)</script>", inputSchema: { properties: { command: {} } } }] },
});

async function applies(request: APIRequestContext, id: string): Promise<Set<string>> {
  expect((await request.post(`/api/v1/assets/${id}/assessments`, { headers: auth })).status()).toBe(201);
  const p = (await (await request.get(`/api/v1/assets/${id}/profile`, { headers: auth })).json()) as { techniques: { technique_id: string; status: string }[] };
  return new Set(p.techniques.filter((t) => t.status === "applies").map((t) => t.technique_id));
}

async function importFile(page: Page, name: string, body: string) {
  await page.getByRole("button", { name: "Import file" }).click();
  await page.getByLabel("File").setInputFiles({ name, mimeType: "application/json", buffer: Buffer.from(body) });
  await page.getByRole("button", { name: "Upload for review" }).click();
  await expect(page.getByRole("heading", { level: 1, name: `Review: ${name}` })).toBeVisible();
  await page.getByRole("button", { name: "Confirm all" }).click();
  await expect(page.getByRole("status")).toContainText("re-assessed");
}

test("analyst imports an MCP config and a tools list", async ({ page, request }) => {
  test.skip(!TOKEN, "set AEGIS_E2E_TOKEN to run the exit test");
  const agent = (await (
    await request.post("/api/v1/assets", {
      headers: auth,
      data: { type: "agent", name: `exit-agent-${RUN}`, attributes: { reads_untrusted_input: true, autonomy: "autonomous" } },
    })
  ).json()) as { id: string };
  const before = await applies(request, agent.id);

  await page.goto("/");
  await page.getByRole("link", { name: "Sign in" }).click();
  await page.locator("#username").fill(USER);
  await page.locator("#password").fill(PASSWORD);
  await page.locator("#kc-login").click();
  await expect(page.getByRole("heading", { level: 1, name: "Dashboard" })).toBeVisible();

  // 1. MCP config on the agent.
  await page.goto(`/inventory/${agent.id}`);
  await importFile(page, ".mcp.json", MCP);
  await expect(page.getByText("Secret value found in env.SHELL_API_TOKEN, not stored")).toBeVisible();

  // 2. tools/list on the stdio server.
  await page.getByRole("link", { name: "Open asset" }).first().click();
  await expect(page.getByRole("heading", { level: 1, name: `local-shell-${RUN}` })).toBeVisible();
  await expect(page.getByLabel(/^Imported from \.mcp\.json \([0-9a-f]{12}\)/).first()).toBeVisible();
  await importFile(page, "local-shell.tools.json", TOOLS);
  await expect(page.getByText("Run a command. <script>alert(1)</script>")).toBeVisible();

  // 3. The tool carries shell_exec with the import badge; the agent's profile grew; no canary anywhere.
  await page.getByRole("link", { name: "Open asset" }).first().click();
  await expect(page.getByLabel(/^Imported from local-shell\.tools\.json/).first()).toBeVisible();
  await page.goto("/imports");
  expect(await page.content()).not.toContain(CANARY);
  const after = await applies(request, agent.id);
  expect([...before].every((t) => after.has(t))).toBe(true);
  expect(after.size).toBeGreaterThan(before.size);
});
