import { useState } from "react";
import { useMutation, useQueryClient } from "@tanstack/react-query";
import { api } from "@/lib/api/client";
import type { Schemas } from "@/lib/api/client";
import { usePaged } from "@/lib/usePaged";
import { fieldErrors } from "@/lib/problem";
import { formatDate, formatDateTime, humanise } from "@/lib/format";
import { useSession } from "@/lib/session";
import { DataTable, type Column } from "@/components/DataTable";
import { Loading, ProblemMessage, Section } from "@/components/common";
import { Field, SelectInput, TextField } from "@/components/ui/form";
import { Button } from "@/components/ui/button";
import { Pill } from "@/components/badges";

export const ROLES = ["admin", "security_analyst", "developer", "auditor"];

export function Members() {
  const qc = useQueryClient();
  const me = useSession().data?.user.id;
  const members = usePaged<Schemas["Member"]>(["members"], (cursor) => api.get("/api/v1/members", { query: { cursor, limit: 100 } }));
  const invites = usePaged<Schemas["Invitation"]>(["invitations"], (cursor) => api.get("/api/v1/invitations", { query: { cursor, limit: 100 } }));
  const [email, setEmail] = useState("");
  const [role, setRole] = useState("developer");
  const refresh = () => Promise.all([qc.invalidateQueries({ queryKey: ["members"] }), qc.invalidateQueries({ queryKey: ["invitations"] })]);
  const change = useMutation({ mutationFn: (v: { id: string; role: string }) => api.patch("/api/v1/members/{user_id}", { params: { user_id: v.id }, body: { role: v.role } }), onSuccess: refresh });
  const remove = useMutation({ mutationFn: (id: string) => api.del("/api/v1/members/{user_id}", { params: { user_id: id } }), onSuccess: refresh });
  const invite = useMutation({
    mutationFn: () => api.post("/api/v1/invitations", { body: { email, role } }),
    onSuccess: () => {
      setEmail("");
      return refresh();
    },
  });
  const revoke = useMutation({ mutationFn: (id: string) => api.del("/api/v1/invitations/{id}", { params: { id } }), onSuccess: refresh });
  const errs = fieldErrors(invite.error);
  const err = change.error ?? remove.error ?? revoke.error;

  const cols: Column<Schemas["Member"]>[] = [
    { key: "n", header: "Name", cell: (m) => <>{m.display_name}{m.id === me ? " (you)" : ""}</> },
    { key: "e", header: "Email", cell: (m) => m.email },
    {
      key: "r",
      header: "Role",
      cell: (m) => (
        <SelectInput aria-label={`Role of ${m.display_name}`} value={m.role} disabled={change.isPending} onChange={(e) => change.mutate({ id: m.id, role: e.target.value })}>
          {ROLES.map((r) => (
            <option key={r} value={r}>{humanise(r)}</option>
          ))}
        </SelectInput>
      ),
    },
    { key: "l", header: "Last sign-in", cell: (m) => formatDateTime(m.last_login_at) },
    {
      key: "x",
      header: <span className="sr-only">Actions</span>,
      cell: (m) => (
        <Button
          variant="outline"
          className="h-8 px-2 text-xs"
          aria-label={`Remove ${m.display_name}`}
          onClick={() => window.confirm(`Remove ${m.display_name} from this organisation?`) && remove.mutate(m.id)}
        >
          Remove
        </Button>
      ),
    },
  ];
  const icols: Column<Schemas["Invitation"]>[] = [
    { key: "e", header: "Email", cell: (i) => i.email },
    { key: "r", header: "Role", cell: (i) => humanise(i.role) },
    { key: "s", header: "Status", cell: (i) => <Pill tone={i.status === "open" ? "info" : "neutral"}>{humanise(i.status)}</Pill> },
    { key: "x", header: "Expires", cell: (i) => formatDate(i.expires_at) },
    {
      key: "a",
      header: <span className="sr-only">Actions</span>,
      cell: (i) =>
        i.status === "open" ? (
          <Button variant="outline" className="h-8 px-2 text-xs" aria-label={`Revoke invitation for ${i.email}`} onClick={() => revoke.mutate(i.id)}>
            Revoke
          </Button>
        ) : null,
    },
  ];

  return (
    <div>
      {err ? <div className="mb-3"><ProblemMessage error={err} /></div> : null}
      <Section title="Members">
        {members.isLoading ? <Loading /> : null}
        {members.error ? <ProblemMessage error={members.error} /> : null}
        {members.items.length > 0 ? (
          <DataTable caption="Members" columns={cols} rows={members.items} rowKey={(m) => m.id} footer={members.hasMore ? <Button variant="outline" onClick={members.loadMore}>Show more</Button> : null} />
        ) : null}
      </Section>
      <Section title="Invitations">
        <form
          className="mb-4 grid max-w-2xl items-end gap-3 sm:grid-cols-[1fr_auto_auto]"
          onSubmit={(e) => {
            e.preventDefault();
            invite.mutate();
          }}
        >
          <TextField label="Email" type="email" required value={email} onChange={(e) => setEmail(e.target.value)} error={errs["email"]} />
          <Field label="Role" htmlFor="inv-role">
            <SelectInput id="inv-role" value={role} onChange={(e) => setRole(e.target.value)}>
              {ROLES.map((r) => (
                <option key={r} value={r}>{humanise(r)}</option>
              ))}
            </SelectInput>
          </Field>
          <Button type="submit" disabled={invite.isPending}>Invite</Button>
        </form>
        {invite.error && Object.keys(errs).length === 0 ? <ProblemMessage error={invite.error} /> : null}
        {invites.error ? <ProblemMessage error={invites.error} /> : null}
        {invites.items.length > 0 ? <DataTable caption="Invitations" columns={icols} rows={invites.items} rowKey={(i) => i.id} /> : <p className="text-sm text-muted-foreground">No invitations.</p>}
      </Section>
    </div>
  );
}
