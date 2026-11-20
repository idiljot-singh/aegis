// Exceptions register (U2 /risk) and request form (/risk/new). Rules R1 and R2, ADR 0025.
import { useState } from "react";
import { Link, useNavigate } from "@tanstack/react-router";
import { useMutation, useQuery, useQueryClient } from "@tanstack/react-query";
import { api, type Schemas } from "@/lib/api/client";
import { useSession, usePermitted } from "@/lib/session";
import { usePaged } from "@/lib/usePaged";
import { fieldErrors } from "@/lib/problem";
import { daysUntil, formatDate, plural } from "@/lib/format";
import { EmptyState, Loading, PageHeader, PlainText, ProblemMessage, Section } from "@/components/common";
import { Pill } from "@/components/badges";
import { Button } from "@/components/ui/button";
import { Field, SelectInput, TextArea, TextField } from "@/components/ui/form";
import { isoDay, who } from "../controls/shared";

type RA = Schemas["RiskAcceptance"];

const GROUPS: { status: string; title: string; hint: string }[] = [
  { status: "requested", title: "Requested", hint: "Waiting for a different person to decide." },
  { status: "active", title: "Active", hint: "Accepted until the end date; the blocker counts again after it." },
  { status: "expired", title: "Expired", hint: "The end date passed, so the exposure counts again." },
  { status: "rejected", title: "Rejected", hint: "" },
  { status: "revoked", title: "Revoked", hint: "" },
];

export function RiskRegister() {
  const [status, setStatus] = useState("");
  const list = usePaged<RA>(["risk-acceptances", status], (cursor) => api.get("/api/v1/risk-acceptances", { query: { status: status || undefined, cursor, limit: 100 } }));
  const canRequest = usePermitted("risk:request");
  return (
    <div>
      <PageHeader
        title="Risk exceptions"
        description="Exposures someone has asked to accept for a limited time, with the reason. A different person approves or rejects each request."
        actions={
          canRequest ? (
            <Button asChild variant="outline">
              <Link to="/risk/new">New request</Link>
            </Button>
          ) : null
        }
      />
      <div className="mb-4 max-w-xs">
        <Field label="Show" htmlFor="ra-status">
          <SelectInput id="ra-status" value={status} onChange={(e) => setStatus(e.target.value)}>
            <option value="">All</option>
            {GROUPS.map((g) => (
              <option key={g.status} value={g.status}>
                {g.title}
              </option>
            ))}
          </SelectInput>
        </Field>
      </div>
      {list.isLoading ? (
        <Loading />
      ) : list.error ? (
        <ProblemMessage error={list.error} />
      ) : list.items.length === 0 ? (
        <EmptyState title="No risk exceptions">Request one from a technique on a threat profile when an exposure cannot be fixed now.</EmptyState>
      ) : (
        <>
          {GROUPS.map((g) => {
            const rows = list.items.filter((r) => r.status === g.status);
            if (g.status === "active") rows.sort((a, b) => Number(b.expiring_soon) - Number(a.expiring_soon) || a.expires_on.localeCompare(b.expires_on));
            if (rows.length === 0) return null;
            return (
              <Section key={g.status} title={`${g.title} (${rows.length})`} id={`ra-${g.status}`}>
                {g.hint ? <p className="mb-2 text-sm text-muted-foreground">{g.hint}</p> : null}
                <ul className="divide-y divide-border rounded-md border border-border">
                  {rows.map((r) => (
                    <Row key={r.id} r={r} />
                  ))}
                </ul>
              </Section>
            );
          })}
          {list.hasMore ? (
            <Button variant="outline" onClick={list.loadMore} disabled={list.isFetchingMore}>
              Load more
            </Button>
          ) : null}
        </>
      )}
    </div>
  );
}

type Mode = "approve" | "reject" | "revoke";

