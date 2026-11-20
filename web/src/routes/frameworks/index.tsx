// Framework and crosswalk views (U2 /frameworks, /frameworks/$crosswalkId; handoff X1 to X6, ADR 0028).
// All crosswalk text is shown as plain text, never HTML, and URLs are not made clickable.
import { useState } from "react";
import { createRoute, Link, useParams } from "@tanstack/react-router";
import { useQuery } from "@tanstack/react-query";
import type { RouteFactory } from "@/lib/routes";
import { api, type Schemas } from "@/lib/api/client";
import { humanise } from "@/lib/format";
import { EmptyState, Loading, PageHeader, PlainText, ProblemMessage, Section } from "@/components/common";
import { Pill } from "@/components/badges";
import { Field, SelectInput } from "@/components/ui/form";

type Entry = Schemas["CrosswalkEntry"];
type Coverage = Schemas["CoverageItem"];

const STATUS: Record<string, { label: string; tone: "good" | "warn" | "bad" | "neutral" }> = {
  covered: { label: "Covered", tone: "good" },
  partial: { label: "Partial", tone: "warn" },
  gap: { label: "Gap", tone: "bad" },
  not_relevant: { label: "Not relevant", tone: "neutral" },
};

const SignedPill = ({ signed }: { signed: boolean }) =>
  signed ? <Pill tone="good">Signed off</Pill> : <Pill tone="warn" title="Not signed off by the owner; for development only">Unsigned</Pill>;

function Counts({ s }: { s: Schemas["CoverageSummary"] }) {
  return (
    <span className="text-sm">
      {s.covered} covered, {s.partial} partial, {s.gap} gaps, {s.not_relevant} not relevant
    </span>
  );
}

export function FrameworksList() {
  const q = useQuery({ queryKey: ["crosswalks"], queryFn: () => api.get("/api/v1/crosswalks") });
  return (
    <div>
      <PageHeader title="Frameworks" description="How ATLAS techniques and defences map to other frameworks, and how much of each you cover. Mapped by signed rules, not by AI." />
      {q.isLoading ? (
        <Loading />
      ) : q.error ? (
        <ProblemMessage error={q.error} />
      ) : (q.data?.items ?? []).length === 0 ? (
        <EmptyState title="No crosswalks available" />
      ) : (
        <ul className="grid gap-3 md:grid-cols-2" aria-label="Crosswalks">
          {q.data!.items.map((c) => (
            <li key={c.id} className="rounded-md border border-border p-3">
              <h2 className="font-semibold">
                <Link to="/frameworks/$crosswalkId" params={{ crosswalkId: c.id }} className="underline">
                  {c.framework.name}
                </Link>
              </h2>
              <p className="mt-1 flex flex-wrap items-center gap-2 text-sm">
                <SignedPill signed={c.signed} />
                <span>Framework {c.framework.version}</span>
                <span>Crosswalk {c.version}</span>
              </p>
              <p className="mt-2 text-sm">
                {c.items_count} items, {c.entries_count} mappings
              </p>
              <Counts s={c.summary} />
            </li>
          ))}
        </ul>
      )}
    </div>
  );
}

