// Phase 2b Part W: upload, imports list, review queue. Every file-derived string is untrusted: text nodes only.
import { useState } from "react";
import { createRoute, Link, useNavigate, useParams } from "@tanstack/react-router";
import { useMutation, useQuery, useQueryClient } from "@tanstack/react-query";
import { api, type Schemas } from "@/lib/api/client";
import type { RouteFactory } from "@/lib/routes";
import { usePaged } from "@/lib/usePaged";
import { fieldErrors } from "@/lib/problem";
import { formatDateTime, humanise, plural } from "@/lib/format";
import { usePermitted } from "@/lib/session";
import { DataTable, type Column } from "@/components/DataTable";
import { EmptyState, IfPermitted, Loading, PageHeader, PlainText, ProblemMessage, Section } from "@/components/common";
import { Field, SelectInput } from "@/components/ui/form";
import { Button } from "@/components/ui/button";
import { Pill } from "@/components/badges";

type Run = Schemas["ImportRun"];
type Proposal = Schemas["ImportProposal"];
type Note = { code?: string; key?: string; item?: string; values?: unknown };
type Ref = "target" | { seq: number };

const MAX_BYTES = 1024 * 1024;
// ponytail: catalogue providers hard-coded; serve them from the API if the catalogue grows past these five.
const PROVIDERS = ["google", "microsoft", "github", "slack", "atlassian"];
const KINDS: Record<string, string> = { mcp_config: "MCP configuration", tools_list: "MCP tools list", oauth_scopes: "OAuth scope list" };

const show = (v: unknown) => (v === undefined || v === null ? "Not set" : typeof v === "string" ? v : JSON.stringify(v));

export function noteText(n: Note): string {
  switch (n.code) {
    case "not_mapped":
      return n.item ? `Not mapped: ${n.item}` : "Not mapped to a capability; answer it yourself";
    case "secret_found":
      return `Secret value found in ${n.key ?? "the file"}, not stored`;
    case "user_values_kept":
      return `Your values kept: ${show(n.values)}`;
    case "several_matches":
      return "Several existing assets match; none was picked";
    case "catalogue_unsigned":
      return "Capability catalogue not signed: no capabilities proposed";
    default:
      return humanise(n.code ?? "note");
  }
}

function Notes({ notes }: { notes: unknown[] }) {
  if (!notes.length) return null;
  return (
    <ul className="mt-1 space-y-0.5 text-xs text-muted-foreground">
      {(notes as Note[]).map((n, i) => (
        <li key={i}>{noteText(n)}</li>
      ))}
    </ul>
  );
}

/** Upload panel. With `targetAssetId` the import attaches to that asset. */
export function ImportForm({ targetAssetId }: { targetAssetId?: string }) {
  const nav = useNavigate();
  const [file, setFile] = useState<File | null>(null);
  const [kind, setKind] = useState("auto");
  const [provider, setProvider] = useState(PROVIDERS[0]!);
  const m = useMutation({
    mutationFn: () => {
      const form = new FormData();
      form.append("file", file as File, (file as File).name);
      form.append("kind", kind);
      if (kind === "oauth_scopes") form.append("provider", provider);
      if (targetAssetId) form.append("target_asset_id", targetAssetId);
      return api.upload("/api/v1/imports", { form }) as unknown as Promise<Run>;
    },
    onSuccess: (r) => nav({ to: "/imports/$importId", params: { importId: r.id } }),
  });
  const local = file && file.size > MAX_BYTES ? "That file is over 1 MiB." : file && file.size === 0 ? "That file is empty." : null;
  const fe = fieldErrors(m.error);
  return (
    <form
      className="mb-4 max-w-xl space-y-3 rounded-md border border-border p-3"
      onSubmit={(e) => {
        e.preventDefault();
        m.mutate();
      }}
    >
      <p className="text-sm text-muted-foreground">
        A JSON file: an MCP configuration (<code>.mcp.json</code>), a <code>tools/list</code> reply, or an OAuth scope list. Nothing is changed until you confirm it. Secret values are never stored.
      </p>
      <Field label="File to import" htmlFor="imp-file" error={local ?? fe.file}>
        <input id="imp-file" type="file" accept=".json,application/json" onChange={(e) => setFile(e.target.files?.[0] ?? null)} className="block text-sm" />
      </Field>
      <Field label="Kind" htmlFor="imp-kind">
        <SelectInput id="imp-kind" value={kind} onChange={(e) => setKind(e.target.value)}>
          <option value="auto">Detect from the file</option>
          {Object.entries(KINDS).map(([k, v]) => (
            <option key={k} value={k}>
              {v}
            </option>
          ))}
        </SelectInput>
      </Field>
      {kind === "oauth_scopes" ? (
        <Field label="Provider" htmlFor="imp-provider" error={fe.provider}>
          <SelectInput id="imp-provider" value={provider} onChange={(e) => setProvider(e.target.value)}>
            {PROVIDERS.map((p) => (
              <option key={p} value={p}>
                {humanise(p)}
              </option>
            ))}
          </SelectInput>
        </Field>
      ) : null}
      {m.isPending ? <p role="status" className="text-sm text-muted-foreground">Uploading...</p> : null}
      {m.error && Object.keys(fe).length === 0 ? <ProblemMessage error={m.error} /> : null}
      <Button type="submit" disabled={m.isPending || !file || !!local}>
        Upload for review
      </Button>
    </form>
  );
}

