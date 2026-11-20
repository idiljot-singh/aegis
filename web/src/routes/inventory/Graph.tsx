// Relationship graph, hand-written SVG. Columns: pointed-to-by (1 step) | this asset | points to (step 1) | points to (step 2).
// (The handoff says three columns; two outgoing steps need a fourth.) A list of the same links follows for screen readers.
import { Link, useNavigate } from "@tanstack/react-router";
import { useQueries, useQuery } from "@tanstack/react-query";
import { api } from "@/lib/api/client";
import { assetTypeLabel, useVocabulary } from "@/lib/vocabulary";
import { Loading, PageHeader, ProblemMessage, Section } from "@/components/common";
import type { Schemas } from "@/lib/api/client";

type Ref = Schemas["AssetRef"];
interface Edge {
  from: string;
  to: string;
  rel: string;
}
interface NodeBox {
  ref: Ref;
  x: number;
  y: number;
}

const W = 170;
const H = 44;
const GAP = 60;
const ROW = 64;

export function RelationshipGraph({ assetId }: { assetId: string }) {
  const vocab = useVocabulary();
  const nav = useNavigate();
  const asset = useQuery({ queryKey: ["asset", assetId], queryFn: () => api.get("/api/v1/assets/{id}", { params: { id: assetId } }) });
  const out = useQuery({ queryKey: ["links", assetId, "outgoing"], queryFn: () => api.get("/api/v1/assets/{id}/links", { params: { id: assetId }, query: { direction: "outgoing", limit: 200 } }) });
  const inc = useQuery({ queryKey: ["links", assetId, "incoming"], queryFn: () => api.get("/api/v1/assets/{id}/links", { params: { id: assetId }, query: { direction: "incoming", limit: 200 } }) });
  const step1 = [...new Map((out.data?.items ?? []).map((l) => [l.to.id, l.to])).values()].slice(0, 20);
  const step2 = useQueries({
    queries: step1.map((n) => ({
      queryKey: ["links", n.id, "outgoing"],
      queryFn: () => api.get("/api/v1/assets/{id}/links", { params: { id: n.id }, query: { direction: "outgoing", limit: 50 } }),
    })),
  });

  if (asset.isLoading || out.isLoading || inc.isLoading) return <Loading />;
  const error = asset.error ?? out.error ?? inc.error;
  if (error) return <ProblemMessage error={error} />;
  if (!asset.data) return null;

  const edges: Edge[] = [];
  for (const l of out.data?.items ?? []) edges.push({ from: assetId, to: l.to.id, rel: l.rel });
  for (const l of inc.data?.items ?? []) edges.push({ from: l.from.id, to: assetId, rel: l.rel });
  const seen = new Set([assetId, ...step1.map((n) => n.id)]);
  const incoming = [...new Map((inc.data?.items ?? []).map((l) => [l.from.id, l.from])).values()];
  incoming.forEach((n) => seen.add(n.id));
  const second: Ref[] = [];
  step2.forEach((q, i) => {
    for (const l of q.data?.items ?? []) {
      edges.push({ from: step1[i]!.id, to: l.to.id, rel: l.rel });
      if (!seen.has(l.to.id)) {
        seen.add(l.to.id);
        second.push(l.to);
      }
    }
  });

  const cols: Ref[][] = [incoming, [asset.data], step1, second];
  const rows = Math.max(1, ...cols.map((c) => c.length));
  const height = rows * ROW + 20;
  const pos = new Map<string, NodeBox>();
  cols.forEach((c, ci) => {
    const offset = ((rows - c.length) * ROW) / 2;
    c.forEach((ref, ri) => {
      if (!pos.has(ref.id)) pos.set(ref.id, { ref, x: 10 + ci * (W + GAP), y: 10 + offset + ri * ROW });
    });
  });
  const width = 20 + 4 * W + 3 * GAP;
  const label = (r: Ref) => (r.name.length > 22 ? `${r.name.slice(0, 21)}...` : r.name);

  return (
    <div>
      <PageHeader
        title={`Relationships of ${asset.data.name}`}
        description="Pointed-to-by on the left, then this asset, then what it points to, up to two steps. Select an asset to open it."
        actions={
          <Link to="/inventory/$assetId" params={{ assetId }} className="text-sm underline">
            Back to asset
          </Link>
        }
      />
      <div className="overflow-x-auto rounded-md border border-border">
        <svg viewBox={`0 0 ${width} ${height}`} width={width} height={height} role="group" aria-label="Relationship graph" className="text-foreground">
          <defs>
            <marker id="arrow" viewBox="0 0 10 10" refX="9" refY="5" markerWidth="7" markerHeight="7" orient="auto">
              <path d="M0,0 L10,5 L0,10 z" fill="currentColor" />
            </marker>
          </defs>
          {edges.map((e, i) => {
            const a = pos.get(e.from);
            const b = pos.get(e.to);
            if (!a || !b) return null;
            const forward = a.x < b.x;
            const x1 = forward ? a.x + W : a.x;
            const x2 = forward ? b.x : b.x + W;
            const y1 = a.y + H / 2;
            const y2 = b.y + H / 2;
            const mx = (x1 + x2) / 2;
            return (
              <g key={i}>
                <path d={`M${x1},${y1} C${mx},${y1} ${mx},${y2} ${x2},${y2}`} fill="none" stroke="currentColor" strokeOpacity="0.5" markerEnd="url(#arrow)" />
                <text x={mx} y={(y1 + y2) / 2 - 3} fontSize="10" textAnchor="middle" fill="currentColor">
                  {e.rel.replace(/_/g, " ")}
                </text>
              </g>
            );
          })}
          {[...pos.values()].map(({ ref, x, y }) => {
            const open = () => void nav({ to: "/inventory/$assetId/graph", params: { assetId: ref.id } });
            return (
              <g
                key={ref.id}
                role="link"
                tabIndex={0}
                aria-label={`${ref.name}, ${assetTypeLabel(vocab.data, ref.type)}`}
                onClick={open}
                onKeyDown={(e) => (e.key === "Enter" ? open() : undefined)}
                className="cursor-pointer outline-none focus-visible:[&>rect]:stroke-[3]"
              >
                <rect x={x} y={y} width={W} height={H} rx="6" fill="var(--background)" stroke={ref.id === assetId ? "var(--primary)" : "var(--border)"} strokeWidth={ref.id === assetId ? 2.5 : 1.5} />
                <text x={x + 8} y={y + 19} fontSize="12" fontWeight="600" fill="currentColor">
                  {label(ref)}
                </text>
                <text x={x + 8} y={y + 34} fontSize="10" fill="currentColor" fillOpacity="0.7">
                  {assetTypeLabel(vocab.data, ref.type)}
                </text>
              </g>
            );
          })}
        </svg>
      </div>
      <Section title="As a list" className="mt-6">
        {edges.length === 0 ? (
          <p className="text-sm text-muted-foreground">This asset has no links yet.</p>
        ) : (
          <ul className="space-y-1 text-sm">
            {edges.map((e, i) => (
              <li key={i}>
                {pos.get(e.from)?.ref.name ?? e.from} {e.rel.replace(/_/g, " ")} {pos.get(e.to)?.ref.name ?? e.to}
              </li>
            ))}
          </ul>
        )}
      </Section>
    </div>
  );
}
