// Controls checklist (U2 /controls). Server order: with an asset, that asset's fix-first order; otherwise by due date.
import { useState } from "react";
import { Link } from "@tanstack/react-router";
import { useQuery } from "@tanstack/react-query";
import { api } from "@/lib/api/client";
import { useSession } from "@/lib/session";
import { usePaged } from "@/lib/usePaged";
import { formatDate } from "@/lib/format";
import { DataTable, type Column } from "@/components/DataTable";
import { EmptyState, Loading, PageHeader, ProblemMessage } from "@/components/common";
import { Pill } from "@/components/badges";
import { Button } from "@/components/ui/button";
import { Field, SelectInput } from "@/components/ui/form";
import { StatusPill, who, type Control } from "./shared";

const STATUSES = ["open", "in_progress", "implemented", "verified", "not_applicable"];

export function ControlsList() {
  const session = useSession();
  const [assetId, setAssetId] = useState("");
  const [status, setStatus] = useState("");
  const [relevant, setRelevant] = useState("true");
  const [overdue, setOverdue] = useState(false);
  const [mine, setMine] = useState(false);
  const assets = useQuery({ queryKey: ["assets", "picker"], queryFn: () => api.get("/api/v1/assets", { query: { limit: 200 } }), retry: false });
  const owner = mine ? session.data?.user?.id : undefined;
  const filters = { asset_id: assetId || undefined, status: status || undefined, relevant: relevant === "true", overdue: overdue || undefined, owner_user_id: owner };
  const list = usePaged<Control>(["controls", filters], (cursor) => api.get("/api/v1/controls", { query: { ...filters, cursor, limit: 50 } }));

  const cols: Column<Control>[] = [
    {
      key: "m",
      header: "Control",
      cell: (c) => (
        <Link to="/controls/$controlId" params={{ controlId: c.id }} className="font-medium underline">
          {c.mitigation.name}
        </Link>
      ),
    },
    { key: "a", header: "Asset", cell: (c) => c.asset.name },
    { key: "s", header: "Status", cell: (c) => <StatusPill status={c.status} reverifyDue={c.reverify_due} /> },
    { key: "o", header: "Owner", cell: (c) => who(c.owner) },
    {
      key: "d",
      header: "Due",
      cell: (c) => (
        <span className="flex items-center gap-2">
          {formatDate(c.due_on)}
          {c.overdue ? <Pill tone="bad">Overdue</Pill> : null}
        </span>
      ),
    },
    { key: "e", header: "Evidence", numeric: true, cell: (c) => c.evidence_count },
  ];

  return (
    <div>
      <PageHeader title="Controls" description="Defences to put in place, in the order that helps most. Open one to add evidence and mark it done." />
      <form className="mb-4 flex flex-wrap items-end gap-3" onSubmit={(e) => e.preventDefault()} aria-label="Filter controls">
        <Field label="Asset" htmlFor="f-asset">
          <SelectInput id="f-asset" value={assetId} onChange={(e) => setAssetId(e.target.value)}>
            <option value="">All assets</option>
            {(assets.data?.items ?? []).map((a) => (
              <option key={a.id} value={a.id}>
                {a.name}
              </option>
            ))}
          </SelectInput>
        </Field>
        <Field label="Status" htmlFor="f-status">
          <SelectInput id="f-status" value={status} onChange={(e) => setStatus(e.target.value)}>
            <option value="">Any status</option>
            {STATUSES.map((s) => (
              <option key={s} value={s}>
                {s.replace("_", " ")}
              </option>
            ))}
          </SelectInput>
        </Field>
        <Field label="Relevance" htmlFor="f-rel">
          <SelectInput id="f-rel" value={relevant} onChange={(e) => setRelevant(e.target.value)}>
            <option value="true">Needed now</option>
            <option value="false">No longer needed</option>
          </SelectInput>
        </Field>
        <label className="flex items-center gap-2 pb-2 text-sm">
          <input type="checkbox" checked={overdue} onChange={(e) => setOverdue(e.target.checked)} /> Overdue only
        </label>
        <label className="flex items-center gap-2 pb-2 text-sm">
          <input type="checkbox" checked={mine} onChange={(e) => setMine(e.target.checked)} /> Assigned to me
        </label>
      </form>
      {list.isLoading ? (
        <Loading />
      ) : list.error ? (
        <ProblemMessage error={list.error} />
      ) : list.items.length === 0 ? (
        <EmptyState title="No controls here">Controls appear when an asset has been assessed. Assess an asset from the inventory.</EmptyState>
      ) : (
        <DataTable
          caption="Controls"
          columns={cols}
          rows={list.items}
          rowKey={(c) => c.id}
          footer={
            list.hasMore ? (
              <Button variant="outline" onClick={list.loadMore} disabled={list.isFetchingMore}>
                Load more
              </Button>
            ) : null
          }
        />
      )}
    </div>
  );
}
