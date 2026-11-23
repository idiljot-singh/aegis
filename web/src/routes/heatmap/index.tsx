// ATLAS heatmap (U2 /heatmap, handoff T1): tactics as columns in matrix order, techniques as cells, hand-written SVG.
// Colour is the rating band of the highest residual (ADR 0017); every cell also carries numbers and a defended mark,
// and a table below is the text alternative.
import { useState } from "react";
import { createRoute, Link } from "@tanstack/react-router";
import { useQuery } from "@tanstack/react-query";
import type { RouteFactory } from "@/lib/routes";
import { api, type Schemas } from "@/lib/api/client";
import { humanise } from "@/lib/format";
import { DataTable, type Column } from "@/components/DataTable";
import { EmptyState, Loading, PageHeader, ProblemMessage, Section } from "@/components/common";
import { RatingBadge } from "@/components/badges";
import { Field, SelectInput } from "@/components/ui/form";

type Cell = Schemas["HeatmapCell"];

const BANDS = [
  { rating: "critical", min: 40, fill: "#991b1b", text: "#ffffff" },
  { rating: "high", min: 20, fill: "#c2410c", text: "#ffffff" },
  { rating: "medium", min: 10, fill: "#fcd34d", text: "#1c1917" },
  { rating: "low", min: 1, fill: "#bfdbfe", text: "#1c1917" },
] as const;

/** The number a cell is coloured by: organisation max residual, asset residual (0 when the technique does not apply). */
function value(c: Cell, org: boolean): number {
  return (org ? c.max_residual : c.status === "applies" ? c.residual : 0) ?? 0;
}
function band(v: number) {
  return BANDS.find((b) => v >= b.min);
}
function defended(c: Cell, org: boolean): boolean {
  return org ? (c.defended ?? 0) > 0 : c.status === "applies" && c.f !== null && c.f !== undefined && c.f <= 2;
}
function describe(c: Cell, org: boolean): string {
  const base = `${c.technique_id} ${c.name}`;
  if (org) return `${base}: applies to ${c.applies ?? 0} assets, ${c.undetermined ?? 0} undetermined, ${c.defended ?? 0} defended, highest residual ${c.max_residual ?? 0}`;
  return c.status ? `${base}: ${humanise(c.status)}, residual ${c.residual ?? 0}${defended(c, false) ? ", defended" : ""}` : `${base}: not on this profile`;
}
const active = (c: Cell, org: boolean) => (org ? (c.applies ?? 0) + (c.undetermined ?? 0) > 0 : !!c.status);

const W = 118;
const H = 38;
const GAP = 4;
const HEAD = 44;

export function HeatmapScreen() {
  const [assetId, setAssetId] = useState("");
  const [selected, setSelected] = useState<string | null>(null);
  const assets = useQuery({ queryKey: ["assets", "picker"], queryFn: () => api.get("/api/v1/assets", { query: { limit: 200 } }), retry: false });
  const q = useQuery({ queryKey: ["heatmap", assetId], queryFn: () => api.get("/api/v1/heatmap", { query: { asset_id: assetId || undefined } }) });
  return (
    <div>
      <PageHeader title="Heatmap" description="The ATLAS matrix coloured by how exposed you are. Pick a cell to see what is behind it." />
      <div className="mb-4 max-w-xs">
        <Field label="Scope" htmlFor="hm-scope">
          <SelectInput
            id="hm-scope"
            value={assetId}
            onChange={(e) => {
              setAssetId(e.target.value);
              setSelected(null);
            }}
          >
            <option value="">Whole organisation</option>
            {(assets.data?.items ?? []).map((a) => (
              <option key={a.id} value={a.id}>
                {a.name}
              </option>
            ))}
          </SelectInput>
        </Field>
      </div>
      {q.isLoading ? <Loading /> : q.error ? <ProblemMessage error={q.error} /> : q.data ? <Matrix h={q.data} selected={selected} onSelect={setSelected} /> : null}
    </div>
  );
}

