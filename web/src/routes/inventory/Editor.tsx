import { useEffect, useState } from "react";
import { Link, useNavigate } from "@tanstack/react-router";
import { useMutation, useQuery, useQueryClient } from "@tanstack/react-query";
import { api } from "@/lib/api/client";
import { assetTypeLabel, useVocabulary } from "@/lib/vocabulary";
import { fieldErrors } from "@/lib/problem";
import { Loading, PageHeader, ProblemMessage, Section, IfPermitted, EmptyState } from "@/components/common";
import { Field, SelectInput, TextArea, TextField } from "@/components/ui/form";
import { Button } from "@/components/ui/button";
import { usePermitted } from "@/lib/session";
import { FactForm, type StoredAttribute } from "./FactForm";
import { parseTags } from "./NewAsset";
import type { Schemas } from "@/lib/api/client";
import { ImportButton } from "@/routes/imports";
import { ProvenanceBadge } from "@/components/badges";

function Details({ asset }: { asset: Schemas["Asset"] }) {
  const qc = useQueryClient();
  const canWrite = usePermitted("assets:write");
  const [name, setName] = useState(asset.name);
  const [description, setDescription] = useState(asset.description);
  const [tags, setTags] = useState(asset.tags.join(", "));
  const save = useMutation({
    mutationFn: () => api.patch("/api/v1/assets/{id}", { params: { id: asset.id }, body: { name, description, tags: parseTags(tags) } }),
    onSuccess: () => qc.invalidateQueries({ queryKey: ["asset", asset.id] }),
  });
  const errs = fieldErrors(save.error);
  return (
    <form
      className="grid max-w-3xl gap-3 sm:grid-cols-2"
      onSubmit={(e) => {
        e.preventDefault();
        save.mutate();
      }}
    >
      <TextField label="Name" value={name} maxLength={200} disabled={!canWrite} onChange={(e) => setName(e.target.value)} error={errs["name"]} />
      <TextField label="Tags" hint="Separate with commas." value={tags} disabled={!canWrite} onChange={(e) => setTags(e.target.value)} />
      <Field label="Description" htmlFor="ed-desc" className="sm:col-span-2">
        <TextArea id="ed-desc" value={description} disabled={!canWrite} onChange={(e) => setDescription(e.target.value)} />
      </Field>
      {save.error && Object.keys(errs).length === 0 ? <div className="sm:col-span-2"><ProblemMessage error={save.error} /></div> : null}
      <IfPermitted perm="assets:write">
        <div>
          <Button type="submit" disabled={save.isPending}>
            Save details
          </Button>
          {save.isSuccess ? <span role="status" className="ml-3 text-sm">Saved.</span> : null}
        </div>
      </IfPermitted>
    </form>
  );
}

