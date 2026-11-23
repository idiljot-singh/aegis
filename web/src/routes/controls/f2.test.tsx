// Component tests for the F2 screens (controls, risk, heatmap, trends, frameworks, reports) with mocked fetch.
import "@testing-library/jest-dom/vitest";
import { screen, within, waitFor } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { renderApp, SESSION } from "@/test/helpers";

const ASSET = { id: "a1", name: "ra1-agent", type: "agent" };
const session = (perms: string[]) => ({ ...SESSION, permissions: ["assessments:read", "controls:read", "atlas:read", ...perms] });
const CONTROL = {
  id: "c1",
  asset: ASSET,
  mitigation: { id: "AML.M0001", name: "Limit model access" },
  status: "open",
  engine_state: "not_recorded",
  relevant: true,
  owner: null,
  due_on: null,
  overdue: false,
  note: "",
  reverify_due: false,
  evidence_count: 0,
  status_changed_at: "2026-11-01T00:00:00Z",
  created_at: "2026-11-01T00:00:00Z",
  updated_at: "2026-11-01T00:00:00Z",
  techniques: [{ technique_id: "AML.T0002", name: "Exfil", status: "applies", residual: 44 }],
};
const problem = (status: number, code: string) =>
  new Response(JSON.stringify({ code, title: code, status, type: "x" }), { status, headers: { "Content-Type": "application/problem+json" } });

test("controls list: ranked rows link to the control, overdue shown in words", async () => {
  renderApp("/controls", {
    "GET /api/v1/controls": { items: [{ ...CONTROL, overdue: true, due_on: "2026-01-01" }] },
    "GET /api/v1/assets": { items: [ASSET] },
  });
  expect(await screen.findByRole("link", { name: "Limit model access" })).toHaveAttribute("href", "/controls/c1");
  expect(screen.getByText("Overdue")).toBeInTheDocument();
});

test("control detail: developer can add link evidence and mark implemented; verify and withdraw are hidden", async () => {
  const calls = renderApp("/controls/c1", {
    "GET /api/v1/session": session(["controls:implement"]),
    "GET /api/v1/controls/c1": CONTROL,
    "GET /api/v1/controls/c1/evidence": { items: [] },
    "POST /api/v1/controls/c1/evidence/link": { id: "e1", control_id: "c1", kind: "link", title: "Run", url: "https://example.com/1", created_at: "2026-11-02T00:00:00Z", purged: false },
    "POST /api/v1/controls/c1/progress": { ...CONTROL, status: "implemented" },
  });
  await screen.findByRole("heading", { name: "Limit model access" });
  expect(screen.queryByRole("button", { name: "Verify control" })).not.toBeInTheDocument();
  expect(screen.queryByRole("button", { name: "Mark not applicable" })).not.toBeInTheDocument();
  await userEvent.click(screen.getByRole("button", { name: "Add link" }));
  await userEvent.type(screen.getByLabelText("Title"), "Pipeline run");
  await userEvent.type(screen.getByLabelText(/URL/), "https://example.com/runs/1");
  await userEvent.click(screen.getByRole("button", { name: "Save link" }));
  await waitFor(() => expect(calls.some((c) => c.method === "POST" && c.url.pathname.endsWith("/evidence/link"))).toBe(true));
  await userEvent.click(screen.getByRole("button", { name: "Mark implemented" }));
  await waitFor(() => expect(calls.find((c) => c.url.pathname.endsWith("/progress"))?.init?.body).toBe(JSON.stringify({ status: "implemented" })));
});

test("control detail: analyst sees verify; same_person and 501 become sentences", async () => {
  renderApp("/controls/c1", {
    "GET /api/v1/session": session(["controls:implement", "controls:write"]),
    "GET /api/v1/controls/c1": { ...CONTROL, status: "implemented", evidence_count: 1 },
    "GET /api/v1/controls/c1/evidence": () => problem(501, "not_implemented"),
    "PATCH /api/v1/controls/c1": () => problem(409, "same_person"),
  });
  await userEvent.click(await screen.findByRole("button", { name: "Verify control" }));
  expect((await screen.findAllByRole("alert")).some((a) => /different person/.test(a.textContent ?? ""))).toBe(true);
  expect(screen.getByText("This part is not available yet.")).toBeInTheDocument();
});

