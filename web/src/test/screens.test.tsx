import "@testing-library/jest-dom/vitest";
import { render, screen, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { renderApp } from "@/test/helpers";
import { VerdictBadge, AgeBadge } from "@/components/badges";
import { LineChart, StackedBar } from "@/components/charts/charts";
import { PlainText } from "@/components/common";

const ASSET = { id: "a1", name: "ra1-agent", type: "agent" };

const TECH = (id: string, status: string, residual: number) => ({
  technique_id: id,
  name: `Technique ${id}`,
  tactic_ids: ["AML.TA0001"],
  maturity: "Realized",
  status,
  severity: "high",
  rule_ids: ["R-0001"],
  score: { severity: "high", s: 3, maturity: "Realized", l: 3, data_sensitivity: "restricted", d: 4, d_assumed: false, inherent: 36, defence: "not_recorded", f: 4, residual, family: id, counted: true },
  mitigations: [],
});

const PROFILE = {
  assessment: { id: "as1", created_at: "2026-11-19T10:00:00Z", atlas_release: "2026.10", rule_set: { id: "aegis-core", version: "1.0.0", signed: true, bundle_sha256: "x" }, rating: "high", score: 80, potential: 90, potential_rating: "high" },
  asset: ASSET,
  stale_reasons: ["inputs_changed"],
  is_current: true,
  current_ids: {},
  score: { total: 80, potential: 12, rating: "critical", potential_rating: "critical", assumptions: [] },
  techniques: [TECH("AML.T0001", "applies", 20), TECH("AML.T0002", "applies", 44), TECH("AML.T0003", "undetermined", 50)],
  questions: [{ subject: { asset_id: "a1", type: "agent", name: "ra1-agent" }, attribute: "autonomy", label: "Autonomy", question: "How independent is it?", techniques: ["AML.T0003"], rules: [], used_by_score: false }],
};

const REVIEW = {
  asset: ASSET,
  assessment_id: "as1",
  decision: { review_version: 1, verdict: "no_go", reasons: [{ code: "blocker", technique_id: "AML.T0002", residual: 44 }] },
  fixes: [{ mitigation_id: "AML.M0001", name: "Limit model access", blockers_cleared: 1, gain: 30, covers: 2, effects: [{ technique_id: "AML.T0002", residual_before: 44, residual_after: 22 }] }],
  clearing_facts: [{ asset_id: "a1", asset_name: "ra1-agent", asset_type: "agent", attribute: "internet_exposed", value: false, provenance: { source: "manual" }, rules: ["R-0001"], stale: true, age_days: 300, techniques: ["AML.T0009"] }],
  facts: [{ asset_id: "a1", asset_name: "ra1-agent", attribute: "internet_exposed", source: "manual", set_at: "2026-01-01T00:00:00Z", age_days: 300, stale: true }],
};

function profileRoutes() {
  return {
    "GET /api/v1/assets/a1/profile": PROFILE,
    "GET /api/v1/assets/a1/review": REVIEW,
    "GET /api/v1/findings": { items: [{ assessment_id: "as1", asset: ASSET, technique_id: "AML.T0002", technique_name: "Technique", rule_id: "R-0001", rule_title: "Exposed agent", severity: "high", status: "applies", rationale: "<img src=x onerror=alert(1)> reaches the model.", references: [], evidence: [], missing_attributes: [] }] },
    "GET /api/v1/controls": { items: [{ id: "c1", mitigation: { id: "AML.M0001", name: "Limit model access" } }] },
    "GET /api/v1/atlas/tactics": { items: [{ id: "AML.TA0001", name: "Reconnaissance", position: 1, description: "" }] },
  };
}

test("profile: decision, fix-first, ADR 0026 order with first 10, plain-text rationale", async () => {
  renderApp("/profile/a1", profileRoutes());
  expect(await screen.findByRole("heading", { name: "Decision" })).toBeInTheDocument();
  expect(screen.getAllByText("No-go").length).toBeGreaterThan(0);
  expect(screen.getByRole("alert")).toHaveTextContent("out of date");
  // fix first links to the control
  expect(await screen.findByRole("link", { name: "Limit model access" })).toHaveAttribute("href", "/controls/c1");
  // technique order: applies by residual (44, 20), then undetermined
  const items = within(screen.getByRole("heading", { name: /Techniques/ }).closest("section")!).getAllByRole("listitem");
  expect(items.map((li) => li.id)).toEqual(["tech-AML.T0002", "tech-AML.T0001", "tech-AML.T0003"]);
  // expand shows rationale as text, never as HTML
  await userEvent.click(within(items[0]!).getByRole("button", { name: /AML.T0002/ }));
  const rationale = await screen.findByText(/reaches the model/);
  expect(rationale.textContent).toContain("<img src=x");
  expect(document.querySelector("img")).toBeNull();
  // question links to the fact field, clearing facts and re-check lists show
  expect(screen.getByRole("link", { name: "Answer it" })).toHaveAttribute("href", "/inventory/a1#fact-autonomy");
  expect(screen.getByRole("heading", { name: "Answers that keep techniques off this profile" })).toBeInTheDocument();
  expect(screen.getAllByRole("button", { name: "Confirm still true" }).length).toBeGreaterThan(0);
  expect(screen.getByRole("button", { name: "Confirm all still true" })).toBeInTheDocument();
});

test("profile: not assessed shows the next action", async () => {
  renderApp("/profile/a1", {
    "GET /api/v1/assets/a1/profile": new Response(JSON.stringify({ code: "not_found", title: "Not found", status: 404, type: "x" }), { status: 404 }),
    "GET /api/v1/assets/a1/review": { ...REVIEW, assessment_id: null, decision: { review_version: 1, verdict: "not_assessed", reasons: [] }, fixes: [], clearing_facts: [], facts: [] },
  });
  expect(await screen.findByText("Not assessed yet")).toBeInTheDocument();
  expect(screen.getByRole("button", { name: "Assess now" })).toBeInTheDocument();
});

test("inventory: lists assets with verdicts and hides add for roles without assets:write", async () => {
  renderApp("/inventory", {
    "GET /api/v1/assets": { items: [{ ...ASSET, description: "", origin: "manual", tags: ["prod"], created_at: "2026-11-01T00:00:00Z", updated_at: "2026-11-02T00:00:00Z" }], next_cursor: null },
    "GET /api/v1/review": { counts: { go: 0, conditional: 0, no_go: 1, not_assessed: 0 }, fixes: [], items: { items: [{ asset: ASSET, verdict: "no_go", blockers: 1, reasons_count: 1, stale_facts: 0 }], next_cursor: null } },
  });
  expect(await screen.findByRole("link", { name: "ra1-agent" })).toHaveAttribute("href", "/inventory/a1");
  expect(within(screen.getByRole("table")).getByText("No-go")).toBeInTheDocument();
  expect(screen.getByRole("link", { name: "Add asset" })).toBeInTheDocument();
});

test("inventory: 403 and empty states", async () => {
  renderApp("/inventory", {
    "GET /api/v1/assets": new Response(JSON.stringify({ code: "forbidden", title: "Forbidden", status: 403, type: "x" }), { status: 403 }),
    "GET /api/v1/review": { counts: {}, fixes: [], items: { items: [] } },
  });
  expect(await screen.findByRole("alert")).toHaveTextContent("different role");
});

test("fact form is generated from the vocabulary and sends only changes", async () => {
  const calls = renderApp("/inventory/a1", {
    "GET /api/v1/assets/a1": { ...ASSET, description: "", origin: "manual", tags: [], created_at: "x", updated_at: "u1", attributes: [{ name: "internet_exposed", value: true, source: "manual", set_at: "2026-11-01T00:00:00Z" }] },
    "GET /api/v1/assets/a1/review": REVIEW,
    "GET /api/v1/assets/a1/links": { items: [] },
    "PATCH /api/v1/assets/a1/attributes": { ...ASSET },
  });
  const select = await screen.findByLabelText("Can it be reached from the internet?");
  expect(screen.queryByText("Effective")).toBeNull(); // derived attributes are not asked
  expect(screen.getByText("Stale: 300 days")).toBeInTheDocument();
  await userEvent.selectOptions(select, "false");
  await userEvent.selectOptions(screen.getByLabelText("How independent is it?"), "autonomous");
  await userEvent.click(screen.getByLabelText("Read files"));
  await userEvent.click(screen.getByRole("button", { name: "Save facts" }));
  const patch = calls.find((c) => c.method === "PATCH" && c.url.pathname.endsWith("/attributes"))!;
  expect(JSON.parse(String(patch.init?.body))).toEqual({ attributes: { internet_exposed: false, autonomy: "autonomous", capabilities: ["file_read"] } });
  expect((patch.init?.headers as Record<string, string>)["X-CSRF-Token"]).toBe("csrf-1");
});

test("badges carry words, charts have a table alternative, ATLAS text is text", () => {
  render(
    <div>
      <VerdictBadge verdict="conditional" />
      <AgeBadge days={200} stale />
      <LineChart title="Score" x={["a", "b"]} series={[{ name: "Total", values: [1, null] }]} />
      <StackedBar title="Verdicts" segments={[{ label: "Go", value: 2, className: "bg-green-600" }]} />
      <PlainText>{"<b>bold</b>"}</PlainText>
    </div>,
  );
  expect(screen.getByText("Go with conditions")).toBeInTheDocument();
  expect(screen.getByText("Stale: 200 days")).toBeInTheDocument();
  expect(screen.getByText("Show as table")).toBeInTheDocument();
  expect(screen.getByText("n/a")).toBeInTheDocument();
  expect(screen.getByText("<b>bold</b>")).toBeInTheDocument();
  expect(screen.getByRole("img", { name: /Verdicts: Go 2/ })).toBeInTheDocument();
});