function Matrix({ h, selected, onSelect }: { h: Schemas["Heatmap"]; selected: string | null; onSelect: (id: string | null) => void }) {
  const org = h.scope === "organisation";
  const tactics = [...h.tactics].sort((a, b) => a.position - b.position);
  const columns = tactics.map((t) => ({
    t,
    cells: h.cells.filter((c) => c.tactic_ids.includes(t.id)).sort((a, b) => a.technique_id.localeCompare(b.technique_id)),
  }));
  const rows = Math.max(1, ...columns.map((c) => c.cells.length));
  const width = columns.length * (W + GAP);
  const height = HEAD + rows * (H + GAP);
  const nDefended = h.cells.filter((c) => defended(c, org)).length;
  const nExposed = h.cells.filter((c) => (org ? (c.applies ?? 0) > 0 : c.status === "applies")).length;
  const sel = h.cells.find((c) => c.technique_id === selected) ?? null;
  const exposed = h.cells.filter((c) => active(c, org));

  if (h.cells.length === 0) return <EmptyState title="Nothing to draw yet">Assess an asset first.</EmptyState>;

  const cols: Column<Cell>[] = org
    ? [
        { key: "id", header: "Technique", cell: (c) => c.technique_id },
        { key: "n", header: "Name", cell: (c) => c.name },
        { key: "a", header: "Applies to", numeric: true, cell: (c) => c.applies ?? 0 },
        { key: "u", header: "Undetermined", numeric: true, cell: (c) => c.undetermined ?? 0 },
        { key: "d", header: "Defended", numeric: true, cell: (c) => c.defended ?? 0 },
        { key: "r", header: "Highest residual", numeric: true, cell: (c) => c.max_residual ?? 0 },
      ]
    : [
        { key: "id", header: "Technique", cell: (c) => c.technique_id },
        { key: "n", header: "Name", cell: (c) => c.name },
        { key: "s", header: "Status", cell: (c) => humanise(c.status ?? "") },
        { key: "r", header: "Residual", numeric: true, cell: (c) => c.residual ?? 0 },
        { key: "f", header: "Defence factor", numeric: true, cell: (c) => c.f ?? "-" },
        { key: "d", header: "Defended", cell: (c) => (defended(c, false) ? "Yes" : "No") },
      ];

  return (
    <>
      <p className="mb-2 text-sm">
        {h.scope === "organisation" ? "Organisation" : `Asset ${h.asset?.name ?? ""}`}, ATLAS {h.atlas_release}: <strong>{nExposed}</strong> techniques apply, <strong>{nDefended}</strong> defended.
      </p>
      <ul className="mb-3 flex flex-wrap items-center gap-3 text-xs" aria-label="Legend">
        {BANDS.map((b) => (
          <li key={b.rating} className="flex items-center gap-1">
            <span aria-hidden="true" className="inline-block size-3 rounded-sm border border-border" style={{ background: b.fill }} />
            {humanise(b.rating)} ({b.min}
            {b.rating === "critical" ? "+" : ` to ${BANDS[BANDS.findIndex((x) => x.rating === b.rating) - 1]!.min - 1}`})
          </li>
        ))}
        <li>R = {org ? "highest residual" : "residual"}</li>
        <li>D = defended (a control is implemented or verified, count of assets in the organisation view)</li>
        <li>Dashed outline = only undetermined</li>
      </ul>
      <div className="overflow-x-auto rounded-md border border-border bg-card p-2">
        <svg viewBox={`0 0 ${width} ${height}`} width={width} height={height} role="group" aria-label={`ATLAS heatmap, ${h.scope}`} className="max-w-none text-foreground">
          {columns.map(({ t, cells }, ci) => {
            const x0 = ci * (W + GAP);
            return (
              <g key={t.id}>
                <text x={x0} y={16} fontSize="11" fontWeight="600" fill="currentColor">
                  {t.name.length > 20 ? `${t.name.slice(0, 19)}…` : t.name}
                </text>
                <text x={x0} y={30} fontSize="10" fill="currentColor" opacity="0.7">
                  {t.id}
                </text>
                {cells.map((c, ri) => {
                  const v = value(c, org);
                  const b = band(v);
                  const on = active(c, org);
                  const def = defended(c, org);
                  const only = org && (c.applies ?? 0) === 0 && (c.undetermined ?? 0) > 0;
                  const fill = b?.fill ?? (on ? "#e5e7eb" : "transparent");
                  const text = b?.text ?? "#1c1917";
                  const y = HEAD + ri * (H + GAP);
                  const key = `${t.id}-${c.technique_id}`;
                  const isSel = c.technique_id === selected;
                  const line2 = org ? `R${c.max_residual ?? 0} · ${c.applies ?? 0} apply${def ? ` · D${c.defended}` : ""}` : `R${c.residual ?? 0}${def ? " · D" : ""}`;
                  // WCAG 2.5.3: the accessible name starts with the visible text.
                  const shown = `${c.technique_id.replace("AML.", "")}${on ? ` ${line2}` : ""}`;
                  return (
                    <g
                      key={key}
                      role="button"
                      tabIndex={0}
                      aria-pressed={isSel}
                      aria-label={`${shown}. ${describe(c, org)}`}
                      onClick={() => onSelect(isSel ? null : c.technique_id)}
                      onKeyDown={(e) => {
                        if (e.key === "Enter" || e.key === " ") {
                          e.preventDefault();
                          onSelect(isSel ? null : c.technique_id);
                        }
                      }}
                      className="cursor-pointer outline-none focus-visible:[&>rect]:stroke-[3]"
                    >
                      <rect
                        x={x0}
                        y={y}
                        width={W}
                        height={H}
                        rx="3"
                        fill={fill}
                        stroke={isSel ? "#2563eb" : def ? "#166534" : "currentColor"}
                        strokeOpacity={isSel || def || on ? 1 : 0.25}
                        strokeWidth={isSel || def ? 3 : 1}
                        strokeDasharray={only ? "4 3" : undefined}
                      />
                      <text x={x0 + 5} y={y + 14} fontSize="10" fontWeight="600" fill={on ? text : "currentColor"}>
                        {c.technique_id.replace("AML.", "")}
                      </text>
                      {on ? (
                        <text x={x0 + 5} y={y + 29} fontSize="10" fill={text}>
                          {` ${line2}`}
                        </text>
                      ) : null}
                    </g>
                  );
                })}
              </g>
            );
          })}
        </svg>
      </div>
      {sel ? <Detail c={sel} org={org} assetId={h.asset?.id} onClose={() => onSelect(null)} /> : <p className="mt-2 text-sm text-muted-foreground">Select a cell, with the mouse or with Tab and Enter, to see its details.</p>}
      <Section title="Techniques that apply, as a table" className="mt-6">
        {exposed.length === 0 ? (
          <EmptyState title="No technique applies or is undetermined" />
        ) : (
          <DataTable caption="Techniques on the heatmap with something to report" columns={cols} rows={exposed} rowKey={(c) => c.technique_id} />
        )}
      </Section>
    </>
  );
}