test("control detail: evidence title and file name are plain text, withdrawn marked", async () => {
  renderApp("/controls/c1", {
    "GET /api/v1/session": session(["controls:implement", "controls:write"]),
    "GET /api/v1/controls/c1": CONTROL,
    "GET /api/v1/controls/c1/evidence": {
      items: [{ id: "e2", control_id: "c1", kind: "file", title: "<img src=x onerror=alert(1)>", file_name: "<b>x</b>.pdf", size_bytes: 2048, created_at: "2026-11-02T00:00:00Z", purged: false, withdrawn_at: "2026-11-03T00:00:00Z", withdraw_reason: "wrong file" }],
    },
  });
  expect(await screen.findByText("<img src=x onerror=alert(1)>")).toBeInTheDocument();
  expect(document.querySelector("img")).toBeNull();
  expect(screen.getByText("Withdrawn")).toBeInTheDocument();
  expect(screen.getByRole("link", { name: "Download" })).toHaveAttribute("href", "/api/v1/evidence/e2/content");
});

const RA = (o: object) => ({
  id: "r1",
  asset: ASSET,
  technique_id: "AML.T0002",
  technique_name: "Exfil",
  reason: "Waiting for the vendor patch <script>x</script>",
  expires_on: "2099-01-01",
  status: "requested",
  expiring_soon: false,
  requested_by: { id: "u1", display_name: "Ann Analyst" },
  requested_at: "2026-11-01T00:00:00Z",
  ...o,
});

test("risk register: cannot approve your own request; another person's can be approved", async () => {
  const calls = renderApp("/risk", {
    "GET /api/v1/session": session(["risk:approve", "risk:request"]),
    "GET /api/v1/risk-acceptances": { items: [RA({}), RA({ id: "r2", requested_by: { id: "u9", display_name: null } })] },
    "POST /api/v1/risk-acceptances/r2/approve": RA({ id: "r2", status: "active" }),
  });
  expect(await screen.findAllByText(/Waiting for the vendor patch/)).toHaveLength(2);
  expect(screen.getByText(/different approver must decide/)).toBeInTheDocument();
  expect(screen.getByText(/Former member/)).toBeInTheDocument();
  expect(screen.getAllByRole("button", { name: "Approve" })).toHaveLength(1);
  await userEvent.click(screen.getByRole("button", { name: "Approve" }));
  await userEvent.click(screen.getByRole("button", { name: "Confirm approval" }));
  await waitFor(() => expect(calls.some((c) => c.method === "POST" && c.url.pathname === "/api/v1/risk-acceptances/r2/approve")).toBe(true));
});

test("risk register: expiring soon and expired are worded; reject needs a note", async () => {
  renderApp("/risk", {
    "GET /api/v1/session": session(["risk:approve"]),
    "GET /api/v1/risk-acceptances": { items: [RA({ id: "r3", status: "active", expiring_soon: true, expires_on: "2026-11-25" }), RA({ id: "r4", requested_by: { id: "u9", display_name: "Bob" } })] },
  });
  await screen.findByRole("heading", { name: /Active/ });
  expect(screen.getAllByText(/Expires in/).length).toBeGreaterThan(0);
  await userEvent.click(screen.getByRole("button", { name: "Reject" }));
  expect(screen.getByRole("button", { name: "Confirm rejection" })).toBeDisabled();
});

test("risk request form prefilled from the profile and posts", async () => {
  const calls = renderApp("/risk/new?asset=a1&technique=AML.T0002", {
    "GET /api/v1/session": session(["risk:request"]),
    "GET /api/v1/assets": { items: [ASSET] },
    "POST /api/v1/risk-acceptances": RA({}),
    "GET /api/v1/risk-acceptances": { items: [] },
  });
  expect(await screen.findByLabelText("Technique ID")).toHaveValue("AML.T0002");
  await userEvent.type(screen.getByLabelText(/Reason/), "Vendor patch lands next month, mitigated by network rules meanwhile.");
  await userEvent.click(screen.getByRole("button", { name: "Request acceptance" }));
  await waitFor(() => expect(calls.some((c) => c.method === "POST" && c.url.pathname === "/api/v1/risk-acceptances")).toBe(true));
});

