// Threat profile (handoff U3): decision, fix first, score, techniques, questions, answers that keep techniques off, facts to re-check.
import { useState } from "react";
import { Link } from "@tanstack/react-router";
import { useMutation, useQuery, useQueryClient } from "@tanstack/react-query";
import { api } from "@/lib/api/client";
import type { Schemas } from "@/lib/api/client";
import { usePermitted } from "@/lib/session";
import { usePaged } from "@/lib/usePaged";
import { formatDateTime, humanise, plural } from "@/lib/format";
import { techniqueOrder, type AssetScore, type EvidenceEntry, type Question, type RuleReference, type TechniqueResult } from "@/lib/profile";
import { EmptyState, IfPermitted, Loading, PageHeader, PlainText, ProblemMessage, Section } from "@/components/common";
import { RankedList } from "@/components/DataTable";
import { AgeBadge, Pill, ProvenanceBadge, RatingBadge, VerdictBadge } from "@/components/badges";
import { Button } from "@/components/ui/button";
import { SelectInput, Field } from "@/components/ui/form";

type Reason = Schemas["Reason"];

function ReasonLine({ r, assetId }: { r: Reason; assetId: string }) {
  const tech = r.technique_id ? (
    <a href={`#tech-${r.technique_id}`} className="underline">
      {r.technique_id}
    </a>
  ) : null;
  switch (r.code) {
    case "blocker":
      return <>{tech} scores {r.residual}, which is 40 or more and not accepted.</>;
    case "accepted_blocker":
      return <>{tech} scores {r.residual} but the risk is accepted until {r.expires_on}.</>;
    case "possible_blocker":
      return (
        <>
          {tech} could score {r.residual} or more; <a href="#questions" className="underline">answer the questions</a> to find out.
        </>
      );
    case "assumed_sensitivity":
      return (
        <>
          The score assumed how sensitive the data is.{" "}
          <Link to="/inventory/$assetId" params={{ assetId }} hash="fact-data_sensitivity" className="underline">
            Answer it
          </Link>
          .
        </>
      );
    case "stale_profile":
      return <>This profile is out of date ({(r.reasons ?? []).map(humanise).join(", ")}). Assess again.</>;
    case "rules_unsigned":
      return <>The rule set used is not signed off.</>;
    case "stale_facts":
      return (
        <>
          <a href="#recheck" className="underline">{plural(r.count ?? 0, "fact")}</a> not re-checked in time (oldest {r.oldest_days} days).
        </>
      );
    default:
      return <>{humanise(r.code)}</>;
  }
}

function Decision({ review, assetId, ruleSet }: { review: Schemas["AssetReview"]; assetId: string; ruleSet: string }) {
  const d = review.decision;
  return (
    <Section title="Decision" id="decision">
      <div className="rounded-md border border-border p-4">
        <div className="flex flex-wrap items-center gap-3">
          <span className="text-lg">
            <VerdictBadge verdict={d.verdict} />
          </span>
          <span className="text-sm text-muted-foreground">Based on {ruleSet}, not a guarantee of security.</span>
        </div>
        {d.reasons.length > 0 ? (
          <ul className="mt-3 list-disc space-y-1 pl-5 text-sm">
            {d.reasons.map((r, i) => (
              <li key={i}>
                <ReasonLine r={r} assetId={assetId} />
              </li>
            ))}
          </ul>
        ) : d.verdict === "go" ? (
          <p className="mt-3 text-sm">No open blockers, questions or out-of-date facts.</p>
        ) : null}
      </div>
    </Section>
  );
}

function FixFirst({ review, assetId }: { review: Schemas["AssetReview"]; assetId: string }) {
  const controls = useQuery({
    queryKey: ["controls", "asset", assetId],
    queryFn: () => api.get("/api/v1/controls", { query: { asset_id: assetId, limit: 200 } }),
    retry: false,
  });
  const byMitigation = new Map(controls.data?.items.map((c) => [c.mitigation.id, c.id]));
  const top = review.fixes.slice(0, 5);
  return (
    <Section title="Fix first" id="fix-first" actions={<Link to="/controls" search={{ asset: assetId } as never} className="text-sm underline">All controls</Link>}>
      {top.length === 0 ? (
        <p className="text-sm text-muted-foreground">No open control would lower this asset's score.</p>
      ) : (
        <RankedList
          label="Controls to fix first"
          items={top}
          itemKey={(f) => f.mitigation_id}
          render={(f) => {
            const id = byMitigation.get(f.mitigation_id);
            return (
              <div>
                <div className="font-medium">
                  {id ? (
                    <Link to="/controls/$controlId" params={{ controlId: id }} className="underline">
                      {f.name}
                    </Link>
                  ) : (
                    f.name
                  )}{" "}
                  <span className="text-xs text-muted-foreground">{f.mitigation_id}</span>
                </div>
                <div className="text-xs text-muted-foreground">
                  Clears {plural(f.blockers_cleared, "blocker")}, lowers the score by {f.gain}, covers {plural(f.covers, "technique")}:{" "}
                  {f.effects.map((e) => `${e.technique_id} ${e.residual_before} to ${e.residual_after}`).join(", ")}
                </div>
              </div>
            );
          }}
        />
      )}
      <p className="mt-2 text-xs text-muted-foreground">
        Each number is what one control would do on its own. They do not add up, and the list is recomputed after every change.
      </p>
    </Section>
  );
}

