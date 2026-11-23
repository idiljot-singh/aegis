import { useQuery } from "@tanstack/react-query";
import { api } from "@/lib/api/client";

export interface LabelledValue {
  label: string;
  description: string;
}
export interface VocabAttribute {
  type: "bool" | "enum" | "set" | "integer";
  values?: string | Record<string, LabelledValue>;
  min?: number;
  max?: number;
  applies_to: string[];
  label: string;
  question?: string;
  help?: string;
  derived?: boolean;
  deprecated?: boolean;
}
export interface Vocabulary {
  version: number;
  asset_types: Record<string, LabelledValue>;
  links: { from: string; rel: string; to: string }[]; // one entry per (from, rel, to), as the API sends it
  value_sets: Record<string, Record<string, LabelledValue>>;
  attributes: Record<string, VocabAttribute>;
}

/** GET /vocabulary (typed here: the schema calls it a plain object). */
export const useVocabulary = () =>
  useQuery({
    queryKey: ["vocabulary"],
    queryFn: async () => (await api.get("/api/v1/vocabulary")) as unknown as Vocabulary,
    staleTime: Infinity,
  });

/** Allowed values of an enum or set attribute, resolving a named value set. */
export function allowedValues(v: Vocabulary, a: VocabAttribute): Record<string, LabelledValue> {
  if (!a.values) return {};
  return typeof a.values === "string" ? (v.value_sets[a.values] ?? {}) : a.values;
}

export const assetTypeLabel = (v: Vocabulary | undefined, type: string) => v?.asset_types[type]?.label ?? type;