const HEAT_ORG = {
  scope: "organisation",
  asset: null,
  atlas_release: "2026.10",
  tactics: [{ id: "AML.TA0001", name: "Reconnaissance", position: 1 }],
  cells: [
    { technique_id: "AML.T0002", name: "Exfil", tactic_ids: ["AML.TA0001"], applies: 2, undetermined: 0, defended: 1, max_residual: 44 },
    { technique_id: "AML.T0003", name: "Other", tactic_ids: ["AML.TA0001"], applies: 0, undetermined: 0, defended: 0, max_residual: 0 },
  ],
};

test("heatmap: cell carries words and numbers, opens affected assets, table alternative", async () => {
  renderApp("/heatmap", {
    "GET /api/v1/heatmap": HEAT_ORG,
    "GET /api/v1/assets": { items: [ASSET] },
    "GET /api/v1/findings": { items: [{ asset: ASSET, technique_id: "AML.T0002" }] },
  });
  const cell = await screen.findByRole("button", { name: /AML.T0002 Exfil: applies to 2 assets, 0 undetermined, 1 defended, highest residual 44/ });
  expect(screen.getAllByText(/defended/).length).toBeGreaterThan(0);
  await userEvent.click(cell);
  const panel = await screen.findByRole("region", { name: "Details for AML.T0002" });
  expect(await within(panel).findByRole("link", { name: "ra1-agent" })).toHaveAttribute("href", "/profile/a1#tech-AML.T0002");
  expect(screen.getByRole("table", { name: /Techniques on the heatmap/ })).toBeInTheDocument();
});

test("heatmap: asset scope reads asset_id and shows status and residual", async () => {
  const calls = renderApp("/heatmap", {
    "GET /api/v1/heatmap": (u: URL) =>
      u.searchParams.get("asset_id")
        ? { scope: "asset", asset: ASSET, atlas_release: "2026.10", tactics: HEAT_ORG.tactics, cells: [{ technique_id: "AML.T0002", name: "Exfil", tactic_ids: ["AML.TA0001"], status: "applies", residual: 22, f: 2, counted: true }] }
        : HEAT_ORG,
    "GET /api/v1/assets": { items: [ASSET] },
  });
  await screen.findByRole("button", { name: /AML.T0002/ });
  await userEvent.selectOptions(screen.getByLabelText("Scope"), "a1");
  expect(await screen.findByRole("button", { name: "T0002 R22 · D. AML.T0002 Exfil: Applies, residual 22, defended" })).toBeInTheDocument();
  expect(calls.some((c) => c.url.pathname === "/api/v1/heatmap" && c.url.searchParams.get("asset_id") === "a1")).toBe(true);
});

test("trends: scoring change is announced, charts have a table", async () => {
  const p = (d: string, score: number, o: object = {}) => ({
    bucket_start: d, snapshot_id: d, created_at: `${d}T00:00:00Z`, assets_total: 2, assets_assessed: 2, score_total: score, potential_score_total: score + 5,
    rating_counts: {}, blockers: 1, controls_relevant: 4, controls_implemented: 1, controls_verified: 1, scoring_version: 1, rule_set: { id: "r", version: "1", signed: true, bundle_sha256: "x" }, scoring_changed: false, rules_changed: false, ...o,
  });
  renderApp("/trends", {
    "GET /api/v1/trends": { items: [p("2026-10-05", 80), p("2026-10-12", 60, { scoring_changed: true })] },
    "GET /api/v1/compare": {
      from: { date: "2026-10-22", snapshot: null },
      to: { date: "2026-11-21", snapshot: null },
      scoring_changed: false,
      rules_changed: false,
      assets: { items: [{ asset: ASSET, deleted: false, from: null, to: null, techniques: [{ technique_id: "AML.T0002", name: "Exfil", change: "removed", from: { status: "applies", residual: 44 }, to: null }], facts: [{ asset_id: "a1", attribute: "internet_exposed", from: true, to: false }], links: [], controls: [] }] },
    },
  });
  expect(await screen.findByRole("note")).toHaveTextContent(/scoring method changed/);
  expect(screen.getAllByText("Show as table").length).toBe(3);
  expect(screen.getByRole("img", { name: /Control coverage/ })).toBeInTheDocument();
  expect(await screen.findByText(/internet_exposed: true → false/)).toBeInTheDocument();
  expect(screen.getByText(/Removed: AML.T0002 Exfil/)).toBeInTheDocument();
});

