import { ApiError } from "@/lib/api/client";

// Stable `code` to a sentence (handoff U4: 409 codes turned into text).
const SENTENCES: Record<string, string> = {
  invalid_transition: "That change is not allowed from the control's current status.",
  evidence_required: "Add evidence first: a link or a file that shows the control is in place.",
  person_required: "Only a signed-in person can verify a control, not an API token.",
  same_person: "A different person must verify this control than the one who implemented it.",
  quota_exceeded: "A storage or count limit was reached.",
  already_active: "There is already a pending or active acceptance for this technique.",
  not_open: "This request is no longer open.",
  self_approval: "You cannot approve your own request.",
  last_admin: "The last administrator cannot be removed or changed.",
  already_withdrawn: "This evidence was already withdrawn.",
  not_in_profile: "That technique is not in the asset's current profile.",
  csrf_failed: "Your session changed. Reload the page and try again.",
  unauthenticated: "You are signed out. Sign in again.",
  rate_limited: "Too many requests.",
  network: "Could not reach the server. Check your connection and try again.",
  conflict: "That conflicts with the current state. Reload and try again.",
};

/** One sentence for any error; no internal detail for 5xx (only the request id). */
export function problemText(e: unknown): string {
  if (!(e instanceof ApiError)) return "Something went wrong.";
  if (e.status === 501) return "This part is not available yet.";
  if (e.status === 403) return "You need a different role for that action.";
  if (e.status === 404) return "Not found.";
  if (e.status === 429)
    return e.retryAfter ? `Too many requests. Try again in ${e.retryAfter} seconds.` : SENTENCES.rate_limited!;
  if (e.status >= 500) return `Server error${e.requestId ? ` (request ${e.requestId})` : ""}. Try again later.`;
  return SENTENCES[e.code] ?? e.detail ?? e.title;
}

/** Field errors by field name, for showing next to inputs (422). */
export function fieldErrors(e: unknown): Record<string, string> {
  const out: Record<string, string> = {};
  if (e instanceof ApiError) for (const f of e.errors) out[f.field] = f.message;
  return out;
}
