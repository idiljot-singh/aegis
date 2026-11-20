import { useState } from "react";
import { useNavigate } from "@tanstack/react-router";
import { useMutation, useQueryClient } from "@tanstack/react-query";
import { api } from "@/lib/api/client";
import { useVocabulary } from "@/lib/vocabulary";
import { fieldErrors } from "@/lib/problem";
import { Loading, PageHeader, ProblemMessage } from "@/components/common";
import { Field, SelectInput, TextArea, TextField } from "@/components/ui/form";
import { FactForm } from "./FactForm";

export const parseTags = (s: string) =>
  [...new Set(s.split(",").map((t) => t.trim()).filter(Boolean))];

export function NewAsset() {
  const vocab = useVocabulary();
  const nav = useNavigate();
  const qc = useQueryClient();
  const [type, setType] = useState("agent");
  const [name, setName] = useState("");
  const [description, setDescription] = useState("");
  const [tags, setTags] = useState("");
  const create = useMutation({
    mutationFn: (attributes: Record<string, unknown>) =>
      api.post("/api/v1/assets", {
        body: {
          type,
          name,
          description,
          tags: parseTags(tags),
          // null means "not answered" and is not sent on create
          attributes: Object.fromEntries(Object.entries(attributes).filter(([, v]) => v !== null)),
        } as never,
      }),
    onSuccess: async (a) => {
      await qc.invalidateQueries({ queryKey: ["assets"] });
      void nav({ to: "/inventory/$assetId", params: { assetId: a.id } });
    },
  });
  const errs = fieldErrors(create.error);

  if (vocab.isLoading) return <Loading />;
  if (vocab.error || !vocab.data) return <ProblemMessage error={vocab.error} />;

  return (
    <div className="max-w-3xl">
      <PageHeader title="Add asset" description="Describe the asset, then answer the questions. You can add links and assess it afterwards." />
      <div className="mb-6 grid gap-3 sm:grid-cols-2">
        <Field label="Type" htmlFor="new-type">
          <SelectInput id="new-type" value={type} onChange={(e) => setType(e.target.value)}>
            {Object.entries(vocab.data.asset_types).map(([k, v]) => (
              <option key={k} value={k}>
                {v.label}
              </option>
            ))}
          </SelectInput>
        </Field>
        <TextField label="Name" value={name} maxLength={200} required onChange={(e) => setName(e.target.value)} error={errs["name"]} />
        <Field label="Description" htmlFor="new-desc" className="sm:col-span-2">
          <TextArea id="new-desc" value={description} onChange={(e) => setDescription(e.target.value)} />
        </Field>
        <TextField label="Tags" hint="Separate with commas." value={tags} onChange={(e) => setTags(e.target.value)} className="sm:col-span-2" />
      </div>
      <h2 className="mb-2 text-lg font-semibold">Questions</h2>
      {create.error && Object.keys(errs).length === 0 ? <ProblemMessage error={create.error} /> : null}
      <FactForm
        key={type}
        type={type}
        vocab={vocab.data}
        errors={errs}
        pending={create.isPending}
        submitLabel="Create asset"
        onSubmit={(c) => create.mutate(c)}
      />
    </div>
  );
}
