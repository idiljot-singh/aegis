// Control detail (U2 /controls/$controlId): techniques covered, lifecycle actions (K2, ADR 0023), owner and due date,
// evidence (add link, upload, withdraw, download) and history.
import { useState, type FormEvent } from "react";
import { Link } from "@tanstack/react-router";
import { useMutation, useQuery, useQueryClient } from "@tanstack/react-query";
import { api, downloadUrl, type Schemas } from "@/lib/api/client";
import { useSession, usePermitted } from "@/lib/session";
import { usePaged } from "@/lib/usePaged";
import { fieldErrors } from "@/lib/problem";
import { formatDate, formatDateTime, humanise } from "@/lib/format";
import { DataTable, type Column } from "@/components/DataTable";
import { EmptyState, IfPermitted, Loading, PageHeader, PlainText, ProblemMessage, Section } from "@/components/common";
import { Pill } from "@/components/badges";
import { Button } from "@/components/ui/button";
import { Field, TextArea, TextField } from "@/components/ui/form";
import { StatusPill, who, type Control } from "./shared";

type Evidence = Schemas["Evidence"];
const MAX_BYTES = 10 * 1024 * 1024;
const EXTENSIONS = [".pdf", ".png", ".jpg", ".jpeg", ".txt", ".csv", ".json", ".md"];

export function ControlDetail({ controlId }: { controlId: string }) {
  const q = useQuery({ queryKey: ["control", controlId], queryFn: () => api.get("/api/v1/controls/{id}", { params: { id: controlId } }) });
  if (q.isLoading) return <Loading />;
  if (q.error) return <ProblemMessage error={q.error} />;
  if (!q.data) return null;
  return <Body c={q.data} />;
}

