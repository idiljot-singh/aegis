import { useState } from "react";
import { Link } from "@tanstack/react-router";
import { useQuery } from "@tanstack/react-query";
import { api } from "@/lib/api/client";
import { assetTypeLabel, useVocabulary } from "@/lib/vocabulary";
import { usePaged } from "@/lib/usePaged";
import { formatDate } from "@/lib/format";
import { DataTable, type Column } from "@/components/DataTable";
import { EmptyState, IfPermitted, Loading, PageHeader, ProblemMessage } from "@/components/common";
import { SelectInput, TextField, Field } from "@/components/ui/form";
import { Button } from "@/components/ui/button";
import { Pill, VerdictBadge } from "@/components/badges";
import type { Schemas } from "@/lib/api/client";
import { ImportButton } from "@/routes/imports";

type Asset = Schemas["AssetSummary"];

export function InventoryList() {
  const vocab = useVocabulary();
  const [type, setType] = useState("");
  const [q, setQ] = useState("");
  const [tag, setTag] = useState("");
  const [verdict, setVerdict] = useState("");

  const assets = usePaged<Asset>(["assets", type, q, tag], (cursor) =>
    api.get("/api/v1/assets", { query: { type: type || undefined, q: q || undefined, tag: tag || undefined, cursor, limit: 100 } }),
  );
  const review = useQuery({ queryKey: ["review", "org", "all"], queryFn: () => api.get("/api/v1/review", { query: { limit: 200, fixes_limit: 1 } }) });
  const verdicts = new Map(review.data?.items.items.map((i) => [i.asset.id, i.verdict]));
  const rows = assets.items.filter((a) => !verdict || (verdicts.get(a.id) ?? "not_assessed") === verdict);

  const cols: Column<Asset>[] = [
    {
      key: "name",
      header: "Name",
      cell: (a) => (
        <Link to="/inventory/$assetId" params={{ assetId: a.id }} className="font-medium underline">
          {a.name}
        </Link>
      ),
    },
    { key: "type", header: "Type", cell: (a) => assetTypeLabel(vocab.data, a.type) },
    { key: "verdict", header: "Verdict", cell: (a) => <VerdictBadge verdict={verdicts.get(a.id) ?? "not_assessed"} /> },
    {
      key: "tags",
      header: "Tags",
      cell: (a) => (
        <span className="flex flex-wrap gap-1">
          {a.tags.map((t) => (
            <Pill key={t}>{t}</Pill>
          ))}
        </span>
      ),
    },
    { key: "updated", header: "Updated", cell: (a) => formatDate(a.updated_at) },
  ];

  return (
    <div>
      <PageHeader
        title="Inventory"
        description="The AI agents, models, tools and data sources you run, and how they connect."
        actions={
          <>
            <Button asChild variant="outline">
              <Link to="/imports">Imports</Link>
            </Button>
            <IfPermitted perm="assets:write">
              <Button asChild>
                <Link to="/inventory/new">Add asset</Link>
              </Button>
            </IfPermitted>
            <ImportButton />
          </>
        }
      />
      <form className="mb-4 grid gap-3 sm:grid-cols-2 lg:grid-cols-4" role="search" onSubmit={(e) => e.preventDefault()}>
        <TextField label="Search by name" value={q} maxLength={100} onChange={(e) => setQ(e.target.value)} />
        <Field label="Type" htmlFor="f-type">
          <SelectInput id="f-type" value={type} onChange={(e) => setType(e.target.value)}>
            <option value="">All types</option>
            {Object.entries(vocab.data?.asset_types ?? {}).map(([k, v]) => (
              <option key={k} value={k}>
                {v.label}
              </option>
            ))}
          </SelectInput>
        </Field>
        <TextField label="Tag" value={tag} onChange={(e) => setTag(e.target.value)} />
        <Field label="Verdict" htmlFor="f-verdict">
          <SelectInput id="f-verdict" value={verdict} onChange={(e) => setVerdict(e.target.value)}>
            <option value="">Any</option>
            <option value="no_go">No-go</option>
            <option value="conditional">Go with conditions</option>
            <option value="go">Go</option>
            <option value="not_assessed">Not assessed</option>
          </SelectInput>
        </Field>
      </form>
      {assets.isLoading ? <Loading /> : null}
      {assets.error ? <ProblemMessage error={assets.error} /> : null}
      {!assets.isLoading && !assets.error && rows.length === 0 ? (
        <EmptyState
          title={assets.items.length === 0 && !q && !type && !tag ? "No assets yet" : "No assets match"}
          action={
            <IfPermitted perm="assets:write">
              <Button asChild>
                <Link to="/inventory/new">Add your first agent</Link>
              </Button>
            </IfPermitted>
          }
        />
      ) : null}
      {rows.length > 0 ? (
        <DataTable
          caption="Assets"
          columns={cols}
          rows={rows}
          rowKey={(a) => a.id}
          footer={
            assets.hasMore ? (
              <Button variant="outline" onClick={assets.loadMore} disabled={assets.isFetchingMore}>
                Show more
              </Button>
            ) : null
          }
        />
      ) : null}
    </div>
  );
}