/** "Import file" button that opens the upload panel in place. */
export function ImportButton({ targetAssetId }: { targetAssetId?: string }) {
  const [open, setOpen] = useState(false);
  return (
    <IfPermitted perm="assets:write">
      <Button variant="outline" aria-expanded={open} aria-controls="import-panel" onClick={() => setOpen(!open)}>
        Import file
      </Button>
      {open ? (
        <div id="import-panel" className="basis-full">
          <ImportForm targetAssetId={targetAssetId} />
        </div>
      ) : null}
    </IfPermitted>
  );
}

function ImportList() {
  const runs = usePaged<Run>(["imports"], (cursor) => api.get("/api/v1/imports", { query: { cursor, limit: 50 } }));
  const cols: Column<Run>[] = [
    {
      key: "file",
      header: "File",
      cell: (r) => (
        <Link to="/imports/$importId" params={{ importId: r.id }} className="font-medium underline">
          {r.file_name}
        </Link>
      ),
    },
    { key: "kind", header: "Kind", cell: (r) => KINDS[r.kind] ?? r.kind },
    { key: "open", header: "To review", cell: (r) => (r.open_count > 0 ? <Pill tone="warn">{plural(Number(r.open_count), "open proposal")}</Pill> : <Pill tone="good">Done</Pill>) },
    { key: "count", header: "Proposals", cell: (r) => r.proposal_count },
    { key: "when", header: "Uploaded", cell: (r) => formatDateTime(r.created_at) },
  ];
  return (
    <div>
      <PageHeader title="Imports" description="Configuration files uploaded for review. The file itself is never stored." actions={<ImportButton />} />
      {runs.isLoading ? <Loading /> : null}
      {runs.error ? <ProblemMessage error={runs.error} /> : null}
      {!runs.isLoading && !runs.error && runs.items.length === 0 ? <EmptyState title="No imports yet" /> : null}
      {runs.items.length > 0 ? (
        <DataTable
          caption="Imports"
          columns={cols}
          rows={runs.items}
          rowKey={(r) => r.id}
          footer={
            runs.hasMore ? (
              <Button variant="outline" onClick={runs.loadMore} disabled={runs.isFetchingMore}>
                Show more
              </Button>
            ) : null
          }
        />
      ) : null}
    </div>
  );
}

const refKey = (r: Ref | undefined) => (r && r !== "target" ? `seq:${r.seq}` : "target");

/** Which asset a proposal belongs to, for grouping. */
function groupOf(p: Proposal): string {
  const pl = (p.payload ?? {}) as { asset?: Ref; from?: Ref };
  if (p.op === "create_asset") return `seq:${p.seq}`;
  return refKey(p.op === "add_link" ? pl.from : pl.asset);
}

function What({ p, names }: { p: Proposal; names: Map<string, string> }) {
  const pl = (p.payload ?? {}) as Record<string, unknown>;
  if (p.op === "create_asset") {
    return (
      <div>
        <span className="font-medium">
          {p.matched_asset_id ? "Matches existing" : "New"} {humanise(String(pl.type ?? "asset"))}: {String(pl.name ?? "")}
        </span>
        {pl.description ? <PlainText className="text-xs text-muted-foreground">{String(pl.description)}</PlainText> : null}
        {pl.annotations ? <PlainText className="text-xs text-muted-foreground">{`Annotations: ${JSON.stringify(pl.annotations)}`}</PlainText> : null}
      </div>
    );
  }
  if (p.op === "set_attribute") {
    return (
      <div className="grid gap-1 sm:grid-cols-3">
        <span className="font-medium">{humanise(String(pl.name ?? ""))}</span>
        <span>
          <span className="text-xs text-muted-foreground">Current: </span>
          {show(p.current_value)}
        </span>
        <span>
          <span className="text-xs text-muted-foreground">Imported: </span>
          {show(pl.value)}
        </span>
      </div>
    );
  }
  return (
    <span>
      Link: {names.get(refKey(pl.from as Ref)) ?? "?"} {String(pl.rel ?? "")} {names.get(refKey(pl.to as Ref)) ?? "?"}
    </span>
  );
}