export function FrameworkDetail({ id }: { id: string }) {
  const cw = useQuery({ queryKey: ["crosswalk", id], queryFn: () => api.get("/api/v1/crosswalks/{id}", { params: { id } }) });
  const cov = useQuery({ queryKey: ["crosswalk", id, "coverage"], queryFn: () => api.get("/api/v1/crosswalks/{id}/coverage", { params: { id } }), retry: false });
  const [filter, setFilter] = useState("");
  const [open, setOpen] = useState<string | null>(null);
  if (cw.isLoading) return <Loading />;
  if (cw.error) return <ProblemMessage error={cw.error} />;
  const c = cw.data;
  if (!c) return null;
  const covBy = new Map((cov.data?.items ?? []).map((i) => [i.item_id, i]));
  const sources = new Map(c.sources.map((s) => [s.id, s]));
  const unmapped = new Map(c.unmapped.map((u) => [u.item, u.reason]));
  const items = c.items.filter((i) => !filter || covBy.get(i.id)?.status === filter);
  return (
    <div>
      <PageHeader
        title={c.framework.name}
        description={
          <>
            <Link to="/frameworks" className="underline">
              All frameworks
            </Link>
          </>
        }
        actions={<SignedPill signed={c.signed} />}
      />
      <dl className="mb-4 grid max-w-3xl grid-cols-[auto_1fr] gap-x-4 gap-y-1 text-sm">
        <dt className="text-muted-foreground">Crosswalk</dt>
        <dd>{c.title} (version {c.version}, ATLAS {c.atlas_release})</dd>
        <dt className="text-muted-foreground">Framework</dt>
        <dd>{c.framework.name} {c.framework.version}, {c.framework.url}</dd>
        <dt className="text-muted-foreground">Licence</dt>
        <dd>{c.licence}</dd>
        <dt className="text-muted-foreground">Fingerprint</dt>
        <dd className="break-all font-mono text-xs">{c.fingerprint}</dd>
      </dl>
      {!c.signed ? <p role="note" className="mb-4 rounded-md border border-amber-700/40 bg-amber-100 px-3 py-2 text-sm text-amber-950 dark:bg-amber-950 dark:text-amber-100">This crosswalk is not signed off by the owner. Treat the mapping as a draft.</p> : null}
      {cov.error ? <ProblemMessage error={cov.error} /> : null}
      <Section title="Items">
        <div className="mb-3 max-w-xs">
          <Field label="Show status" htmlFor="fw-status">
            <SelectInput id="fw-status" value={filter} onChange={(e) => setFilter(e.target.value)}>
              <option value="">All</option>
              {Object.entries(STATUS).map(([k, v]) => (
                <option key={k} value={k}>
                  {v.label}
                </option>
              ))}
            </SelectInput>
          </Field>
        </div>
        {items.length === 0 ? (
          <EmptyState title="No items with that status" />
        ) : (
          <ul className="divide-y divide-border rounded-md border border-border">
            {items.map((i) => (
              <ItemRow
                key={i.id}
                item={i}
                cov={covBy.get(i.id)}
                entries={c.entries.filter((e) => e.item === i.id)}
                sources={sources}
                unmappedReason={unmapped.get(i.id)}
                open={open === i.id}
                toggle={() => setOpen(open === i.id ? null : i.id)}
              />
            ))}
          </ul>
        )}
      </Section>
      <Section title="Sources">
        <ul className="list-disc pl-5 text-sm">
          {c.sources.map((s) => (
            <li key={s.id}>
              {s.title}, {s.url}
            </li>
          ))}
        </ul>
      </Section>
    </div>
  );
}

function ItemRow({
  item,
  cov,
  entries,
  sources,
  unmappedReason,
  open,
  toggle,
}: {
  item: Schemas["CrosswalkItem"];
  cov?: Coverage;
  entries: Entry[];
  sources: Map<string, Schemas["CrosswalkSource"]>;
  unmappedReason?: string;
  open: boolean;
  toggle: () => void;
}) {
  const st = cov ? STATUS[cov.status] : undefined;
  const panel = `fw-${item.id}`;
  return (
    <li className="px-3 py-2 text-sm">
      <div className="flex flex-wrap items-center gap-2">
        <button type="button" onClick={toggle} aria-expanded={open} aria-controls={panel} className="text-left font-medium underline focus-visible:outline-2">
          {item.id} {item.title}
        </button>
        {st ? <Pill tone={st.tone}>{st.label}</Pill> : null}
        {item.group ? <span className="text-muted-foreground">{item.group}</span> : null}
      </div>
      {cov ? (
        <p className="text-muted-foreground">
          Exposures {cov.exposures}, defended {cov.defended}; controls in place {cov.controls_in_place} of {cov.controls_relevant}
        </p>
      ) : null}
      {open ? (
        <div id={panel} className="mt-2 space-y-2">
          {entries.length === 0 ? <PlainText>{`Not mapped. ${unmappedReason ?? ""}`}</PlainText> : null}
          {entries.map((e) => {
            const s = sources.get(e.source.ref);
            return (
              <div key={`${e.atlas}`} className="rounded border border-border p-2">
                <div className="flex flex-wrap items-center gap-2">
                  <Link
                    to={e.atlas.startsWith("AML.M") ? "/atlas/mitigations/$id" : "/atlas/techniques/$id"}
                    params={{ id: e.atlas }}
                    className="font-medium underline"
                  >
                    {e.atlas}
                  </Link>
                  <span>{e.atlas_name}</span>
                  <Pill>{humanise(e.relation)}</Pill>
                  <Pill tone={e.confidence === "high" ? "good" : e.confidence === "medium" ? "info" : "warn"}>Confidence: {e.confidence}</Pill>
                </div>
                <PlainText className="mt-1">{e.note}</PlainText>
                <p className="mt-1 text-muted-foreground">
                  Source: {e.source.kind === "published" ? "published" : "curator's judgement"}
                  {s ? `, ${s.title}` : ""}, {e.source.locator}
                </p>
              </div>
            );
          })}
        </div>
      ) : null}
    </li>
  );
}

function DetailRoute() {
  return <FrameworkDetail id={(useParams({ strict: false }) as { crosswalkId: string }).crosswalkId} />;
}

export const routes: RouteFactory = (root) => [
  createRoute({ getParentRoute: () => root, path: "/frameworks", component: FrameworksList }),
  createRoute({ getParentRoute: () => root, path: "/frameworks/$crosswalkId", component: DetailRoute }),
];
