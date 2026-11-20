// Local helpers for F2 screens (controls, risk, heatmap, trends, frameworks, reports).
import type { ReactNode } from "react";
import { Pill } from "@/components/badges";
import type { Schemas } from "@/lib/api/client";
import { humanise } from "@/lib/format";

export type Control = Schemas["Control"];

const TONE: Record<string, "neutral" | "good" | "warn" | "bad" | "info"> = {
  open: "neutral",
  in_progress: "info",
  implemented: "good",
  verified: "good",
  not_applicable: "neutral",
};

/** Words, not colour alone. Aged-out verification shows as "Re-verify due" (K1). */
export function StatusPill({ status, reverifyDue }: { status: string; reverifyDue?: boolean }) {
  if (status === "verified" && reverifyDue) return <Pill tone="warn">Verified, re-verify due</Pill>;
  return <Pill tone={TONE[status] ?? "neutral"}>{humanise(status)}</Pill>;
}

/** YYYY-MM-DD (UTC) `days` from today. */
export function isoDay(days: number, now = new Date()): string {
  return new Date(now.getTime() + days * 86_400_000).toISOString().slice(0, 10);
}

export function who(p?: { display_name?: string | null } | null): ReactNode {
  if (!p) return "-";
  return p.display_name ?? "Former member";
}
