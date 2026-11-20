// ATLAS reference pages. All ATLAS text is rendered as plain text (ADR 0011 rule 4).
import { createRoute, Link, useParams } from "@tanstack/react-router";
import { useQuery } from "@tanstack/react-query";
import type { RouteFactory } from "@/lib/routes";
import { api } from "@/lib/api/client";
import { PageHeader, PlainText, QueryState, Section } from "@/components/common";
import { Pill } from "@/components/badges";

function TechniquePage() {
  const { id } = useParams({ strict: false }) as { id: string };
  const q = useQuery({ queryKey: ["atlas", "technique", id], queryFn: () => api.get("/api/v1/atlas/techniques/{id}", { params: { id } }) });
  return (
    <QueryState q={q}>
      {(t) => (
        <div className="max-w-3xl">
          <PageHeader title={`${t.id} ${t.name}`} description={`Maturity: ${t.maturity}. Platforms: ${t.platforms.join(", ") || "not stated"}.`} />
          <Section title="Description">
            <PlainText>{t.description}</PlainText>
          </Section>
          <Section title="Mitigations">
            {t.mitigations.length === 0 ? <p className="text-sm text-muted-foreground">No mitigations are linked.</p> : null}
            <ul className="space-y-3">
              {t.mitigations.map((m) => (
                <li key={m.id}>
                  <Link to="/atlas/mitigations/$id" params={{ id: m.id }} className="font-medium underline">
                    {m.id} {m.name}
                  </Link>
                  <PlainText className="text-sm text-muted-foreground">{m.description}</PlainText>
                </li>
              ))}
            </ul>
          </Section>
          {t.subtechnique_ids.length > 0 ? (
            <Section title="Sub-techniques">
              <ul className="flex flex-wrap gap-2">
                {t.subtechnique_ids.map((s) => (
                  <li key={s}>
                    <Link to="/atlas/techniques/$id" params={{ id: s }} className="underline">{s}</Link>
                  </li>
                ))}
              </ul>
            </Section>
          ) : null}
          {t.parent_id ? (
            <p className="text-sm">
              Part of <Link to="/atlas/techniques/$id" params={{ id: t.parent_id }} className="underline">{t.parent_id}</Link>
            </p>
          ) : null}
          <Section title="Case studies">
            {t.case_study_ids.length === 0 ? <p className="text-sm text-muted-foreground">None recorded.</p> : null}
            <ul className="flex flex-wrap gap-2">
              {t.case_study_ids.map((c) => (
                <li key={c}><Pill>{c}</Pill></li>
              ))}
            </ul>
          </Section>
        </div>
      )}
    </QueryState>
  );
}

function MitigationPage() {
  const { id } = useParams({ strict: false }) as { id: string };
  const q = useQuery({ queryKey: ["atlas", "mitigation", id], queryFn: () => api.get("/api/v1/atlas/mitigations/{id}", { params: { id } }) });
  return (
    <QueryState q={q}>
      {(m) => (
        <div className="max-w-3xl">
          <PageHeader title={`${m.id} ${m.name}`} description={[...m.categories, ...m.lifecycle_phases].join(", ")} />
          <Section title="Description">
            <PlainText>{m.description}</PlainText>
          </Section>
          <Section title="Techniques it defends against">
            <ul className="space-y-3">
              {m.techniques.map((t) => (
                <li key={t.id}>
                  <Link to="/atlas/techniques/$id" params={{ id: t.id }} className="font-medium underline">
                    {t.id} {t.name}
                  </Link>
                  <PlainText className="text-sm text-muted-foreground">{t.description}</PlainText>
                </li>
              ))}
            </ul>
          </Section>
        </div>
      )}
    </QueryState>
  );
}

export const routes: RouteFactory = (root) => [
  createRoute({ getParentRoute: () => root, path: "/atlas/techniques/$id", component: TechniquePage }),
  createRoute({ getParentRoute: () => root, path: "/atlas/mitigations/$id", component: MitigationPage }),
];
