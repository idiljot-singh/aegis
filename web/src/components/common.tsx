// Small shared building blocks.
// Props:
//   PageHeader     { title, description?, actions? }          renders the page <h1>
//   Section        { title, id?, actions?, children }         titled <section> (h2)
//   IfPermitted    { perm: string|string[], children, fallback? }   hides actions the role may not take
//   ProblemMessage { error }                                  an ApiError (or any error) as one sentence, role=alert
//   Loading        { label? }                                 polite status text
//   EmptyState     { title, children?, action? }              empty list with the next action
//   QueryState     { q, children(data), empty?(data)->boolean, emptyState? }   loading, error, empty, data
//   PlainText      { children }                               ATLAS, crosswalk and user text as text only (pre-wrap, never HTML)
//   Stat           { label, value, hint?, to? }               big number tile
import type { ReactNode } from "react";
import type { UseQueryResult } from "@tanstack/react-query";
import { Link } from "@tanstack/react-router";
import { usePermitted } from "@/lib/session";
import { problemText } from "@/lib/problem";
import { cn } from "@/lib/utils";

export function PageHeader({ title, description, actions }: { title: string; description?: ReactNode; actions?: ReactNode }) {
  return (
    <div className="mb-4 flex flex-wrap items-start justify-between gap-3">
      <div className="min-w-0">
        <h1 className="text-2xl font-semibold tracking-tight">{title}</h1>
        {description ? <p className="mt-1 max-w-3xl text-sm text-muted-foreground">{description}</p> : null}
      </div>
      {actions ? <div className="flex flex-wrap items-center gap-2">{actions}</div> : null}
    </div>
  );
}

export function Section({
  title,
  id,
  actions,
  children,
  className,
}: {
  title: string;
  id?: string;
  actions?: ReactNode;
  children: ReactNode;
  className?: string;
}) {
  const hid = id ? `${id}-h` : undefined;
  return (
    <section id={id} aria-labelledby={hid} className={cn("mb-6 scroll-mt-16", className)}>
      <div className="mb-2 flex flex-wrap items-center justify-between gap-2">
        <h2 id={hid} className="text-lg font-semibold">
          {title}
        </h2>
        {actions}
      </div>
      {children}
    </section>
  );
}

export function IfPermitted({ perm, children, fallback = null }: { perm: string | string[]; children: ReactNode; fallback?: ReactNode }) {
  return usePermitted(perm) ? <>{children}</> : <>{fallback}</>;
}

export function ProblemMessage({ error }: { error: unknown }) {
  return (
    <p role="alert" className="rounded-md border border-red-700/40 bg-red-100 px-3 py-2 text-sm text-red-950 dark:bg-red-950 dark:text-red-100">
      {problemText(error)}
    </p>
  );
}

export function Loading({ label = "Loading" }: { label?: string }) {
  return (
    <p role="status" className="text-sm text-muted-foreground">
      {label}...
    </p>
  );
}

export function EmptyState({ title, children, action }: { title: string; children?: ReactNode; action?: ReactNode }) {
  return (
    <div className="rounded-md border border-dashed border-border p-6 text-center">
      <p className="font-medium">{title}</p>
      {children ? <p className="mt-1 text-sm text-muted-foreground">{children}</p> : null}
      {action ? <div className="mt-3">{action}</div> : null}
    </div>
  );
}

export function QueryState<T>({
  q,
  children,
  isEmpty,
  emptyState,
}: {
  q: Pick<UseQueryResult<T>, "data" | "error" | "isLoading">;
  children: (data: T) => ReactNode;
  isEmpty?: (data: T) => boolean;
  emptyState?: ReactNode;
}) {
  if (q.isLoading) return <Loading />;
  if (q.error) return <ProblemMessage error={q.error} />;
  if (q.data === undefined) return null;
  if (isEmpty?.(q.data)) return <>{emptyState ?? <EmptyState title="Nothing here yet" />}</>;
  return <>{children(q.data)}</>;
}

/** Text from ATLAS, crosswalks or users. Always a text node (ADR 0011 rule 4), never HTML; links are not made clickable. */
export function PlainText({ children, className }: { children: string | null | undefined; className?: string }) {
  return <p className={cn("whitespace-pre-wrap break-words", className)}>{children}</p>;
}

export function Stat({ label, value, hint, to }: { label: string; value: ReactNode; hint?: ReactNode; to?: string }) {
  const body = (
    <>
      <div className="text-sm text-muted-foreground">{label}</div>
      <div className="mt-1 text-2xl font-semibold tabular-nums">{value}</div>
      {hint ? <div className="mt-1 text-xs text-muted-foreground">{hint}</div> : null}
    </>
  );
  const cls = "block rounded-md border border-border p-3";
  return to ? (
    <Link to={to} className={cn(cls, "hover:bg-accent focus-visible:outline-2 focus-visible:outline-ring")}>
      {body}
    </Link>
  ) : (
    <div className={cls}>{body}</div>
  );
}