function ScoreBox({ score }: { score: AssetScore }) {
  return (
    <Section title="Score" id="score">
      <div className="flex flex-wrap items-center gap-4">
        <div>
          <div className="text-3xl font-semibold tabular-nums">{score.total}</div>
          <RatingBadge rating={score.rating} />
        </div>
        <div className="text-sm">
          Up to <span className="font-semibold tabular-nums">{score.potential}</span> more if open questions turn out badly{" "}
          <RatingBadge rating={score.potential_rating} />
        </div>
      </div>
      {score.assumptions.length > 0 ? (
        <ul className="mt-2 list-disc pl-5 text-sm">
          {score.assumptions.map((a) => (
            <li key={a.attribute}>
              Assumed {humanise(a.attribute)} = {a.assumed}: {a.reason}
            </li>
          ))}
        </ul>
      ) : null}
    </Section>
  );
}

function Trace({ e }: { e: EvidenceEntry }) {
  const prov = e.provenance && typeof e.provenance === "object" ? e.provenance : null;
  return (
    <tr className="border-t border-border align-top">
      <td className="px-2 py-1">{e.attribute ?? e.node}</td>
      <td className="px-2 py-1">{e.operator ?? ""} {e.expected === undefined ? "" : JSON.stringify(e.expected)}</td>
      <td className="px-2 py-1">{typeof e.actual === "string" ? e.actual : JSON.stringify(e.actual)}</td>
      <td className="px-2 py-1">{e.provenance === "derived" ? "derived" : prov ? prov.source : ""}</td>
      <td className="px-2 py-1">{e.result}</td>
    </tr>
  );
}