function Links({ asset }: { asset: Schemas["Asset"] }) {
  const qc = useQueryClient();
  const vocab = useVocabulary();
  const canWrite = usePermitted("assets:write");
  const out = useQuery({ queryKey: ["links", asset.id, "outgoing"], queryFn: () => api.get("/api/v1/assets/{id}/links", { params: { id: asset.id }, query: { direction: "outgoing", limit: 200 } }) });
  const inc = useQuery({ queryKey: ["links", asset.id, "incoming"], queryFn: () => api.get("/api/v1/assets/{id}/links", { params: { id: asset.id }, query: { direction: "incoming", limit: 200 } }) });
  const options = (vocab.data?.links ?? []).filter((l) => l.from === asset.type).map((l) => ({ rel: l.rel, to: l.to }));
  const [choice, setChoice] = useState("");
  const [target, setTarget] = useState("");
  const [rel, toType] = (choice || options[0] ? (choice || `${options[0]?.rel}|${options[0]?.to}`) : "|").split("|");
  const candidates = useQuery({
    queryKey: ["assets", "type", toType],
    queryFn: () => api.get("/api/v1/assets", { query: { type: toType, limit: 200 } }),
    enabled: !!toType && canWrite,
  });
  const refresh = () => qc.invalidateQueries({ queryKey: ["links"] });
  const add = useMutation({
    mutationFn: () => api.post("/api/v1/asset-links", { body: { from_asset_id: asset.id, rel: rel ?? "", to_asset_id: target } }),
    onSuccess: () => {
      setTarget("");
      return refresh();
    },
  });
  const remove = useMutation({ mutationFn: (id: string) => api.del("/api/v1/asset-links/{id}", { params: { id } }), onSuccess: refresh });
  const err = add.error ?? remove.error;

  return (
    <div className="space-y-4">
      <div className="grid gap-4 md:grid-cols-2">
        <div>
          <h3 className="mb-1 font-medium">This asset points to</h3>
          {out.error ? <ProblemMessage error={out.error} /> : null}
          {out.data?.items.length === 0 ? <p className="text-sm text-muted-foreground">No outgoing links.</p> : null}
          <ul className="space-y-1 text-sm">
            {out.data?.items.map((l) => (
              <li key={l.id} className="flex items-center gap-2">
                <span className="text-muted-foreground">{l.rel.replace(/_/g, " ")}</span>
                <Link to="/inventory/$assetId" params={{ assetId: l.to.id }} className="underline">
                  {l.to.name}
                </Link>
                <span className="text-xs text-muted-foreground">({assetTypeLabel(vocab.data, l.to.type)})</span>
                {canWrite ? (
                  <Button variant="outline" className="ml-auto h-7 px-2 text-xs" onClick={() => remove.mutate(l.id)} aria-label={`Remove link to ${l.to.name}`}>
                    Remove
                  </Button>
                ) : null}
              </li>
            ))}
          </ul>
        </div>
        <div>
          <h3 className="mb-1 font-medium">Pointed to by</h3>
          {inc.data?.items.length === 0 ? <p className="text-sm text-muted-foreground">No incoming links.</p> : null}
          <ul className="space-y-1 text-sm">
            {inc.data?.items.map((l) => (
              <li key={l.id}>
                <Link to="/inventory/$assetId" params={{ assetId: l.from.id }} className="underline">
                  {l.from.name}
                </Link>{" "}
                <span className="text-muted-foreground">{l.rel.replace(/_/g, " ")} this</span>
              </li>
            ))}
          </ul>
        </div>
      </div>
      {err ? <ProblemMessage error={err} /> : null}
      <IfPermitted perm="assets:write">
        {options.length === 0 ? (
          <p className="text-sm text-muted-foreground">This type of asset does not point to other assets.</p>
        ) : (
          <form
            className="grid items-end gap-3 sm:grid-cols-[1fr_1fr_auto]"
            onSubmit={(e) => {
              e.preventDefault();
              add.mutate();
            }}
          >
            <Field label="Add a link" htmlFor="link-kind">
              <SelectInput
                id="link-kind"
                value={`${rel}|${toType}`}
                onChange={(e) => {
                  setChoice(e.target.value);
                  setTarget("");
                }}
              >
                {options.map((o) => (
                  <option key={`${o.rel}|${o.to}`} value={`${o.rel}|${o.to}`}>
                    {o.rel.replace(/_/g, " ")} {vocab.data?.asset_types[o.to]?.label ?? o.to}
                  </option>
                ))}
              </SelectInput>
            </Field>
            <Field label="Asset" htmlFor="link-target">
              <SelectInput id="link-target" value={target} onChange={(e) => setTarget(e.target.value)} required>
                <option value="">Choose...</option>
                {candidates.data?.items
                  .filter((c) => c.id !== asset.id)
                  .map((c) => (
                    <option key={c.id} value={c.id}>
                      {c.name}
                    </option>
                  ))}
              </SelectInput>
            </Field>
            <Button type="submit" disabled={!target || add.isPending}>
              Add link
            </Button>
          </form>
        )}
      </IfPermitted>
    </div>
  );
}

