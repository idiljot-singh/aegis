// Trends and two-date comparison (U2 /trends, handoff T2 and T3). Charts are F1's hand-written SVG with a table alternative.
import { useState } from "react";
import { createRoute, Link } from "@tanstack/react-router";
import { useInfiniteQuery, useQuery } from "@tanstack/react-query";
import type { RouteFactory } from "@/lib/routes";
import { api, type Schemas } from "@/lib/api/client";
import { formatDate, humanise } from "@/lib/format";
import { EmptyState, Loading, PageHeader, ProblemMessage, Section } from "@/components/common";
import { Pill, RatingBadge } from "@/components/badges";
import { LineChart } from "@/components/charts/charts";
import { Button } from "@/components/ui/button";
import { Field, SelectInput, TextField } from "@/components/ui/form";
import { isoDay } from "../controls/shared";

type Point = Schemas["TrendPoint"];
type AssetChange = Schemas["Page_AssetChange"]["items"][number];

const text = (v: unknown) => (v === null || v === undefined ? "none" : typeof v === "string" ? v : JSON.stringify(v));

export function TrendsScreen() {
  return (
    <div>
      <PageHeader title="Trends" description="How the score, the blockers and control coverage moved over time, and what changed between two dates." />
      <TrendCharts />
      <CompareSection />
    </div>
  );
}

function TrendCharts() {
  const [bucket, setBucket] = useState("week");
  const [from, setFrom] = useState(isoDay(-90));
  const [to, setTo] = useState(isoDay(0));
  const q = useQuery({ queryKey: ["trends", bucket, from, to], queryFn: () => api.get("/api/v1/trends", { query: { bucket, from, to } }) });
  return (
    <Section title="Over time">
      <form className="mb-3 flex flex-wrap items-end gap-3" onSubmit={(e) => e.preventDefault()} aria-label="Trend range">
        <TextField label="From" type="date" value={from} max={to} onChange={(e) => setFrom(e.target.value)} className="w-44" />
        <TextField label="To" type="date" value={to} min={from} onChange={(e) => setTo(e.target.value)} className="w-44" />
        <Field label="Group by" htmlFor="tr-bucket">
          <SelectInput id="tr-bucket" value={bucket} onChange={(e) => setBucket(e.target.value)}>
            <option value="day">Day</option>
            <option value="week">Week</option>
            <option value="month">Month</option>
          </SelectInput>
        </Field>
      </form>
      {q.isLoading ? <Loading /> : q.error ? <ProblemMessage error={q.error} /> : <Charts items={q.data?.items ?? []} />}
    </Section>
  );
}

const pct = (p: Point): number | null => (p.controls_relevant === null || p.controls_relevant === undefined || p.controls_relevant === 0 ? null : Math.round((((p.controls_implemented ?? 0) + (p.controls_verified ?? 0)) / p.controls_relevant) * 100));

function Charts({ items }: { items: Point[] }) {
  if (items.length === 0) return <EmptyState title="No snapshots in this range">A snapshot is taken after each assessment. Assess an asset, or widen the dates.</EmptyState>;
  const x = items.map((p) => formatDate(p.bucket_start));
  const breaks = items.flatMap((p, i) => (i > 0 && p.scoring_changed ? [i] : []));
  const ruleChanges = items.filter((p, i) => i > 0 && p.rules_changed).map((p) => formatDate(p.bucket_start));
  const scoreChanges = breaks.map((i) => formatDate(items[i]!.bucket_start));
  return (
    <div className="space-y-6">
      {scoreChanges.length > 0 ? (
        <p role="note" className="rounded-md border border-amber-700/40 bg-amber-100 px-3 py-2 text-sm text-amber-950 dark:bg-amber-950 dark:text-amber-100">
          The scoring method changed at {scoreChanges.join(", ")} (dashed vertical lines). Scores before and after are not directly comparable.
        </p>
      ) : null}
      {ruleChanges.length > 0 ? <p className="text-sm text-muted-foreground">The rule set changed at {ruleChanges.join(", ")}.</p> : null}
      <div>
        <h3 className="mb-1 font-medium">Total score</h3>
        <LineChart
          title="Total score and potential score over time"
          x={x}
          breaks={breaks}
          series={[
            { name: "Score", values: items.map((p) => p.score_total) },
            { name: "Potential (open questions)", values: items.map((p) => p.potential_score_total), dashed: true },
          ]}
        />
      </div>
      <div>
        <h3 className="mb-1 font-medium">Blockers</h3>
        <LineChart title="Blockers over time" x={x} breaks={breaks} series={[{ name: "Blockers", values: items.map((p) => p.blockers ?? null) }]} />
        <p className="text-xs text-muted-foreground">Gaps in the line are snapshots taken before blockers were recorded.</p>
      </div>
      <div>
        <h3 className="mb-1 font-medium">Control coverage</h3>
        <LineChart title="Control coverage in percent over time" x={x} breaks={breaks} yMax={100} series={[{ name: "Coverage % (implemented or verified of relevant)", values: items.map(pct) }]} />
      </div>
    </div>
  );
}

