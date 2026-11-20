import { createRoute, Link } from "@tanstack/react-router";
import { useQuery } from "@tanstack/react-query";
import type { RouteFactory } from "@/lib/routes";
import { api } from "@/lib/api/client";
import { useSession, usePermitted } from "@/lib/session";
import { formatDate, plural } from "@/lib/format";
import { EmptyState, Loading, PageHeader, ProblemMessage, Section, Stat } from "@/components/common";
import { RankedList } from "@/components/DataTable";
import { RatingBadge, VerdictBadge } from "@/components/badges";
import { StackedBar } from "@/components/charts/charts";
import { Button } from "@/components/ui/button";

export function Dashboard() {
  const session = useSession();
  const canAssets = usePermitted("assets:write");
  const review = useQuery({ queryKey: ["review", "org"], queryFn: () => api.get("/api/v1/review", { query: { limit: 200, fixes_limit: 5 } }) });
  const expiring = useQuery({
    queryKey: ["risk-acceptances", "expiring"],
    queryFn: () => api.get("/api/v1/risk-acceptances", { query: { expiring_within_days: 14, limit: 50 } }),
    retry: false,
  });
  const overdue = useQuery({
    queryKey: ["controls", "overdue"],
    queryFn: () => api.get("/api/v1/controls", { query: { overdue: true, limit: 200 } }),
    retry: false,
  });

  const unsigned = session.data && !session.data.rules.signed;
  const r = review.data;
  const items = r?.items.items ?? [];
  const total = r ? r.counts.go + r.counts.conditional + r.counts.no_go + r.counts.not_assessed : 0;
  const ratings: Record<string, number> = {};
  for (const i of items) if (i.rating) ratings[i.rating] = (ratings[i.rating] ?? 0) + 1;
  const scoreTotal = items.reduce((a, i) => a + (i.score ?? 0), 0);
  const blockers = items.reduce((a, i) => a + i.blockers, 0);
  const staleFacts = items.reduce((a, i) => a + i.stale_facts, 0);

  return (
    <div>
      <PageHeader title="Dashboard" description="What needs attention across your organisation." />
      {unsigned ? (
        <p role="alert" className="mb-4 rounded-md border border-amber-700/40 bg-amber-100 px-3 py-2 text-sm text-amber-950 dark:bg-amber-950 dark:text-amber-100">
          The rule set in use is not signed off. Results are for development only.
        </p>
      ) : null}
      {review.isLoading ? <Loading /> : null}
      {review.error ? <ProblemMessage error={review.error} /> : null}
      {r && total === 0 ? (
        <EmptyState
          title="No assets yet"
          action={
            canAssets ? (
              <Button asChild>
                <Link to="/inventory/new">Add your first agent</Link>
              </Button>
            ) : undefined
          }
        >
          Add an AI agent, model or tool to see its threat profile and what to fix first.
        </EmptyState>
      ) : null}
      {r && total > 0 ? (
        <>
          <Section title="Go or no-go">
            <StackedBar
              title="Assets by verdict"
              segments={[
                { label: "No-go", value: r.counts.no_go, className: "bg-red-600" },
                { label: "Go with conditions", value: r.counts.conditional, className: "bg-amber-500" },
                { label: "Go", value: r.counts.go, className: "bg-green-600" },
                { label: "Not assessed", value: r.counts.not_assessed, className: "bg-slate-400" },
              ]}
            />
          </Section>
          <div className="mb-6 grid grid-cols-2 gap-3 md:grid-cols-4">
            <Stat label="Total score" value={scoreTotal} hint={items.length < total ? "first 200 assets" : undefined} to="/trends" />
            <Stat label="Blockers" value={blockers} hint="techniques at 40 or more" to="/profile" />
            <Stat label="Stale facts" value={staleFacts} hint="not re-checked in time" />
            <Stat label="Overdue controls" value={overdue.data ? overdue.data.items.length : "-"} to="/controls" />
          </div>
          <Section title="Ratings">
            <ul className="flex flex-wrap gap-2">
              {["critical", "high", "medium", "low", "none"].map((k) => (
                <li key={k} className="flex items-center gap-1 text-sm">
                  <RatingBadge rating={k} /> <span className="tabular-nums">{ratings[k] ?? 0}</span>
                </li>
              ))}
            </ul>
          </Section>
          <Section title="Fix these first" actions={<Link className="text-sm underline" to="/controls">All controls</Link>}>
            {r.fixes.length === 0 ? (
              <p className="text-sm text-muted-foreground">No open controls would change a score right now.</p>
            ) : (
              <RankedList
                label="Organisation fix-first list"
                items={r.fixes.slice(0, 5)}
                itemKey={(f) => f.mitigation_id}
                render={(f) => (
                  <div>
                    <div className="font-medium">
                      {f.name} <span className="text-xs text-muted-foreground">{f.mitigation_id}</span>
                    </div>
                    <div className="text-xs text-muted-foreground">
                      Clears {plural(f.blockers_cleared, "blocker")}, lowers the score by {f.gain}, covers {plural(f.covers, "technique")} on{" "}
                      {plural(f.assets, "asset")}.
                    </div>
                  </div>
                )}
              />
            )}
          </Section>
          <Section title="Assets that need attention" actions={<Link className="text-sm underline" to="/profile">All profiles</Link>}>
            <RankedList
              label="Assets by verdict"
              items={items.filter((i) => i.verdict === "no_go" || i.verdict === "conditional").slice(0, 5)}
              itemKey={(i) => i.asset.id}
              render={(i) => (
                <div className="flex flex-wrap items-center gap-2">
                  <Link to="/profile/$assetId" params={{ assetId: i.asset.id }} className="font-medium underline">
                    {i.asset.name}
                  </Link>
                  <VerdictBadge verdict={i.verdict} />
                  <RatingBadge rating={i.rating} score={i.score} />
                </div>
              )}
            />
          </Section>
        </>
      ) : null}
      <Section title="Risk acceptances ending within 14 days">
        {expiring.error ? <ProblemMessage error={expiring.error} /> : null}
        {expiring.data && expiring.data.items.length === 0 ? <p className="text-sm text-muted-foreground">None.</p> : null}
        <ul className="space-y-1 text-sm">
          {expiring.data?.items.map((a) => (
            <li key={a.id}>
              <Link to="/profile/$assetId" params={{ assetId: a.asset.id }} className="underline">
                {a.asset.name}
              </Link>{" "}
              {a.technique_id}: ends {formatDate(a.expires_on)}
            </li>
          ))}
        </ul>
      </Section>
      <p className="text-sm">
        <Link to="/trends" className="underline">
          See trends over time
        </Link>
      </p>
    </div>
  );
}

export const routes: RouteFactory = (root) => [createRoute({ getParentRoute: () => root, path: "/", component: Dashboard })];
