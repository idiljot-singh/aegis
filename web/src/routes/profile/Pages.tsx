import { useState } from "react";
import { Link } from "@tanstack/react-router";
import { useQuery } from "@tanstack/react-query";
import { api } from "@/lib/api/client";
import type { Schemas } from "@/lib/api/client";
import { usePaged } from "@/lib/usePaged";
import { formatDateTime, humanise } from "@/lib/format";
import { DataTable, type Column } from "@/components/DataTable";
import { EmptyState, Loading, PageHeader, ProblemMessage, QueryState, Section } from "@/components/common";
import { RatingBadge, VerdictBadge } from "@/components/badges";
import { Button } from "@/components/ui/button";
import { TextField } from "@/components/ui/form";

type Item = Schemas["Page_ReviewItem"]["items"][number];

export function ProfilePicker() {
  const list = usePaged<Item>(["review", "picker"], (cursor) => api.get("/api/v1/review", { query: { cursor, limit: 100, fixes_limit: 1 } }).then((r) => r.items));
  const cols: Column<Item>[] = [
    { key: "n", header: "Asset", cell: (i) => <Link to="/profile/$assetId" params={{ assetId: i.asset.id }} className="font-medium underline">{i.asset.name}</Link> },
    { key: "t", header: "Type", cell: (i) => humanise(i.asset.type) },
    { key: "v", header: "Verdict", cell: (i) => <VerdictBadge verdict={i.verdict} /> },
    { key: "s", header: "Score", numeric: true, cell: (i) => (i.rating ? <RatingBadge rating={i.rating} score={i.score} /> : "-") },
    { key: "b", header: "Blockers", numeric: true, cell: (i) => i.blockers },
    { key: "a", header: "Assessed", cell: (i) => formatDateTime(i.assessed_at) },
  ];
  return (
    <div>
      <PageHeader title="Threat Profile" description="Pick an asset. No-go assets come first, then by score." />
      {list.isLoading ? <Loading /> : null}
      {list.error ? <ProblemMessage error={list.error} /> : null}
      {!list.isLoading && !list.error && list.items.length === 0 ? (
        <EmptyState title="No assets yet" action={<Button asChild><Link to="/inventory/new">Add your first agent</Link></Button>} />
      ) : null}
      {list.items.length > 0 ? (
        <DataTable
          caption="Assets by verdict"
          columns={cols}
          rows={list.items}
          rowKey={(i) => i.asset.id}
          footer={list.hasMore ? <Button variant="outline" onClick={list.loadMore} disabled={list.isFetchingMore}>Show more</Button> : null}
        />
      ) : null}
    </div>
  );
}

const iso = (d: Date) => d.toISOString().slice(0, 10);

export function ProfileHistory({ assetId }: { assetId: string }) {
  const today = new Date();
  const [from, setFrom] = useState(iso(new Date(today.getTime() - 30 * 86_400_000)));
  const [to, setTo] = useState(iso(today));
  const list = usePaged<Schemas["AssessmentSummary"]>(["assessments", assetId], (cursor) =>
    api.get("/api/v1/assets/{id}/assessments", { params: { id: assetId }, query: { cursor, limit: 50 } }),
  );
  const cmp = useQuery({
    queryKey: ["compare", assetId, from, to],
    queryFn: () => api.get("/api/v1/compare", { query: { from, to, asset_id: assetId, changed_only: true, limit: 10 } }),
    enabled: from < to,
    retry: false,
  });
  const cols: Column<Schemas["AssessmentSummary"]>[] = [
    { key: "d", header: "When", cell: (a) => formatDateTime(a.created_at) },
    { key: "t", header: "Trigger", cell: (a) => humanise(a.trigger) },
    { key: "s", header: "Score", cell: (a) => <RatingBadge rating={a.rating} score={a.score} /> },
    { key: "r", header: "Rule set", cell: (a) => `${a.rule_set.id} ${a.rule_set.version}` },
    { key: "u", header: "Undetermined", numeric: true, cell: (a) => a.undetermined_count },
  ];
  return (
    <div>
      <PageHeader title="Assessment history" actions={<Link to="/profile/$assetId" params={{ assetId }} className="text-sm underline">Back to profile</Link>} />
      <Section title="Assessments">
        {list.isLoading ? <Loading /> : null}
        {list.error ? <ProblemMessage error={list.error} /> : null}
        {list.items.length > 0 ? (
          <DataTable caption="Assessments, newest first" columns={cols} rows={list.items} rowKey={(a) => a.id} footer={list.hasMore ? <Button variant="outline" onClick={list.loadMore}>Show more</Button> : null} />
        ) : null}
      </Section>
      <Section title="Compare two dates">
        <div className="mb-3 flex flex-wrap gap-3">
          <TextField label="From" type="date" value={from} onChange={(e) => setFrom(e.target.value)} />
          <TextField label="To" type="date" value={to} onChange={(e) => setTo(e.target.value)} />
        </div>
        {from >= to ? <p className="text-sm">Choose a start date before the end date.</p> : null}
        {from < to ? (
          <QueryState q={cmp} isEmpty={(c) => c.assets.items.length === 0} emptyState={<p className="text-sm text-muted-foreground">Nothing changed between these dates.</p>}>
            {(c) => (
              <div className="space-y-3 text-sm">
                {c.rules_changed ? <p>The rule set changed between these dates, so some differences come from the rules.</p> : null}
                {c.scoring_changed ? <p>The scoring version changed between these dates.</p> : null}
                {c.assets.items.map((ch) => (
                  <div key={ch.asset.id} className="rounded-md border border-border p-3">
                    <div className="font-medium">{ch.asset.name}{ch.deleted ? " (deleted)" : ""}</div>
                    <ul className="mt-1 list-disc pl-5">
                      {ch.techniques.map((t) => (
                        <li key={t.technique_id}>
                          {t.technique_id} {t.name}: {t.change}
                          {t.from ? ` from ${t.from.status} ${t.from.residual}` : ""}
                          {t.to ? ` to ${t.to.status} ${t.to.residual}` : ""}
                        </li>
                      ))}
                      {ch.facts.map((f, i) => (
                        <li key={`f${i}`}>Fact {f.attribute}: {JSON.stringify(f.from)} to {JSON.stringify(f.to)}</li>
                      ))}
                      {ch.links.map((l, i) => (
                        <li key={`l${i}`}>Link {l.rel} {l.change}</li>
                      ))}
                      {ch.controls.map((k) => (
                        <li key={k.mitigation_id}>Control {k.mitigation_id}: {k.from ?? "none"} to {k.to ?? "none"}</li>
                      ))}
                    </ul>
                  </div>
                ))}
              </div>
            )}
          </QueryState>
        ) : null}
      </Section>
    </div>
  );
}
