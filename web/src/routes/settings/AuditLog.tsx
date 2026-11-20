import { useState } from "react";
import { api, downloadUrl } from "@/lib/api/client";
import type { Schemas } from "@/lib/api/client";
import { usePaged } from "@/lib/usePaged";
import { formatDateTime } from "@/lib/format";
import { DataTable, type Column } from "@/components/DataTable";
import { EmptyState, Loading, ProblemMessage } from "@/components/common";
import { Field, SelectInput, TextField } from "@/components/ui/form";
import { Button } from "@/components/ui/button";
import { Pill } from "@/components/badges";

export function AuditLog() {
  const [action, setAction] = useState("");
  const [outcome, setOutcome] = useState("");
  const [from, setFrom] = useState("");
  const [to, setTo] = useState("");
  const filters = {
    action: action || undefined,
    outcome: outcome || undefined,
    from: from ? `${from}T00:00:00Z` : undefined,
    to: to ? `${to}T00:00:00Z` : undefined,
  };
  const list = usePaged<Schemas["AuditEntry"]>(["audit", filters], (cursor) => api.get("/api/v1/audit-log", { query: { ...filters, cursor, limit: 100 } }));
  const cols: Column<Schemas["AuditEntry"]>[] = [
    { key: "t", header: "When", cell: (e) => formatDateTime(e.occurred_at) },
    { key: "a", header: "Action", cell: (e) => e.action },
    { key: "o", header: "Outcome", cell: (e) => <Pill tone={e.outcome === "success" ? "good" : "bad"}>{e.outcome}</Pill> },
    { key: "w", header: "By", cell: (e) => `${e.actor_type}${e.actor_id ? ` ${e.actor_id.slice(0, 8)}` : ""}` },
    { key: "g", header: "Target", cell: (e) => (e.target_type ? `${e.target_type} ${e.target_id ?? ""}` : "-") },
    { key: "d", header: "Details", cell: (e) => <code className="break-all text-xs">{JSON.stringify(e.details)}</code> },
  ];
  return (
    <div>
      <form className="mb-4 grid gap-3 sm:grid-cols-2 lg:grid-cols-4" onSubmit={(e) => e.preventDefault()}>
        <TextField label="Action" placeholder="asset.create" value={action} onChange={(e) => setAction(e.target.value)} />
        <Field label="Outcome" htmlFor="au-outcome">
          <SelectInput id="au-outcome" value={outcome} onChange={(e) => setOutcome(e.target.value)}>
            <option value="">Any</option>
            <option value="success">Success</option>
            <option value="denied">Denied</option>
            <option value="failed">Failed</option>
          </SelectInput>
        </Field>
        <TextField label="From" type="date" value={from} onChange={(e) => setFrom(e.target.value)} />
        <TextField label="To (exclusive)" type="date" value={to} onChange={(e) => setTo(e.target.value)} />
      </form>
      <p className="mb-3">
        <Button asChild variant="outline">
          {/* a download: the server builds the file */}
          <a href={downloadUrl("/api/v1/audit-log/export.csv", filters)} download>
            Export CSV
          </a>
        </Button>
      </p>
      {list.isLoading ? <Loading /> : null}
      {list.error ? <ProblemMessage error={list.error} /> : null}
      {!list.isLoading && !list.error && list.items.length === 0 ? <EmptyState title="No entries match" /> : null}
      {list.items.length > 0 ? (
        <DataTable caption="Audit log, newest first" columns={cols} rows={list.items} rowKey={(e) => e.id} footer={list.hasMore ? <Button variant="outline" onClick={list.loadMore} disabled={list.isFetchingMore}>Show more</Button> : null} />
      ) : null}
    </div>
  );
}