function Body({ c }: { c: Control }) {
  const qc = useQueryClient();
  const refresh = () => {
    void qc.invalidateQueries({ queryKey: ["control", c.id] });
    void qc.invalidateQueries({ queryKey: ["controls"] });
    void qc.invalidateQueries({ queryKey: ["evidence", c.id] });
    void qc.invalidateQueries({ queryKey: ["review"] });
  };
  return (
    <div>
      <PageHeader
        title={c.mitigation.name}
        description={
          <>
            <Link to="/profile/$assetId" params={{ assetId: c.asset.id }} className="underline">
              {c.asset.name}
            </Link>{" "}
            ({c.asset.type}) ·{" "}
            <Link to="/atlas/mitigations/$id" params={{ id: c.mitigation.id }} className="underline">
              {c.mitigation.id}, read the ATLAS text
            </Link>
          </>
        }
        actions={<StatusPill status={c.status} reverifyDue={c.reverify_due} />}
      />
      {!c.relevant ? <p className="mb-3 text-sm text-muted-foreground">No technique on the asset's current profile needs this control any more.</p> : null}
      <Actions c={c} onDone={refresh} />
      <Techniques c={c} />
      <Owner c={c} onDone={refresh} />
      <EvidenceSection c={c} onDone={refresh} />
      <History c={c} />
    </div>
  );
}

/** Lifecycle buttons per role. Which are shown follows the permissions in the session (ADR 0005); the API decides. */
function Actions({ c, onDone }: { c: Control; onDone: () => void }) {
  const canImplement = usePermitted("controls:implement");
  const canWrite = usePermitted("controls:write");
  const [note, setNote] = useState("");
  const [asking, setAsking] = useState<"not_applicable" | "open" | null>(null);
  const m = useMutation({
    mutationFn: async (a: { status: string; note?: string; viaProgress: boolean }) =>
      a.viaProgress
        ? api.post("/api/v1/controls/{id}/progress", { params: { id: c.id }, body: { status: a.status } })
        : api.patch("/api/v1/controls/{id}", { params: { id: c.id }, body: { status: a.status, note: a.note } }),
    onSuccess: () => {
      setAsking(null);
      setNote("");
      onDone();
    },
  });
  const go = (status: string, viaProgress = false) => m.mutate({ status, viaProgress: viaProgress && canImplement, note: note || undefined });
  const s = c.status;
  const doable = canImplement || canWrite;
  const noteOk = note.trim().length >= 20 && note.trim().length <= 2000;
  return (
    <Section title="Status">
      <div className="flex flex-wrap gap-2">
        {doable && s === "open" ? <Button variant="outline" onClick={() => go("in_progress", true)}>Start work</Button> : null}
        {doable && s === "in_progress" ? <Button variant="outline" onClick={() => go("open", true)}>Move back to open</Button> : null}
        {doable && (s === "open" || s === "in_progress") ? <Button onClick={() => go("implemented", true)}>Mark implemented</Button> : null}
        <IfPermitted perm="controls:write">
          {s === "implemented" ? <Button onClick={() => go("verified")}>Verify control</Button> : null}
          {s === "verified" ? <Button variant="outline" onClick={() => go("verified")}>Re-verify</Button> : null}
          {s !== "not_applicable" ? <Button variant="outline" onClick={() => setAsking("not_applicable")}>Mark not applicable</Button> : null}
          {s === "implemented" || s === "verified" || s === "not_applicable" ? <Button variant="outline" onClick={() => setAsking("open")}>Reopen control</Button> : null}
        </IfPermitted>
      </div>
      {!doable ? <p className="mt-2 text-sm text-muted-foreground">You can read this control. Changing it needs the developer, analyst or administrator role.</p> : null}
      {s === "implemented" && canWrite ? <p className="mt-2 text-sm text-muted-foreground">Verifying needs a different person than the one who marked it implemented, and at least one evidence item.</p> : null}
      {asking ? (
        <form
          className="mt-3 max-w-xl space-y-2"
          onSubmit={(e: FormEvent) => {
            e.preventDefault();
            go(asking);
          }}
        >
          <Field label={asking === "open" ? "Why reopen this control? (20 to 2,000 characters)" : "Why does this control not apply? (20 to 2,000 characters)"} htmlFor="ctl-note">
            <TextArea id="ctl-note" value={note} onChange={(e) => setNote(e.target.value)} maxLength={2000} />
          </Field>
          <div className="flex gap-2">
            <Button type="submit" disabled={!noteOk || m.isPending}>
              {asking === "open" ? "Confirm reopen" : "Confirm not applicable"}
            </Button>
            <Button type="button" variant="ghost" onClick={() => setAsking(null)}>
              Cancel
            </Button>
          </div>
        </form>
      ) : null}
      {m.error ? <div className="mt-2"><ProblemMessage error={m.error} /></div> : null}
      {c.note ? (
        <div className="mt-3 text-sm">
          <div className="font-medium">Note</div>
          <PlainText>{c.note}</PlainText>
        </div>
      ) : null}
      <dl className="mt-3 grid max-w-xl grid-cols-[auto_1fr] gap-x-4 gap-y-1 text-sm">
        <dt className="text-muted-foreground">Implemented</dt>
        <dd>{c.implemented_at ? formatDateTime(c.implemented_at) : "-"}</dd>
        <dt className="text-muted-foreground">Verified</dt>
        <dd>{c.verified_at ? formatDateTime(c.verified_at) : "-"}</dd>
      </dl>
    </Section>
  );
}

function Techniques({ c }: { c: Control }) {
  // R -> R' comes from the asset's fix-first effects (ADR 0026); only for readers who may see the review.
  const review = useQuery({ queryKey: ["review", "asset", c.asset.id], queryFn: () => api.get("/api/v1/assets/{id}/review", { params: { id: c.asset.id }, query: { fixes_limit: 50 } }), retry: false });
  const effects = new Map((review.data?.fixes.find((f) => f.mitigation_id === c.mitigation.id)?.effects ?? []).map((e) => [e.technique_id, e]));
  const rows = c.techniques ?? [];
  const cols: Column<NonNullable<Control["techniques"]>[number]>[] = [
    {
      key: "t",
      header: "Technique",
      cell: (t) => (
        <Link to="/atlas/techniques/$id" params={{ id: t.technique_id }} className="underline">
          {t.technique_id}
        </Link>
      ),
    },
    { key: "n", header: "Name", cell: (t) => t.name },
    { key: "s", header: "Status", cell: (t) => humanise(t.status) },
    { key: "r", header: "Residual now", numeric: true, cell: (t) => t.residual },
    {
      key: "p",
      header: "If this control is in place",
      cell: (t) => {
        const e = effects.get(t.technique_id);
        return e ? `${e.residual_before} → ${e.residual_after}` : "-";
      },
    },
  ];
  return (
    <Section title="Techniques this control covers on this asset">
      {rows.length === 0 ? <EmptyState title="No techniques listed" /> : <DataTable caption="Techniques covered" columns={cols} rows={rows} rowKey={(t) => t.technique_id} />}
    </Section>
  );
}

function Owner({ c, onDone }: { c: Control; onDone: () => void }) {
  const session = useSession();
  const [due, setDue] = useState(c.due_on ?? "");
  const m = useMutation({
    mutationFn: (body: { owner_user_id?: string | null; due_on?: string | null }) => api.patch("/api/v1/controls/{id}", { params: { id: c.id }, body }),
    onSuccess: onDone,
  });
  const me = session.data?.user?.id;
  return (
    <Section title="Owner and due date">
      <p className="text-sm">
        Owner: <strong>{who(c.owner)}</strong> · Due: <strong>{formatDate(c.due_on)}</strong>
        {c.overdue ? <Pill tone="bad" className="ml-2">Overdue</Pill> : null}
      </p>
      <IfPermitted perm="controls:write">
        <div className="mt-2 flex flex-wrap items-end gap-2">
          {me ? <Button variant="outline" onClick={() => m.mutate({ owner_user_id: me })}>Assign to me</Button> : null}
          {c.owner ? <Button variant="outline" onClick={() => m.mutate({ owner_user_id: null })}>Clear owner</Button> : null}
          <TextField label="Due date" type="date" value={due} onChange={(e) => setDue(e.target.value)} className="w-44" />
          <Button variant="outline" onClick={() => m.mutate({ due_on: due || null })}>Save due date</Button>
        </div>
        {m.error ? <div className="mt-2"><ProblemMessage error={m.error} /></div> : null}
      </IfPermitted>
    </Section>
  );
}

function EvidenceSection({ c, onDone }: { c: Control; onDone: () => void }) {
  const [withdrawn, setWithdrawn] = useState(false);
  const [form, setForm] = useState<"link" | "file" | null>(null);
  const list = usePaged<Evidence>(["evidence", c.id, withdrawn], (cursor) =>
    api.get("/api/v1/controls/{id}/evidence", { params: { id: c.id }, query: { include_withdrawn: withdrawn || undefined, cursor, limit: 50 } }),
  );
  const done = () => {
    setForm(null);
    void list.refetch();
    onDone();
  };
  return (
    <Section title="Evidence">
      <p className="mb-2 text-sm text-muted-foreground">Proof that the control is in place: a link to a ticket, document or pipeline run, or a small file (PDF, PNG, JPEG, text, CSV, JSON or Markdown, up to 10 MiB). Files are stored encrypted and can only be downloaded.</p>
      <IfPermitted perm="controls:implement">
        <div className="mb-3 flex flex-wrap gap-2">
          <Button variant="outline" onClick={() => setForm(form === "file" ? null : "file")} aria-expanded={form === "file"}>Upload file</Button>
          <Button variant="outline" onClick={() => setForm(form === "link" ? null : "link")} aria-expanded={form === "link"}>Add link</Button>
        </div>
        {form === "link" ? <LinkForm controlId={c.id} onDone={done} /> : null}
        {form === "file" ? <FileForm controlId={c.id} onDone={done} /> : null}
      </IfPermitted>
      <label className="mb-2 flex items-center gap-2 text-sm">
        <input type="checkbox" checked={withdrawn} onChange={(e) => setWithdrawn(e.target.checked)} /> Show withdrawn evidence
      </label>
      {list.isLoading ? (
        <Loading />
      ) : list.error ? (
        <ProblemMessage error={list.error} />
      ) : list.items.length === 0 ? (
        <EmptyState title="No evidence yet">Add a link or upload a file before marking this control implemented.</EmptyState>
      ) : (
        <ul className="divide-y divide-border rounded-md border border-border">
          {list.items.map((e) => (
            <EvidenceRow key={e.id} e={e} onDone={() => { void list.refetch(); onDone(); }} />
          ))}
        </ul>
      )}
      {list.hasMore ? <Button variant="outline" className="mt-2" onClick={list.loadMore}>Load more</Button> : null}
    </Section>
  );
}

function EvidenceRow({ e, onDone }: { e: Evidence; onDone: () => void }) {
  const [asking, setAsking] = useState(false);
  const [reason, setReason] = useState("");
  const m = useMutation({
    mutationFn: () => api.post("/api/v1/evidence/{id}/withdraw", { params: { id: e.id }, body: { reason } }),
    onSuccess: () => {
      setAsking(false);
      onDone();
    },
  });
  const isWithdrawn = !!e.withdrawn_at;
  return (
    <li className="px-3 py-2 text-sm">
      <div className="flex flex-wrap items-center gap-2">
        <span className="font-medium">{e.title}</span>
        <Pill>{e.kind === "link" ? "Link" : "File"}</Pill>
        {isWithdrawn ? <Pill tone="warn">Withdrawn</Pill> : null}
        <span className="text-muted-foreground">{formatDateTime(e.created_at)}</span>
      </div>
      {e.kind === "link" && e.url ? (
        <div className="break-all">
          {e.url.startsWith("https://") ? (
            <a href={e.url} target="_blank" rel="noopener noreferrer" className="underline">
              {e.url}
            </a>
          ) : (
            e.url
          )}
        </div>
      ) : null}
      {e.kind !== "link" ? (
        <div className="flex flex-wrap items-center gap-2">
          <span className="break-all">{e.file_name}</span>
          <span className="text-muted-foreground">{e.size_bytes !== null && e.size_bytes !== undefined ? `${(e.size_bytes / 1024).toFixed(1)} KiB` : ""}</span>
          {e.purged ? (
            <span className="text-muted-foreground">File purged</span>
          ) : (
            <a href={downloadUrl(`/api/v1/evidence/${encodeURIComponent(e.id)}/content`)} download className="underline">
              Download
            </a>
          )}
        </div>
      ) : null}
      {e.sha256 ? <div className="break-all text-xs text-muted-foreground">SHA-256 {e.sha256}</div> : null}
      {isWithdrawn ? <PlainText className="text-muted-foreground">{`Withdrawn: ${e.withdraw_reason ?? ""}`}</PlainText> : null}
      {!isWithdrawn ? (
        <IfPermitted perm="controls:write">
          {asking ? (
            <form
              className="mt-2 max-w-xl space-y-2"
              onSubmit={(ev) => {
                ev.preventDefault();
                m.mutate();
              }}
            >
              <Field label="Why withdraw this evidence? (10 to 500 characters)" htmlFor={`wd-${e.id}`}>
                <TextArea id={`wd-${e.id}`} value={reason} onChange={(ev) => setReason(ev.target.value)} maxLength={500} />
              </Field>
              <div className="flex gap-2">
                <Button type="submit" disabled={reason.trim().length < 10 || m.isPending}>Confirm withdraw</Button>
                <Button type="button" variant="ghost" onClick={() => setAsking(false)}>Cancel</Button>
              </div>
            </form>
          ) : (
            <Button variant="ghost" className="mt-1" onClick={() => setAsking(true)}>Withdraw</Button>
          )}
          {m.error ? <ProblemMessage error={m.error} /> : null}
        </IfPermitted>
      ) : null}
    </li>
  );
}

function LinkForm({ controlId, onDone }: { controlId: string; onDone: () => void }) {
  const [title, setTitle] = useState("");
  const [url, setUrl] = useState("");
  const m = useMutation({ mutationFn: () => api.post("/api/v1/controls/{id}/evidence/link", { params: { id: controlId }, body: { title, url } }), onSuccess: onDone });
  const fe = fieldErrors(m.error);
  return (
    <form
      className="mb-3 max-w-xl space-y-2 rounded-md border border-border p-3"
      onSubmit={(e) => {
        e.preventDefault();
        m.mutate();
      }}
    >
      <TextField label="Title" value={title} onChange={(e) => setTitle(e.target.value)} maxLength={200} required error={fe.title} />
      <TextField label="URL (https only)" type="url" value={url} onChange={(e) => setUrl(e.target.value)} maxLength={2048} required placeholder="https://" error={fe.url} />
      {m.error && Object.keys(fe).length === 0 ? <ProblemMessage error={m.error} /> : null}
      <Button type="submit" disabled={m.isPending || !title.trim() || !url.trim()}>Save link</Button>
    </form>
  );
}

function FileForm({ controlId, onDone }: { controlId: string; onDone: () => void }) {
  const [title, setTitle] = useState("");
  const [file, setFile] = useState<File | null>(null);
  const [local, setLocal] = useState<string | null>(null);
  const m = useMutation({
    mutationFn: () => {
      const form = new FormData();
      form.append("title", title);
      form.append("file", file as File, (file as File).name);
      return api.upload("/api/v1/controls/{id}/evidence/file", { params: { id: controlId }, form });
    },
    onSuccess: onDone,
  });
  const pick = (f: File | null) => {
    setFile(f);
    // Quick message only; the server decides (U5).
    if (f && f.size > MAX_BYTES) setLocal("That file is over 10 MiB.");
    else if (f && f.size === 0) setLocal("That file is empty.");
    else if (f && !EXTENSIONS.some((x) => f.name.toLowerCase().endsWith(x))) setLocal(`Accepted types: ${EXTENSIONS.join(", ")}.`);
    else setLocal(null);
  };
  const fe = fieldErrors(m.error);
  return (
    <form
      className="mb-3 max-w-xl space-y-2 rounded-md border border-border p-3"
      onSubmit={(e) => {
        e.preventDefault();
        m.mutate();
      }}
    >
      <TextField label="Title" value={title} onChange={(e) => setTitle(e.target.value)} maxLength={200} required error={fe.title} />
      <Field label="File" htmlFor="ev-file" error={local ?? fe.file}>
        <input id="ev-file" type="file" accept={EXTENSIONS.join(",")} onChange={(e) => pick(e.target.files?.[0] ?? null)} className="block text-sm" />
      </Field>
      {m.isPending ? <p role="status" className="text-sm text-muted-foreground">Uploading...</p> : null}
      {m.error && Object.keys(fe).length === 0 ? <ProblemMessage error={m.error} /> : null}
      <Button type="submit" disabled={m.isPending || !title.trim() || !file || !!local}>Save file</Button>
    </form>
  );
}

/** Audit entries for this control, for viewers with audit:read. The API has no target filter, so this reads the control.update entries and keeps this control's. */
function History({ c }: { c: Control }) {
  const allowed = usePermitted("audit:read");
  const q = useQuery({
    queryKey: ["audit", "control", c.id],
    enabled: allowed,
    retry: false,
    queryFn: () => api.get("/api/v1/audit-log", { query: { action: "control.update", limit: 100 } }),
  });
  if (!allowed) return null;
  const rows = (q.data?.items ?? []).filter((e) => e.target_id === c.id);
  return (
    <Section title="History">
      {q.isLoading ? (
        <Loading />
      ) : q.error ? (
        <ProblemMessage error={q.error} />
      ) : rows.length === 0 ? (
        <EmptyState title="No recorded changes in the latest entries" />
      ) : (
        <ul className="divide-y divide-border rounded-md border border-border text-sm">
          {rows.map((e) => {
            const d = (e.details ?? {}) as { from?: string; to?: string; note?: string };
            return (
              <li key={e.id} className="px-3 py-2">
                {formatDateTime(e.occurred_at)}: {d.from ? `${humanise(d.from)} to ${humanise(d.to ?? "")}` : "changed"}
                {d.note ? <PlainText className="text-muted-foreground">{d.note}</PlainText> : null}
              </li>
            );
          })}
        </ul>
      )}
    </Section>
  );
}