test("frameworks: unsigned shown; relation, confidence and source on an item; text stays text", async () => {
  renderApp("/frameworks/owasp-llm-top10", {
    "GET /api/v1/crosswalks/owasp-llm-top10": {
      id: "owasp-llm-top10", version: "1.0.0", title: "ATLAS to OWASP", atlas_release: "2026.10", fingerprint: "ab".repeat(32), signed: false, licence: "CC BY-SA",
      framework: { name: "OWASP LLM Top 10", version: "2025", url: "https://genai.owasp.org" },
      sources: [{ id: "s1", title: "OWASP 2025", url: "https://genai.owasp.org" }],
      items: [{ id: "LLM01", title: "Prompt Injection", group: null }, { id: "LLM02", title: "Other", group: null }],
      entries: [{ atlas: "AML.T0051", atlas_name: "LLM Prompt Injection", item: "LLM01", relation: "equivalent", confidence: "high", note: "<b>Same attack</b> as described.", source: { kind: "published", ref: "s1", locator: "LLM01:2025" } }],
      unmapped: [{ item: "LLM02", reason: "No ATLAS counterpart exists." }],
    },
    "GET /api/v1/crosswalks/owasp-llm-top10/coverage": { items: [{ item_id: "LLM01", title: "Prompt Injection", status: "gap", exposures: 2, defended: 0, controls_relevant: 3, controls_in_place: 0, technique_ids: ["AML.T0051"], mitigation_ids: [] }] },
  });
  expect(await screen.findByText("Unsigned")).toBeInTheDocument();
  expect((await screen.findAllByText("Gap")).length).toBeGreaterThan(1);
  await userEvent.click(screen.getByRole("button", { name: /LLM01 Prompt Injection/ }));
  expect(screen.getByText("Equivalent")).toBeInTheDocument();
  expect(screen.getByText("Confidence: high")).toBeInTheDocument();
  expect(screen.getByText(/OWASP 2025, LLM01:2025/)).toBeInTheDocument();
  expect(screen.getByText("<b>Same attack</b> as described.")).toBeInTheDocument();
});

test("frameworks list shows signed status and counts", async () => {
  renderApp("/frameworks", {
    "GET /api/v1/crosswalks": { items: [{ id: "mitre-attack", version: "1.0.0", title: "t", framework: { name: "MITRE ATT&CK", version: "v16", url: "https://x" }, licence: "l", signed: true, fingerprint: "f", items_count: 10, entries_count: 20, summary: { covered: 1, partial: 2, gap: 3, not_relevant: 4 } }] },
  });
  expect(await screen.findByRole("link", { name: "MITRE ATT&CK" })).toHaveAttribute("href", "/frameworks/mitre-attack");
  expect(screen.getByText("Signed off")).toBeInTheDocument();
  expect(screen.getByText(/1 covered, 2 partial, 3 gaps, 4 not relevant/)).toBeInTheDocument();
});

test("reports: download links go to the export routes", async () => {
  renderApp("/reports", { "GET /api/v1/assets": { items: [ASSET] } });
  expect(await screen.findByRole("link", { name: "Organisation report (PDF)" })).toHaveAttribute("href", "/api/v1/reports/organisation.pdf");
  expect(screen.getByRole("link", { name: "Controls (CSV)" })).toHaveAttribute("href", "/api/v1/exports/controls.csv");
  expect(screen.getByRole("link", { name: /Navigator layer, organisation/ })).toHaveAttribute("href", "/api/v1/exports/navigator-layer.json");
  await userEvent.selectOptions(await screen.findByLabelText("Asset"), "a1");
  expect(screen.getByRole("link", { name: "Asset report (PDF)" })).toHaveAttribute("href", "/api/v1/reports/assets/a1.pdf");
});