function TechniqueRow({ t, assetId, findings }: { t: TechniqueResult; assetId: string; findings: Schemas["Finding"][] }) {
  const [open, setOpen] = useState(false);
  const s = t.score;
  const mine = findings.filter((f) => f.technique_id === t.technique_id);
  return (
    <li id={`tech-${t.technique_id}`} className="scroll-mt-16 rounded-md border border-border">
      <div className="flex flex-wrap items-center gap-2 px-3 py-2">
        <button
          type="button"
          aria-expanded={open}
          aria-controls={`tech-${t.technique_id}-d`}
          onClick={() => setOpen(!open)}
          className="rounded px-1 text-left text-sm font-medium underline focus-visible:outline-2 focus-visible:outline-ring"
        >
          {t.technique_id} {t.name}
        </button>
        <Pill tone={t.status === "applies" ? "bad" : "warn"}>{t.status === "applies" ? "Applies" : "Undetermined"}</Pill>
        <Pill>{humanise(t.severity)}</Pill>
        <span className="ml-auto text-sm tabular-nums" title={`S ${s.s} x L ${s.l} x D ${s.d} = ${s.inherent}; F ${s.f}/4; residual ${s.residual}`}>
          Residual <span className="font-semibold">{s.residual}</span>
        </span>
      </div>
      {open ? (
        <div id={`tech-${t.technique_id}-d`} className="space-y-3 border-t border-border px-3 py-2 text-sm">
          <p>
            Inherent {s.inherent} = S {s.s} x L {s.l} ({s.maturity}) x D {s.d} ({s.data_sensitivity}
            {s.d_assumed ? ", assumed" : ""}). Defence F {s.f} of 4 ({humanise(s.defence)}). Residual = ({s.inherent} x {s.f} + 3) / 4 = {s.residual}. Family {s.family},{" "}
            {s.counted ? "counted in the score" : "not counted (a worse technique of this family is)"}.
          </p>
          <p>
            Rules: {t.rule_ids.join(", ")}. <Link to="/atlas/techniques/$id" params={{ id: t.technique_id }} className="underline">ATLAS description</Link>
          </p>
          {mine.map((f) => (
            <div key={f.rule_id} className="rounded border border-border p-2">
              <div className="font-medium">
                {f.rule_id} {f.rule_title} <Pill>{humanise(f.severity)}</Pill>
              </div>
              <PlainText className="mt-1">{f.rationale}</PlainText>
              {f.references.length > 0 ? (
                <ul className="mt-1 text-xs text-muted-foreground">
                  {(f.references as RuleReference[]).map((r, i) => (
                    <li key={i}>{r.atlas ?? `${r.title ?? ""} ${r.url ?? ""}`}</li>
                  ))}
                </ul>
              ) : null}
              {f.missing_attributes.length > 0 ? <p className="mt-1 text-xs">Unanswered: {f.missing_attributes.join(", ")}</p> : null}
              {f.evidence.length > 0 ? (
                <div className="mt-2 overflow-x-auto">
                  <table className="min-w-max text-xs">
                    <caption className="sr-only">Evidence for {f.rule_id}</caption>
                    <thead>
                      <tr className="text-left">
                        <th scope="col" className="px-2 py-1">Fact</th>
                        <th scope="col" className="px-2 py-1">Expected</th>
                        <th scope="col" className="px-2 py-1">Actual</th>
                        <th scope="col" className="px-2 py-1">Source</th>
                        <th scope="col" className="px-2 py-1">Result</th>
                      </tr>
                    </thead>
                    <tbody>
                      {(f.evidence as EvidenceEntry[])
                        .filter((e) => e.attribute)
                        .map((e, i) => (
                          <Trace key={i} e={e} />
                        ))}
                    </tbody>
                  </table>
                </div>
              ) : null}
            </div>
          ))}
          <div className="flex flex-wrap gap-2">
            <IfPermitted perm="risk:request">
              <Button asChild variant="outline">
                <Link to="/risk/new" search={{ asset: assetId, technique: t.technique_id } as never}>
                  Request risk acceptance
                </Link>
              </Button>
            </IfPermitted>
            <Button asChild variant="outline">
              <Link to="/controls" search={{ asset: assetId } as never}>
                Controls for this technique
              </Link>
            </Button>
          </div>
        </div>
      ) : null}
    </li>
  );
}

function Techniques({ techniques, assetId, assessmentId }: { techniques: TechniqueResult[]; assetId: string; assessmentId: string }) {
  const [showAll, setShowAll] = useState(false);
  const [group, setGroup] = useState<"none" | "tactic" | "family">("none");
  const findings = usePaged<Schemas["Finding"]>(["findings", assetId, assessmentId], (cursor) =>
    api.get("/api/v1/findings", { query: { asset_id: assetId, cursor, limit: 200 } }),
  );
  const tactics = useQuery({ queryKey: ["atlas", "tactics"], queryFn: () => api.get("/api/v1/atlas/tactics"), staleTime: Infinity });
  const sorted = [...techniques].sort(techniqueOrder);
  const shown = showAll || group !== "none" ? sorted : sorted.slice(0, 10);
  const groups = new Map<string, TechniqueResult[]>();
  for (const t of shown) {
    const keys = group === "tactic" ? (t.tactic_ids.length ? t.tactic_ids : ["none"]) : group === "family" ? [t.score.family] : [""];
    for (const k of keys) groups.set(k, [...(groups.get(k) ?? []), t]);
  }
  const order = group === "tactic" ? (tactics.data?.items ?? []).map((x) => x.id) : [...groups.keys()].sort();
  const name = (k: string) => (group === "tactic" ? (tactics.data?.items.find((x) => x.id === k)?.name ?? k) : k);
  const keys = [...new Set([...order.filter((k) => groups.has(k)), ...groups.keys()])];

  return (
    <Section title={`Techniques (${techniques.length})`} id="techniques">
      <div className="mb-3 max-w-xs">
        <Field label="Group by" htmlFor="group">
          <SelectInput id="group" value={group} onChange={(e) => setGroup(e.target.value as typeof group)}>
            <option value="none">Worst first (no grouping)</option>
            <option value="tactic">Tactic</option>
            <option value="family">Technique family</option>
          </SelectInput>
        </Field>
      </div>
      {techniques.length === 0 ? <EmptyState title="No techniques apply" /> : null}
      {findings.error ? <ProblemMessage error={findings.error} /> : null}
      {keys.map((k) => (
        <div key={k} className="mb-4">
          {group !== "none" ? <h3 className="mb-1 font-medium">{name(k)}</h3> : null}
          <ul className="space-y-2">
            {groups.get(k)!.map((t) => (
              <TechniqueRow key={t.technique_id} t={t} assetId={assetId} findings={findings.items} />
            ))}
          </ul>
        </div>
      ))}
      {group === "none" && sorted.length > 10 ? (
        <Button variant="outline" onClick={() => setShowAll(!showAll)}>
          {showAll ? "Show the first 10" : `Show all ${sorted.length}`}
        </Button>
      ) : null}
    </Section>
  );
}

