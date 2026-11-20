// Engine output shapes (phase 1 handoff A8) that the OpenAPI schema leaves as `unknown`.
export type Tri = "true" | "false" | "unknown";
export interface Provenance {
  source: string;
  source_ref?: string | null;
  set_by?: string | null;
  set_at?: string | null;
}
export interface EvidenceEntry {
  path: string;
  subject: string;
  node: string;
  attribute?: string | null;
  operator?: string | null;
  expected?: unknown;
  actual: unknown;
  provenance?: Provenance | "derived" | null;
  result: Tri;
}
export interface TechniqueScore {
  severity: string;
  s: number;
  maturity: string;
  l: number;
  data_sensitivity: string;
  d: number;
  d_assumed: boolean;
  inherent: number;
  defence: string;
  f: number;
  residual: number;
  family: string;
  counted: boolean;
}
export interface TechniqueMitigation {
  id: string;
  name: string;
  control_state: string;
}
export interface TechniqueResult {
  technique_id: string;
  name: string;
  tactic_ids: string[];
  maturity: string;
  status: "applies" | "undetermined";
  severity: string;
  rule_ids: string[];
  score: TechniqueScore;
  mitigations: TechniqueMitigation[];
}
export interface Question {
  subject: { asset_id: string; type: string; name: string };
  attribute: string;
  label: string;
  question: string;
  techniques: string[];
  rules: string[];
  used_by_score: boolean;
}
export interface RuleReference {
  atlas?: string;
  url?: string;
  title?: string;
}
export interface AssetScore {
  total: number;
  potential: number;
  rating: string;
  potential_rating: string;
  assumptions: { attribute: string; assumed: string; reason: string }[];
}

/** ADR 0026 technique order: applies first, then residual (high to low), then ID. */
export function techniqueOrder(a: TechniqueResult, b: TechniqueResult): number {
  if (a.status !== b.status) return a.status === "applies" ? -1 : 1;
  if (a.score.residual !== b.score.residual) return b.score.residual - a.score.residual;
  return a.technique_id < b.technique_id ? -1 : a.technique_id > b.technique_id ? 1 : 0;
}