function CompareSection() {
  const [from, setFrom] = useState(isoDay(-30));
  const [to, setTo] = useState(isoDay(0));
  const [changedOnly, setChangedOnly] = useState(true);
  const valid = from < to;
  const q = useInfiniteQuery({
    queryKey: ["compare", from, to, changedOnly],
    enabled: valid,
    initialPageParam: undefined as string | undefined,
    queryFn: ({ pageParam }) => api.get("/api/v1/compare", { query: { from, to, changed_only: changedOnly, cursor: pageParam, limit: 20 } }),
    getNextPageParam: (l) => l.assets.next_cursor ?? undefined,
  });
  const first = q.data?.pages[0];
  const assets = q.data?.pages.flatMap((p) => p.assets.items) ?? [];
  return (
    <Section title="Compare two dates" className="mt-8">
      <form className="mb-3 flex flex-wrap items-end gap-3" onSubmit={(e) => e.preventDefault()} aria-label="Comparison dates">
        <TextField label="Earlier date" type="date" value={from} max={isoDay(0)} onChange={(e) => setFrom(e.target.value)} className="w-44" />
        <TextField label="Later date" type="date" value={to} max={isoDay(0)} onChange={(e) => setTo(e.target.value)} className="w-44" />
        <label className="flex items-center gap-2 pb-2 text-sm">
          <input type="checkbox" checked={changedOnly} onChange={(e) => setChangedOnly(e.target.checked)} /> Only assets that changed
        </label>
      </form>
      {!valid ? <p role="alert" className="text-sm">The earlier date must be before the later date.</p> : null}
      {q.isLoading && valid ? <Loading /> : q.error ? <ProblemMessage error={q.error} /> : first ? (
        <>
          {first.scoring_changed ? <p role="note" className="mb-2 text-sm">The scoring method differs between these dates, so scores are not directly comparable.</p> : null}
          {first.rules_changed ? <p className="mb-2 text-sm text-muted-foreground">The rule set differs between these dates.</p> : null}
          <dl className="mb-3 grid max-w-xl grid-cols-[auto_1fr_1fr] gap-x-4 gap-y-1 text-sm">
            <dt />
            <dd className="font-medium">{formatDate(first.from.date)}</dd>
            <dd className="font-medium">{formatDate(first.to.date)}</dd>
            <dt className="text-muted-foreground">Total score</dt>
            <dd>{first.from.snapshot?.score_total ?? "no snapshot"}</dd>
            <dd>{first.to.snapshot?.score_total ?? "no snapshot"}</dd>
            <dt className="text-muted-foreground">Assets assessed</dt>
            <dd>{first.from.snapshot ? `${first.from.snapshot.assets_assessed} of ${first.from.snapshot.assets_total}` : "-"}</dd>
            <dd>{first.to.snapshot ? `${first.to.snapshot.assets_assessed} of ${first.to.snapshot.assets_total}` : "-"}</dd>
          </dl>
          {assets.length === 0 ? (
            <EmptyState title="Nothing changed between these dates" />
          ) : (
            <ul className="space-y-3">
              {assets.map((a) => (
                <li key={a.asset.id}>
                  <Change a={a} />
                </li>
              ))}
            </ul>
          )}
          {q.hasNextPage ? (
            <Button variant="outline" className="mt-3" onClick={() => void q.fetchNextPage()} disabled={q.isFetchingNextPage}>
              Load more
            </Button>
          ) : null}
        </>
      ) : null}
    </Section>
  );
}

function Change({ a }: { a: AssetChange }) {
  return (
    <article className="rounded-md border border-border p-3 text-sm">
      <h3 className="flex flex-wrap items-center gap-2 font-medium">
        <Link to="/profile/$assetId" params={{ assetId: a.asset.id }} className="underline">
          {a.asset.name}
        </Link>
        {a.deleted ? <Pill tone="warn">Deleted</Pill> : null}
        {a.from ? <RatingBadge rating={a.from.rating} score={a.from.score} /> : <Pill>Not assessed</Pill>}
        <span aria-label="became">→</span>
        {a.to ? <RatingBadge rating={a.to.rating} score={a.to.score} /> : <Pill>Not assessed</Pill>}
      </h3>
      {a.techniques.length > 0 ? (
        <>
          <h4 className="mt-2 font-medium">Techniques</h4>
          <ul className="list-disc pl-5">
            {a.techniques.map((t) => (
              <li key={t.technique_id}>
                {humanise(t.change)}: {t.technique_id} {t.name}
                {t.from ? `, before ${humanise(t.from.status)} residual ${t.from.residual}` : ""}
                {t.to ? `, after ${humanise(t.to.status)} residual ${t.to.residual}` : ""}
              </li>
            ))}
          </ul>
        </>
      ) : null}
      {a.facts.length > 0 ? (
        <>
          <h4 className="mt-2 font-medium">Answers that changed</h4>
          <ul className="list-disc pl-5">
            {a.facts.map((f, i) => (
              <li key={`${f.asset_id}-${f.attribute}-${i}`}>
                {f.attribute}: {text(f.from)} → {text(f.to)}
              </li>
            ))}
          </ul>
        </>
      ) : null}
      {a.links.length > 0 ? (
        <>
          <h4 className="mt-2 font-medium">Links</h4>
          <ul className="list-disc pl-5">
            {a.links.map((l) => (
              <li key={`${l.from_asset_id}-${l.rel}-${l.to_asset_id}`}>
                {humanise(l.change)}: {humanise(l.rel)} ({l.from_asset_id.slice(0, 8)} to {l.to_asset_id.slice(0, 8)})
              </li>
            ))}
          </ul>
        </>
      ) : null}
      {a.controls.length > 0 ? (
        <>
          <h4 className="mt-2 font-medium">Controls</h4>
          <ul className="list-disc pl-5">
            {a.controls.map((c) => (
              <li key={c.mitigation_id}>
                {c.mitigation_id}: {humanise(c.from ?? "none")} → {humanise(c.to ?? "none")}
              </li>
            ))}
          </ul>
        </>
      ) : null}
    </article>
  );
}

export const routes: RouteFactory = (root) => [createRoute({ getParentRoute: () => root, path: "/trends", component: TrendsScreen })];
