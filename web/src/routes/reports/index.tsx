// Reports and exports (U2 /reports, handoff Part P). Plain download links: the server builds every file (U5), and each download is audited.
import { useState } from "react";
import { createRoute } from "@tanstack/react-router";
import { useQuery } from "@tanstack/react-query";
import type { RouteFactory } from "@/lib/routes";
import { api, downloadUrl } from "@/lib/api/client";
import { PageHeader, Section } from "@/components/common";
import { Field, SelectInput } from "@/components/ui/form";

const CSV: { kind: string; label: string; hint: string }[] = [
  { kind: "assets", label: "Assets (CSV)", hint: "Verdict, score and rating per asset." },
  { kind: "findings", label: "Findings (CSV)", hint: "One row per technique and rule, from the latest assessments." },
  { kind: "controls", label: "Controls (CSV)", hint: "Status, owner, due date, evidence count." },
  { kind: "risk_acceptances", label: "Risk exceptions (CSV)", hint: "Every request, with reason and dates." },
  { kind: "framework_coverage", label: "Framework coverage (CSV)", hint: "Per crosswalk item: exposures, defended, controls in place." },
];

const linkCls = "inline-flex h-9 items-center rounded-md border border-border bg-background px-3 text-sm font-medium hover:bg-accent focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-ring";

export function ReportsScreen() {
  const [assetId, setAssetId] = useState("");
  const assets = useQuery({ queryKey: ["assets", "picker"], queryFn: () => api.get("/api/v1/assets", { query: { limit: 200 } }), retry: false });
  return (
    <div>
      <PageHeader title="Reports" description="Built fresh on every download from the same numbers as the screens. Each download is recorded in the audit log. Mapped by signed rules, not by AI; not a guarantee of security." />
      <Section title="PDF reports">
        <div className="flex flex-wrap items-end gap-3">
          <a href={downloadUrl("/api/v1/reports/organisation.pdf")} download className={linkCls}>
            Organisation report (PDF)
          </a>
        </div>
        <div className="mt-4 flex flex-wrap items-end gap-3">
          <Field label="Asset" htmlFor="rp-asset">
            <SelectInput id="rp-asset" value={assetId} onChange={(e) => setAssetId(e.target.value)}>
              <option value="">Choose an asset</option>
              {(assets.data?.items ?? []).map((a) => (
                <option key={a.id} value={a.id}>
                  {a.name}
                </option>
              ))}
            </SelectInput>
          </Field>
          {assetId ? (
            <a href={downloadUrl(`/api/v1/reports/assets/${encodeURIComponent(assetId)}.pdf`)} download className={linkCls}>
              Asset report (PDF)
            </a>
          ) : (
            <span className="pb-2 text-sm text-muted-foreground">Choose an asset to download its report.</span>
          )}
        </div>
      </Section>
      <Section title="Data exports">
        <ul className="grid gap-3 md:grid-cols-2">
          {CSV.map((c) => (
            <li key={c.kind} className="rounded-md border border-border p-3">
              <a href={downloadUrl(`/api/v1/exports/${c.kind}.csv`)} download className="font-medium underline">
                {c.label}
              </a>
              <p className="mt-1 text-sm text-muted-foreground">{c.hint}</p>
            </li>
          ))}
        </ul>
      </Section>
      <Section title="ATT&CK Navigator layer">
        <p className="mb-2 text-sm text-muted-foreground">Open the file in the ATLAS Navigator. The organisation layer counts the assets each technique applies to; an asset layer shows its residual score.</p>
        <div className="flex flex-wrap gap-3">
          <a href={downloadUrl("/api/v1/exports/navigator-layer.json")} download className={linkCls}>
            Navigator layer, organisation (JSON)
          </a>
          {assetId ? (
            <a href={downloadUrl("/api/v1/exports/navigator-layer.json", { asset_id: assetId })} download className={linkCls}>
              Navigator layer, chosen asset (JSON)
            </a>
          ) : null}
        </div>
      </Section>
    </div>
  );
}

export const routes: RouteFactory = (root) => [createRoute({ getParentRoute: () => root, path: "/reports", component: ReportsScreen })];
