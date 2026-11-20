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
  inherent: number;
  defence_factor?: number;
  f?: number;
  residual: number;
  family?: string;
  counted?: boolean;
  [k: string]: unknown;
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
  attribute?: string;
  asset_id?: string;
  asset_name?: string;
  question?: string;
  techniques?: string[];
  [k: string]: unknown;
}
export interface AssetScore {
  total: number;
  potential: number;
  rating: string;
  potential_rating: string;
  assumptions: { attribute: string; assumed: string; reason: string }[];
}
