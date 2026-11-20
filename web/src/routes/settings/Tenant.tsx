import { useState } from "react";
import { useMutation, useQuery, useQueryClient } from "@tanstack/react-query";
import { api } from "@/lib/api/client";
import { fieldErrors } from "@/lib/problem";
import { Loading, ProblemMessage } from "@/components/common";
import { TextField } from "@/components/ui/form";
import { Button } from "@/components/ui/button";

// The phase 2 stub contract does not list these two fields yet (handoff A3 does); read and send them anyway.
interface TenantX {
  id: string;
  name: string;
  fact_review_days?: number;
  verification_valid_days?: number;
}

function Form({ t }: { t: TenantX }) {
  const qc = useQueryClient();
  const [name, setName] = useState(t.name);
  const [fact, setFact] = useState(String(t.fact_review_days ?? 180));
  const [ver, setVer] = useState(String(t.verification_valid_days ?? 365));
  const save = useMutation({
    mutationFn: () =>
      api.patch("/api/v1/tenant", { body: { name, fact_review_days: Number(fact), verification_valid_days: Number(ver) } as never }),
    onSuccess: () => qc.invalidateQueries({ queryKey: ["tenant"] }).then(() => qc.invalidateQueries({ queryKey: ["session"] })),
  });
  const errs = fieldErrors(save.error);
  return (
    <form
      className="max-w-md space-y-3"
      onSubmit={(e) => {
        e.preventDefault();
        save.mutate();
      }}
    >
      <TextField label="Organisation name" value={name} maxLength={200} required onChange={(e) => setName(e.target.value)} error={errs["name"]} />
      <TextField
        label="Fact review days"
        hint="Facts not confirmed or changed for longer than this are marked stale. 30 to 730."
        type="number"
        min={30}
        max={730}
        value={fact}
        onChange={(e) => setFact(e.target.value)}
        error={errs["fact_review_days"]}
      />
      <TextField
        label="Verification valid days"
        hint="A verified control needs re-verifying after this many days. 30 to 730."
        type="number"
        min={30}
        max={730}
        value={ver}
        onChange={(e) => setVer(e.target.value)}
        error={errs["verification_valid_days"]}
      />
      {save.error && Object.keys(errs).length === 0 ? <ProblemMessage error={save.error} /> : null}
      <Button type="submit" disabled={save.isPending}>
        Save settings
      </Button>
      {save.isSuccess ? <span role="status" className="ml-3 text-sm">Saved.</span> : null}
    </form>
  );
}

export function TenantSettings() {
  const q = useQuery({ queryKey: ["tenant"], queryFn: () => api.get("/api/v1/tenant") });
  if (q.isLoading) return <Loading />;
  if (q.error) return <ProblemMessage error={q.error} />;
  return <Form key={JSON.stringify(q.data)} t={q.data as TenantX} />;
}
