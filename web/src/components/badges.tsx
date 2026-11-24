// Badges. Colour is never the only signal: every badge carries words (handoff U1).
// Props:
//   Pill          { tone?: "neutral"|"good"|"warn"|"bad"|"info", children }
//   VerdictBadge  { verdict: "go"|"conditional"|"no_go"|"not_assessed" }       "Go" / "Go with conditions" / "No-go"
//   RatingBadge   { rating: "critical"|"high"|"medium"|"low"|"none", score?: number }
//   ProvenanceBadge { source: "manual"|"import"|"scan"|"discovery"|"mcp"|"api" }
//   AgeBadge      { days: number|null|undefined, stale?: boolean }              "12 days" / "Stale: 240 days"
import type { ReactNode } from "react";
import { AlertTriangle, CheckCircle2, CircleHelp, ShieldAlert } from "lucide-react";
import { cn } from "@/lib/utils";
import { formatDate, humanise, plural } from "@/lib/format";

type Tone = "neutral" | "good" | "warn" | "bad" | "info";

const TONES: Record<Tone, string> = {
  neutral: "border-border bg-muted text-foreground",
  good: "border-green-700/40 bg-green-100 text-green-950 dark:bg-green-950 dark:text-green-100",
  warn: "border-amber-700/40 bg-amber-100 text-amber-950 dark:bg-amber-950 dark:text-amber-100",
  bad: "border-red-700/40 bg-red-100 text-red-950 dark:bg-red-950 dark:text-red-100",
  info: "border-blue-700/40 bg-blue-100 text-blue-950 dark:bg-blue-950 dark:text-blue-100",
};

export function Pill({ tone = "neutral", children, className, title }: { tone?: Tone; children: ReactNode; className?: string; title?: string }) {
  return (
    <span
      title={title}
      className={cn(
        "inline-flex items-center gap-1 whitespace-nowrap rounded-full border px-2 py-0.5 text-xs font-medium",
        TONES[tone],
        className,
      )}
    >
      {children}
    </span>
  );
}

const VERDICTS: Record<string, { label: string; tone: Tone; icon: typeof CheckCircle2 }> = {
  go: { label: "Go", tone: "good", icon: CheckCircle2 },
  conditional: { label: "Go with conditions", tone: "warn", icon: AlertTriangle },
  no_go: { label: "No-go", tone: "bad", icon: ShieldAlert },
  not_assessed: { label: "Not assessed", tone: "neutral", icon: CircleHelp },
};

export function VerdictBadge({ verdict }: { verdict: string }) {
  const v = VERDICTS[verdict] ?? { label: humanise(verdict), tone: "neutral" as Tone, icon: CircleHelp };
  const Icon = v.icon;
  return (
    <Pill tone={v.tone}>
      <Icon className="size-3.5" aria-hidden="true" />
      {v.label}
    </Pill>
  );
}

const RATING_TONE: Record<string, Tone> = { critical: "bad", high: "bad", medium: "warn", low: "info", none: "good" };

export function RatingBadge({ rating, score }: { rating?: string | null; score?: number | null }) {
  if (!rating) return <Pill>Not rated</Pill>;
  return (
    <Pill tone={RATING_TONE[rating] ?? "neutral"}>
      {humanise(rating)}
      {score !== undefined && score !== null ? <span className="font-normal">({score})</span> : null}
    </Pill>
  );
}

/** `source_ref` of an import is "<file name> sha256:<hex>" (phase 2b Part D). */
export function ProvenanceBadge({ source, sourceRef, at }: { source: string; sourceRef?: string | null; at?: string | null }) {
  const m = source === "import" ? /^(.*) sha256:([0-9a-f]{64})$/.exec(sourceRef ?? "") : null;
  if (!m) return <Pill title="Where this fact came from">{humanise(source)}</Pill>;
  const text = `Imported from ${m[1]} (${m[2]!.slice(0, 12)})${at ? `, ${formatDate(at)}` : ""}`;
  // Full reference on hover (title) and focus (tabIndex + aria-label read out).
  return (
    <span tabIndex={0} title={sourceRef ?? undefined} aria-label={`${text}. Full reference: ${sourceRef}`} className="rounded-full focus:outline-none focus-visible:ring-2 focus-visible:ring-ring">
      <Pill tone="info">{text}</Pill>
    </span>
  );
}

export function AgeBadge({ days, stale }: { days?: number | null; stale?: boolean }) {
  if (days === undefined || days === null) return <Pill>Age unknown</Pill>;
  return stale ? (
    <Pill tone="warn">
      <AlertTriangle className="size-3.5" aria-hidden="true" />
      Stale: {plural(days, "day")}
    </Pill>
  ) : (
    <Pill>{plural(days, "day")}</Pill>
  );
}
