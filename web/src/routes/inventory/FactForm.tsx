// Fact form generated from the vocabulary (ADR 0009): question text, allowed values, provenance, age.
// Props:
//   type       asset type; only attributes that apply to it are shown (derived and deprecated ones are not)
//   vocab      the vocabulary
//   initial    stored attributes by name (value, source, set_at, optional confirmed_at)
//   ages       fact ages from GET /assets/{id}/review by attribute name (stale flag)
//   errors     field errors by "attributes.<name>"
//   pending    disable while saving
//   submitLabel
//   onSubmit   (changes) => void; changes has only changed attributes, `null` clears a fact
//   onConfirm? (name) => void; "Confirm still true" for one fact
import { useMemo, useState } from "react";
import { Button } from "@/components/ui/button";
import { Field, SelectInput, TextInput } from "@/components/ui/form";
import { AgeBadge, ProvenanceBadge } from "@/components/badges";
import { allowedValues, type Vocabulary, type VocabAttribute } from "@/lib/vocabulary";
import { formatDate, plural } from "@/lib/format";
import type { Schemas } from "@/lib/api/client";

export type StoredAttribute = Schemas["Attribute"] & { confirmed_at?: string | null };

type Raw = string | string[];

function toRaw(a: VocabAttribute, v: unknown): Raw {
  if (v === undefined || v === null) return a.type === "set" ? [] : "";
  if (a.type === "set") return Array.isArray(v) ? (v as string[]) : [];
  return String(v);
}

function fromRaw(a: VocabAttribute, r: Raw): unknown {
  if (a.type === "set") return (r as string[]).length ? [...(r as string[])].sort() : null;
  if (r === "") return null;
  if (a.type === "bool") return r === "true";
  if (a.type === "integer") return Number(r);
  return r;
}

const same = (a: unknown, b: unknown) => JSON.stringify(a) === JSON.stringify(b);

export function FactForm({
  type,
  vocab,
  initial = {},
  ages = {},
  errors = {},
  pending,
  submitLabel,
  onSubmit,
  onConfirm,
}: {
  type: string;
  vocab: Vocabulary;
  initial?: Record<string, StoredAttribute>;
  ages?: Record<string, Schemas["FactAge"]>;
  errors?: Record<string, string>;
  pending?: boolean;
  submitLabel: string;
  onSubmit: (changes: Record<string, unknown>) => void;
  onConfirm?: (name: string) => void;
}) {
  const attrs = useMemo(
    () =>
      Object.entries(vocab.attributes)
        .filter(([, a]) => a.applies_to.includes(type) && !a.derived && !a.deprecated)
        .sort(([x], [y]) => x.localeCompare(y)),
    [vocab, type],
  );
  const [now] = useState(() => Date.now());
  const [raw, setRaw] = useState<Record<string, Raw>>(() =>
    Object.fromEntries(attrs.map(([n, a]) => [n, toRaw(a, initial[n]?.value)])),
  );

  const submit = (e: React.FormEvent) => {
    e.preventDefault();
    const changes: Record<string, unknown> = {};
    for (const [n, a] of attrs) {
      const next = fromRaw(a, raw[n] ?? "");
      const prev = initial[n] ? fromRaw(a, toRaw(a, initial[n].value)) : null;
      if (!same(next, prev)) changes[n] = next;
    }
    onSubmit(changes);
  };

  return (
    <form onSubmit={submit} className="space-y-4">
      {attrs.map(([name, a]) => {
        const id = `fact-${name}`;
        const stored = initial[name];
        const age = ages[name];
        const err = errors[`attributes.${name}`];
        const values = allowedValues(vocab, a);
        const set = (v: Raw) => setRaw((r) => ({ ...r, [name]: v }));
        return (
          <div key={name} className="rounded-md border border-border p-3">
            {a.type === "set" ? (
              <fieldset aria-describedby={`${id}-meta`}>
                <legend className="text-sm font-medium">{a.question ?? a.label}</legend>
                {a.help ? <p className="text-xs text-muted-foreground">{a.help}</p> : null}
                <div className="mt-2 grid gap-1 sm:grid-cols-2">
                  {Object.entries(values).map(([k, v]) => (
                    <label key={k} className="flex items-start gap-2 text-sm" title={v.description}>
                      <input
                        type="checkbox"
                        className="mt-1"
                        checked={(raw[name] as string[]).includes(k)}
                        onChange={(e) =>
                          set(e.target.checked ? [...(raw[name] as string[]), k] : (raw[name] as string[]).filter((x) => x !== k))
                        }
                      />
                      {v.label}
                    </label>
                  ))}
                </div>
                {err ? (
                  <p role="alert" className="text-xs font-medium text-red-800 dark:text-red-300">
                    {err}
                  </p>
                ) : null}
              </fieldset>
            ) : (
              <Field label={a.question ?? a.label} htmlFor={id} hint={a.help} error={err}>
                {a.type === "integer" ? (
                  <TextInput id={id} type="number" min={a.min} max={a.max} value={raw[name] as string} onChange={(e) => set(e.target.value)} />
                ) : (
                  <SelectInput id={id} value={raw[name] as string} onChange={(e) => set(e.target.value)}>
                    <option value="">Not answered</option>
                    {a.type === "bool" ? (
                      <>
                        <option value="true">Yes</option>
                        <option value="false">No</option>
                      </>
                    ) : (
                      Object.entries(values).map(([k, v]) => (
                        <option key={k} value={k}>
                          {v.label}
                        </option>
                      ))
                    )}
                  </SelectInput>
                )}
              </Field>
            )}
            {stored ? (
              <div id={`${id}-meta`} className="mt-2 flex flex-wrap items-center gap-2 text-xs text-muted-foreground">
                <ProvenanceBadge source={stored.source} sourceRef={stored.source_ref} at={stored.set_at} />
                <AgeBadge
                  days={age?.age_days ?? Math.max(0, Math.floor((now - Date.parse(stored.confirmed_at ?? stored.set_at)) / 86_400_000))}
                  stale={age?.stale}
                />
                <span>Set {formatDate(stored.set_at)}</span>
                {stored.confirmed_at ? <span>Confirmed {formatDate(stored.confirmed_at)}</span> : null}
                {onConfirm ? (
                  <Button type="button" variant="outline" className="h-7 px-2 text-xs" onClick={() => onConfirm(name)}>
                    Confirm still true
                  </Button>
                ) : null}
              </div>
            ) : null}
          </div>
        );
      })}
      <Button type="submit" disabled={pending}>
        {pending ? "Saving..." : submitLabel}
      </Button>
      <span className="ml-3 text-xs text-muted-foreground">{plural(attrs.length, "question")}</span>
    </form>
  );
}