function Detail({ c, org, assetId, onClose }: { c: Cell; org: boolean; assetId?: string; onClose: () => void }) {
  const findings = useQuery({
    queryKey: ["findings", "technique", c.technique_id],
    enabled: org && (c.applies ?? 0) + (c.undetermined ?? 0) > 0,
    queryFn: () => api.get("/api/v1/findings", { query: { technique_id: c.technique_id, limit: 100 } }),
    retry: false,
  });
  const seen = new Map<string, Schemas["AssetRef"]>();
  for (const f of findings.data?.items ?? []) seen.set(f.asset.id, f.asset);
  return (
    <section aria-label={`Details for ${c.technique_id}`} className="mt-3 rounded-md border border-border p-3 text-sm">
      <div className="flex flex-wrap items-center justify-between gap-2">
        <h2 className="font-semibold">
          <Link to="/atlas/techniques/$id" params={{ id: c.technique_id }} className="underline">
            {c.technique_id}
          </Link>{" "}
          {c.name}
        </h2>
        <button type="button" onClick={onClose} className="rounded px-2 py-1 underline focus-visible:outline-2">
          Close details
        </button>
      </div>
      {org ? (
        <>
          <p className="mt-1">
            Applies to {c.applies ?? 0} assets, undetermined on {c.undetermined ?? 0}, defended on {c.defended ?? 0}. Highest residual {c.max_residual ?? 0}.
          </p>
          {findings.isLoading ? <Loading /> : findings.error ? <ProblemMessage error={findings.error} /> : seen.size > 0 ? (
            <ul className="mt-2 list-disc pl-5">
              {[...seen.values()].map((a) => (
                <li key={a.id}>
                  <Link to="/profile/$assetId" params={{ assetId: a.id }} hash={`tech-${c.technique_id}`} className="underline">
                    {a.name}
                  </Link>
                </li>
              ))}
            </ul>
          ) : null}
        </>
      ) : (
        <p className="mt-1 flex flex-wrap items-center gap-2">
          {c.status ? (
            <>
              {humanise(c.status)}, residual {c.residual ?? 0}, defence factor {c.f ?? "-"}
              {c.counted === false ? " (counted once with its family)" : ""}.
              {defended(c, false) ? " Defended." : ""}
              {assetId ? (
                <Link to="/profile/$assetId" params={{ assetId }} hash={`tech-${c.technique_id}`} className="underline">
                  Open on the profile
                </Link>
              ) : null}
            </>
          ) : (
            "Not on this asset's profile."
          )}
          {c.residual ? <RatingBadge rating={band(c.residual)?.rating ?? "none"} score={c.residual} /> : null}
        </p>
      )}
    </section>
  );
}

export const routes: RouteFactory = (root) => [createRoute({ getParentRoute: () => root, path: "/heatmap", component: HeatmapScreen })];