export function AssetEditor({ assetId }: { assetId: string }) {
  const qc = useQueryClient();
  const nav = useNavigate();
  const vocab = useVocabulary();
  const canWrite = usePermitted("assets:write");
  const canAssess = usePermitted("assessments:run");
  const asset = useQuery({ queryKey: ["asset", assetId], queryFn: () => api.get("/api/v1/assets/{id}", { params: { id: assetId } }) });
  const review = useQuery({ queryKey: ["review", assetId], queryFn: () => api.get("/api/v1/assets/{id}/review", { params: { id: assetId } }), retry: false });
  const ages: Record<string, Schemas["FactAge"]> = {};
  for (const f of review.data?.facts ?? []) if (f.asset_id === assetId) ages[f.attribute] = f;

  const refresh = () => Promise.all([qc.invalidateQueries({ queryKey: ["asset", assetId] }), qc.invalidateQueries({ queryKey: ["review"] })]);
  const save = useMutation({
    mutationFn: (attributes: Record<string, unknown>) => api.patch("/api/v1/assets/{id}/attributes", { params: { id: assetId }, body: { attributes } as never }),
    onSuccess: refresh,
  });
  const confirm = useMutation({
    mutationFn: (b: { names?: string[]; all?: boolean }) => api.post("/api/v1/assets/{id}/attributes/confirm", { params: { id: assetId }, body: b }),
    onSuccess: refresh,
  });
  const assess = useMutation({
    mutationFn: () => api.post("/api/v1/assets/{id}/assessments", { params: { id: assetId } }),
    onSuccess: async () => {
      await qc.invalidateQueries();
      void nav({ to: "/profile/$assetId", params: { assetId } });
    },
  });

  // Questions link here with #fact-<name>; scroll once the form exists.
  useEffect(() => {
    if (asset.data && vocab.data && window.location.hash) document.getElementById(window.location.hash.slice(1))?.scrollIntoView();
  }, [asset.data, vocab.data]);

  if (asset.isLoading || vocab.isLoading) return <Loading />;
  if (asset.error) return <ProblemMessage error={asset.error} />;
  if (!asset.data || !vocab.data) return null;
  const a = asset.data;
  const initial = Object.fromEntries(a.attributes.map((x) => [x.name, x as StoredAttribute]));
  const errs = fieldErrors(save.error);
  const staleCount = Object.values(ages).filter((f) => f.stale).length;

  return (
    <div>
      <PageHeader
        title={a.name}
        description={`${assetTypeLabel(vocab.data, a.type)} | origin: ${a.origin}`}
        actions={
          <>
            <Button asChild variant="outline">
              <Link to="/inventory/$assetId/graph" params={{ assetId }}>
                Relationship graph
              </Link>
            </Button>
            <Button asChild variant="outline">
              <Link to="/profile/$assetId" params={{ assetId }}>
                Threat profile
              </Link>
            </Button>
            {canAssess ? (
              <Button onClick={() => assess.mutate()} disabled={assess.isPending}>
                {assess.isPending ? "Assessing..." : "Assess now"}
              </Button>
            ) : null}
            <ImportButton targetAssetId={assetId} />
          </>
        }
      />
      {assess.error ? <ProblemMessage error={assess.error} /> : null}
      <Section title="Details">
        <Details key={a.updated_at} asset={a} />
      </Section>
      <Section
        title="Facts"
        id="facts"
        actions={
          canWrite && a.attributes.length > 0 ? (
            <Button variant="outline" onClick={() => confirm.mutate({ all: true })} disabled={confirm.isPending}>
              Confirm all still true
            </Button>
          ) : undefined
        }
      >
        {staleCount > 0 ? (
          <p className="mb-2 text-sm">{staleCount} of these facts have not been re-checked in time. Confirm them or change them.</p>
        ) : null}
        {confirm.error ? <ProblemMessage error={confirm.error} /> : null}
        {save.error && Object.keys(errs).length === 0 ? <ProblemMessage error={save.error} /> : null}
        {save.isSuccess ? <p role="status" className="mb-2 text-sm">Facts saved. Assess again to update the profile.</p> : null}
        {canWrite ? (
          <div className="max-w-3xl">
            <FactForm
              key={a.updated_at + a.attributes.length + a.attributes.map((x) => x.set_at).join()}
              type={a.type}
              vocab={vocab.data}
              initial={initial}
              ages={ages}
              errors={errs}
              pending={save.isPending}
              submitLabel="Save facts"
              onSubmit={(c) => (Object.keys(c).length ? save.mutate(c) : undefined)}
              onConfirm={(name) => confirm.mutate({ names: [name] })}
            />
          </div>
        ) : a.attributes.length === 0 ? (
          <EmptyState title="No facts recorded" />
        ) : (
          <ul className="space-y-1 text-sm">
            {a.attributes.map((x) => (
              <li key={x.name}>
                {vocab.data.attributes[x.name]?.label ?? x.name}: {JSON.stringify(x.value)} <ProvenanceBadge source={x.source} sourceRef={x.source_ref} at={x.set_at} />
              </li>
            ))}
          </ul>
        )}
      </Section>
      <Section title="Links" id="links">
        <Links asset={a} />
      </Section>
    </div>
  );
}