function Row({ r }: { r: RA }) {
  const qc = useQueryClient();
  const session = useSession();
  const canApprove = usePermitted("risk:approve");
  const me = session.data?.user?.id;
  const [mode, setMode] = useState<Mode | null>(null);
  const [note, setNote] = useState("");
  const m = useMutation({
    mutationFn: (a: Mode) => {
      const body = { note };
      const params = { id: r.id };
      return a === "approve"
        ? api.post("/api/v1/risk-acceptances/{id}/approve", { params, body })
        : a === "reject"
          ? api.post("/api/v1/risk-acceptances/{id}/reject", { params, body })
          : api.post("/api/v1/risk-acceptances/{id}/revoke", { params, body });
    },
    onSuccess: () => {
      setMode(null);
      setNote("");
      void qc.invalidateQueries({ queryKey: ["risk-acceptances"] });
      void qc.invalidateQueries({ queryKey: ["review"] });
    },
  });
  const own = r.requested_by.id === me;
  const days = daysUntil(r.expires_on);
  const decisionNote = r.revoke_note ?? r.decision_note;
  const canRevoke = r.status === "active" ? canApprove : r.status === "requested" ? own || canApprove : false;
  const needNote = mode === "reject" || mode === "revoke";
  const noteOk = !needNote || (note.trim().length >= 10 && note.trim().length <= 2000);
  const label = { approve: "Confirm approval", reject: "Confirm rejection", revoke: "Confirm revoke" }[mode ?? "approve"];
  return (
    <li className="px-3 py-3 text-sm">
      <div className="flex flex-wrap items-center gap-2">
        <Link to="/profile/$assetId" params={{ assetId: r.asset.id }} hash={`tech-${r.technique_id}`} className="font-medium underline">
          {r.asset.name}: {r.technique_id}
        </Link>
        <span>{r.technique_name}</span>
        {r.expiring_soon ? <Pill tone="warn">Expires in {plural(Math.max(days, 0), "day")}</Pill> : null}
        {r.status === "expired" ? <Pill tone="bad">Expired {plural(Math.abs(days), "day")} ago</Pill> : null}
      </div>
      <PlainText className="mt-1">{r.reason}</PlainText>
      <div className="mt-1 text-muted-foreground">
        Ends {formatDate(r.expires_on)} · Requested by {who(r.requested_by)} on {formatDate(r.requested_at)}
        {r.decided_by ? <> · Decided by {who(r.decided_by)} on {formatDate(r.decided_at)}</> : null}
        {r.revoked_by ? <> · Revoked by {who(r.revoked_by)} on {formatDate(r.revoked_at)}</> : null}
      </div>
      {decisionNote ? <PlainText className="text-muted-foreground">{`Note: ${decisionNote}`}</PlainText> : null}
      <div className="mt-2 flex flex-wrap gap-2">
        {r.status === "requested" && canApprove && !own ? <Button onClick={() => setMode("approve")}>Approve</Button> : null}
        {r.status === "requested" && canApprove && !own ? <Button variant="outline" onClick={() => setMode("reject")}>Reject</Button> : null}
        {r.status === "requested" && canApprove && own ? <span className="text-muted-foreground">You requested this, so a different approver must decide.</span> : null}
        {canRevoke ? <Button variant="outline" onClick={() => setMode("revoke")}>Revoke</Button> : null}
      </div>
      {mode ? (
        <form
          className="mt-2 max-w-xl space-y-2"
          onSubmit={(e) => {
            e.preventDefault();
            m.mutate(mode);
          }}
        >
          <Field label={mode === "approve" ? "Note (optional)" : "Why? (10 to 2,000 characters)"} htmlFor={`note-${r.id}`}>
            <TextArea id={`note-${r.id}`} value={note} onChange={(e) => setNote(e.target.value)} maxLength={2000} />
          </Field>
          <div className="flex gap-2">
            <Button type="submit" disabled={!noteOk || m.isPending}>
              {label}
            </Button>
            <Button type="button" variant="ghost" onClick={() => setMode(null)}>
              Cancel
            </Button>
          </div>
        </form>
      ) : null}
      {m.error ? <div className="mt-2"><ProblemMessage error={m.error} /></div> : null}
    </li>
  );
}

export function RiskNew({ asset, technique }: { asset?: string; technique?: string }) {
  const nav = useNavigate();
  const qc = useQueryClient();
  const [assetId, setAssetId] = useState(asset ?? "");
  const [techniqueId, setTechniqueId] = useState(technique ?? "");
  const [reason, setReason] = useState("");
  const [expires, setExpires] = useState(isoDay(90));
  const assets = useQuery({ queryKey: ["assets", "picker"], queryFn: () => api.get("/api/v1/assets", { query: { limit: 200 } }), retry: false });
  const m = useMutation({
    mutationFn: () => api.post("/api/v1/risk-acceptances", { body: { asset_id: assetId, technique_id: techniqueId.trim(), reason: reason.trim(), expires_on: expires } }),
    onSuccess: () => {
      void qc.invalidateQueries({ queryKey: ["risk-acceptances"] });
      void nav({ to: "/risk" });
    },
  });
  const fe = fieldErrors(m.error);
  const ok = assetId && techniqueId.trim() && reason.trim().length >= 20 && expires >= isoDay(1) && expires <= isoDay(365);
  return (
    <div>
      <PageHeader title="Request a risk exception" description="Say why the exposure cannot be fixed now and when it ends. After the end date the exposure counts again automatically." />
      <form
        className="max-w-xl space-y-3"
        onSubmit={(e) => {
          e.preventDefault();
          m.mutate();
        }}
      >
        <Field label="Asset" htmlFor="rn-asset" error={fe.asset_id}>
          <SelectInput id="rn-asset" value={assetId} onChange={(e) => setAssetId(e.target.value)} required>
            <option value="">Choose an asset</option>
            {(assets.data?.items ?? []).map((a) => (
              <option key={a.id} value={a.id}>
                {a.name}
              </option>
            ))}
          </SelectInput>
        </Field>
        <TextField label="Technique ID" value={techniqueId} onChange={(e) => setTechniqueId(e.target.value)} placeholder="AML.T0051" required error={fe.technique_id} />
        <Field label="Reason (20 to 2,000 characters)" htmlFor="rn-reason" error={fe.reason}>
          <TextArea id="rn-reason" value={reason} onChange={(e) => setReason(e.target.value)} maxLength={2000} required />
        </Field>
        <TextField label="Accepted until" type="date" value={expires} min={isoDay(1)} max={isoDay(365)} onChange={(e) => setExpires(e.target.value)} required error={fe.expires_on} hint="From tomorrow to one year from today (UTC)." />
        {m.error && Object.keys(fe).length === 0 ? <ProblemMessage error={m.error} /> : null}
        <div className="flex gap-2">
          <Button type="submit" disabled={!ok || m.isPending}>
            Request acceptance
          </Button>
          <Button asChild variant="ghost">
            <Link to="/risk">Cancel</Link>
          </Button>
        </div>
      </form>
    </div>
  );
}