function ReviewQueue() {
  const { importId } = useParams({ strict: false }) as { importId: string };
  const qc = useQueryClient();
  const canWrite = usePermitted("assets:write");
  const [picked, setPicked] = useState<Set<string>>(new Set());
  const run = useQuery({ queryKey: ["import", importId], queryFn: () => api.get("/api/v1/imports/{id}", { params: { id: importId } }) });
  const decide = useMutation({
    mutationFn: (body: { confirm?: string[]; ignore?: string[]; all?: "confirm" | "ignore" }) =>
      api.post("/api/v1/imports/{id}/decide", { params: { id: importId }, body: body as Schemas["DecideReq"] }),
    onSuccess: () => {
      setPicked(new Set());
      return Promise.all([qc.invalidateQueries({ queryKey: ["import", importId] }), qc.invalidateQueries({ queryKey: ["imports"] })]);
    },
  });
  if (run.isLoading) return <Loading />;
  if (run.error) return <ProblemMessage error={run.error} />;
  if (!run.data) return null;
  const r = run.data;
  const names = new Map<string, string>([["target", "Target asset"]]);
  for (const p of r.proposals) if (p.op === "create_asset") names.set(`seq:${p.seq}`, String((p.payload as { name?: string })?.name ?? `#${p.seq}`));
  const groups = new Map<string, Proposal[]>();
  for (const p of r.proposals) groups.set(groupOf(p), [...(groups.get(groupOf(p)) ?? []), p]);
  const toggle = (id: string) => setPicked((s) => (s.has(id) ? (s.delete(id), new Set(s)) : new Set(s.add(id))));
  const ids = [...picked];

  return (
    <div>
      <PageHeader
        title={`Review: ${r.file_name}`}
        description={`${KINDS[r.kind] ?? r.kind} | sha256 ${r.file_sha256.slice(0, 12)} | ${plural(r.file_size, "byte")} | ${formatDateTime(r.created_at)}`}
        actions={
          <Button asChild variant="outline">
            <Link to="/imports">All imports</Link>
          </Button>
        }
      />
      <Notes notes={r.notes} />
      {decide.error ? <ProblemMessage error={decide.error} /> : null}
      {decide.isSuccess ? <p role="status" className="my-2 text-sm">Saved. {plural(decide.data.reassessed.length, "asset")} re-assessed.</p> : null}
      {canWrite && r.open_count > 0 ? (
        <div className="my-3 flex flex-wrap gap-2">
          <Button onClick={() => decide.mutate({ confirm: ids })} disabled={!ids.length || decide.isPending}>
            Confirm selected
          </Button>
          <Button variant="outline" onClick={() => decide.mutate({ ignore: ids })} disabled={!ids.length || decide.isPending}>
            Ignore selected
          </Button>
          <Button variant="outline" onClick={() => decide.mutate({ all: "confirm" })} disabled={decide.isPending}>
            Confirm all
          </Button>
        </div>
      ) : null}
      {r.proposals.length === 0 ? <EmptyState title="Nothing to propose from this file" /> : null}
      {[...groups].map(([key, ps]) => (
        <Section key={key} title={names.get(key) ?? key}>
          <ul className="space-y-2">
            {ps.map((p) => (
              <li key={p.id} className="flex gap-3 rounded-md border border-border px-3 py-2 text-sm">
                {canWrite && p.status === "new" ? (
                  <input type="checkbox" className="mt-1" aria-label={`Select proposal ${p.seq}`} checked={picked.has(p.id)} onChange={() => toggle(p.id)} />
                ) : (
                  <Pill tone={p.status === "confirmed" ? "good" : "neutral"}>{humanise(p.status)}</Pill>
                )}
                <div className="min-w-0 flex-1">
                  <What p={p} names={names} />
                  <Notes notes={p.notes} />
                  {p.matched_asset_id && p.status === "confirmed" ? (
                    <Link to="/inventory/$assetId" params={{ assetId: p.matched_asset_id }} className="text-xs underline">
                      Open asset
                    </Link>
                  ) : null}
                </div>
              </li>
            ))}
          </ul>
        </Section>
      ))}
    </div>
  );
}

export const routes: RouteFactory = (root) => [
  createRoute({ getParentRoute: () => root, path: "/imports", component: ImportList }),
  createRoute({ getParentRoute: () => root, path: "/imports/$importId", component: ReviewQueue }),
];