function Questions({ questions }: { questions: Question[] }) {
  return (
    <Section title="Questions to answer" id="questions">
      {questions.length === 0 ? (
        <p className="text-sm text-muted-foreground">Nothing is waiting on an answer.</p>
      ) : (
        <ul className="space-y-2">
          {questions.map((q) => (
            <li key={`${q.subject.asset_id}-${q.attribute}`} className="rounded-md border border-border px-3 py-2 text-sm">
              <div className="font-medium">{q.question}</div>
              <div className="text-xs text-muted-foreground">
                {q.subject.name} | would settle {q.techniques.join(", ") || "no technique"} {q.used_by_score ? "| the score assumed an answer" : ""}
              </div>
              <Link to="/inventory/$assetId" params={{ assetId: q.subject.asset_id }} hash={`fact-${q.attribute}`} className="text-xs underline">
                Answer it
              </Link>
            </li>
          ))}
        </ul>
      )}
    </Section>
  );
}

function ClearingFacts({ review }: { review: Schemas["AssetReview"] }) {
  const qc = useQueryClient();
  const confirm = useMutation({
    mutationFn: (f: { asset_id: string; attribute: string }) =>
      api.post("/api/v1/assets/{id}/attributes/confirm", { params: { id: f.asset_id }, body: { names: [f.attribute] } }),
    onSuccess: () => qc.invalidateQueries({ queryKey: ["review"] }),
  });
  return (
    <Section title="Answers that keep techniques off this profile" id="clearing">
      <p className="mb-2 text-sm text-muted-foreground">These answers decided that techniques do not apply. If one is wrong, the profile is too optimistic.</p>
      {confirm.error ? <ProblemMessage error={confirm.error} /> : null}
      {review.clearing_facts.length === 0 ? <p className="text-sm text-muted-foreground">None.</p> : null}
      <ul className="space-y-2">
        {review.clearing_facts.map((f) => {
          const prov = f.provenance as { source?: string; source_ref?: string | null; set_at?: string | null } | null | undefined;
          return (
            <li key={`${f.asset_id}-${f.attribute}`} className="rounded-md border border-border px-3 py-2 text-sm">
              <div className="flex flex-wrap items-center gap-2">
                <span className="font-medium">
                  {f.asset_name ?? f.asset_id}: {humanise(f.attribute)} = {typeof f.value === "string" ? f.value : JSON.stringify(f.value)}
                </span>
                {prov?.source ? <ProvenanceBadge source={prov.source} sourceRef={prov.source_ref} at={prov.set_at} /> : null}
                <AgeBadge days={f.age_days} stale={f.stale} />
              </div>
              <div className="text-xs text-muted-foreground">Keeps off {plural(f.techniques.length, "technique")}: {f.techniques.join(", ")}</div>
              <div className="mt-1 flex gap-2">
                <IfPermitted perm="assets:write">
                  <Button variant="outline" className="h-7 px-2 text-xs" disabled={confirm.isPending} onClick={() => confirm.mutate(f)}>
                    Confirm still true
                  </Button>
                  <Button asChild variant="outline" className="h-7 px-2 text-xs">
                    <Link to="/inventory/$assetId" params={{ assetId: f.asset_id }} hash={`fact-${f.attribute}`}>
                      Edit
                    </Link>
                  </Button>
                </IfPermitted>
              </div>
            </li>
          );
        })}
      </ul>
    </Section>
  );
}

function Recheck({ review }: { review: Schemas["AssetReview"] }) {
  const qc = useQueryClient();
  const stale = review.facts.filter((f) => f.stale);
  const byAsset = new Map<string, Schemas["FactAge"][]>();
  for (const f of stale) byAsset.set(f.asset_id, [...(byAsset.get(f.asset_id) ?? []), f]);
  const confirm = useMutation({
    mutationFn: (v: { id: string; names: string[] }) => api.post("/api/v1/assets/{id}/attributes/confirm", { params: { id: v.id }, body: { names: v.names } }),
    onSuccess: () => qc.invalidateQueries({ queryKey: ["review"] }),
  });
  const confirmAll = () => stale.length && Promise.all([...byAsset].map(([id, fs]) => confirm.mutateAsync({ id, names: fs.map((f) => f.attribute) })));
  return (
    <Section
      title="Facts to re-check"
      id="recheck"
      actions={
        stale.length > 0 ? (
          <IfPermitted perm="assets:write">
            <Button variant="outline" disabled={confirm.isPending} onClick={() => void confirmAll()}>
              Confirm all still true
            </Button>
          </IfPermitted>
        ) : undefined
      }
    >
      {confirm.error ? <ProblemMessage error={confirm.error} /> : null}
      {stale.length === 0 ? <p className="text-sm text-muted-foreground">Every fact was checked recently.</p> : null}
      <ul className="space-y-1 text-sm">
        {stale.map((f) => (
          <li key={`${f.asset_id}-${f.attribute}`} className="flex flex-wrap items-center gap-2">
            {f.asset_name}: {humanise(f.attribute)} <ProvenanceBadge source={f.source} /> <AgeBadge days={f.age_days} stale />
          </li>
        ))}
      </ul>
    </Section>
  );
}

export function ThreatProfile({ assetId }: { assetId: string }) {
  const qc = useQueryClient();
  const canRun = usePermitted("assessments:run");
  const profile = useQuery({ queryKey: ["profile", assetId], queryFn: () => api.get("/api/v1/assets/{id}/profile", { params: { id: assetId } }), retry: false });
  const review = useQuery({ queryKey: ["review", assetId], queryFn: () => api.get("/api/v1/assets/{id}/review", { params: { id: assetId } }) });
  const assess = useMutation({ mutationFn: () => api.post("/api/v1/assets/{id}/assessments", { params: { id: assetId } }), onSuccess: () => qc.invalidateQueries() });

  if (profile.isLoading || review.isLoading) return <Loading />;
  const notAssessed = profile.error && (profile.error as { status?: number }).status === 404;
  if (profile.error && !notAssessed) return <ProblemMessage error={profile.error} />;
  if (review.error) return <ProblemMessage error={review.error} />;
  const rv = review.data!;
  const p = profile.data;

  if (!p) {
    return (
      <div>
        <PageHeader title={rv.asset.name} description="Threat profile" />
        <EmptyState
          title="Not assessed yet"
          action={
            canRun ? (
              <Button onClick={() => assess.mutate()} disabled={assess.isPending}>
                Assess now
              </Button>
            ) : undefined
          }
        >
          Answer the questions on the asset, then assess it.
        </EmptyState>
        {assess.error ? <ProblemMessage error={assess.error} /> : null}
      </div>
    );
  }
  const a = p.assessment;
  const ruleSet = `rule set ${a.rule_set.id} ${a.rule_set.version}`;
  return (
    <div>
      <PageHeader
        title={p.asset.name}
        description={
          <>
            {humanise(p.asset.type)} | {ruleSet} ({a.rule_set.signed ? "signed" : "not signed"}) | ATLAS {a.atlas_release} | assessed {formatDateTime(a.created_at)}
          </>
        }
        actions={
          <>
            <Button asChild variant="outline">
              <Link to="/profile/$assetId/history" params={{ assetId }}>History</Link>
            </Button>
            <Button asChild variant="outline">
              <Link to="/inventory/$assetId" params={{ assetId }}>Edit facts</Link>
            </Button>
            {canRun ? (
              <Button onClick={() => assess.mutate()} disabled={assess.isPending}>
                {assess.isPending ? "Assessing..." : "Re-assess"}
              </Button>
            ) : null}
          </>
        }
      />
      {assess.error ? <ProblemMessage error={assess.error} /> : null}
      {p.stale_reasons.length > 0 ? (
        <p role="alert" className="mb-4 rounded-md border border-amber-700/40 bg-amber-100 px-3 py-2 text-sm text-amber-950 dark:bg-amber-950 dark:text-amber-100">
          This profile is out of date: {p.stale_reasons.map(humanise).join(", ").toLowerCase()}. Re-assess to refresh it.
        </p>
      ) : null}
      <Decision review={rv} assetId={assetId} ruleSet={ruleSet} />
      <FixFirst review={rv} assetId={assetId} />
      <ScoreBox score={p.score as AssetScore} />
      <Techniques techniques={p.techniques as TechniqueResult[]} assetId={assetId} assessmentId={a.id} />
      <Questions questions={p.questions as Question[]} />
      <ClearingFacts review={rv} />
      <Recheck review={rv} />
    </div>
  );
}
