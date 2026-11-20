// Hand-written SVG chart primitives (no chart library). Every chart has a table alternative.
// LineChart props:
//   title        string, accessible name
//   x            string[]  labels, one per point (also used in the table alternative)
//   series       { name, values: (number|null)[], dashed? }[]   null breaks the line (no data)
//   breaks?      number[]  x indexes where a vertical marker is drawn (for example scoring_changed)
//   yMax?        number    fixed top of the scale; default is the largest value
//   height?      number    default 180
//   Renders the SVG plus a <details> "Show as table".
// StackedBar props:
//   title        string
//   segments     { label, value, className }[]   className is a Tailwind fill/bg class (for example "bg-red-600")
//   Renders a one-row bar with a text legend that carries the numbers.
// Sparkline props:
//   values       number[], title string
import { cn } from "@/lib/utils";

const COLOURS = ["#1d4ed8", "#b91c1c", "#15803d", "#a16207", "#7e22ce"];

export interface Series {
  name: string;
  values: (number | null)[];
  dashed?: boolean;
}

export function LineChart({
  title,
  x,
  series,
  breaks = [],
  yMax,
  height = 180,
}: {
  title: string;
  x: string[];
  series: Series[];
  breaks?: number[];
  yMax?: number;
  height?: number;
}) {
  const W = 600;
  const pad = { l: 40, r: 10, t: 10, b: 24 };
  const all = series.flatMap((s) => s.values.filter((v): v is number => v !== null));
  const top = yMax ?? Math.max(1, ...all);
  const px = (i: number) => pad.l + (x.length <= 1 ? (W - pad.l - pad.r) / 2 : (i * (W - pad.l - pad.r)) / (x.length - 1));
  const py = (v: number) => pad.t + (1 - v / top) * (height - pad.t - pad.b);
  const ticks = [0, 0.5, 1].map((f) => Math.round(top * f));
  return (
    <figure className="w-full">
      <svg viewBox={`0 0 ${W} ${height}`} role="img" aria-label={title} className="h-auto w-full text-foreground">
        {ticks.map((t) => (
          <g key={t}>
            <line x1={pad.l} x2={W - pad.r} y1={py(t)} y2={py(t)} stroke="currentColor" strokeOpacity="0.15" />
            <text x={pad.l - 6} y={py(t) + 4} textAnchor="end" fontSize="11" fill="currentColor">
              {t}
            </text>
          </g>
        ))}
        {breaks.map((i) => (
          <line key={i} x1={px(i)} x2={px(i)} y1={pad.t} y2={height - pad.b} stroke="currentColor" strokeDasharray="3 3" strokeOpacity="0.6" />
        ))}
        {series.map((s, si) => {
          const colour = COLOURS[si % COLOURS.length];
          // a null value splits the line into separate segments
          const segs: string[] = [];
          let cur = "";
          s.values.forEach((v, i) => {
            if (v === null) {
              if (cur) segs.push(cur);
              cur = "";
            } else cur += `${cur ? "L" : "M"}${px(i)},${py(v)}`;
          });
          if (cur) segs.push(cur);
          return (
            <g key={s.name}>
              {segs.map((d) => (
                <path key={d} d={d} fill="none" stroke={colour} strokeWidth="2" strokeDasharray={s.dashed ? "5 4" : undefined} />
              ))}
              {s.values.map((v, i) =>
                v === null ? null : <circle key={i} cx={px(i)} cy={py(v)} r="3" fill={colour} />,
              )}
            </g>
          );
        })}
        {x.length > 0 ? (
          <>
            <text x={px(0)} y={height - 6} fontSize="11" fill="currentColor" textAnchor="start">
              {x[0]}
            </text>
            {x.length > 1 ? (
              <text x={px(x.length - 1)} y={height - 6} fontSize="11" fill="currentColor" textAnchor="end">
                {x[x.length - 1]}
              </text>
            ) : null}
          </>
        ) : null}
      </svg>
      <ul className="mt-1 flex flex-wrap gap-3 text-xs">
        {series.map((s, si) => (
          <li key={s.name} className="flex items-center gap-1">
            <span aria-hidden="true" className="inline-block h-0.5 w-4" style={{ background: COLOURS[si % COLOURS.length] }} />
            {s.name}
          </li>
        ))}
      </ul>
      <details className="mt-2 text-sm">
        <summary className="cursor-pointer">Show as table</summary>
        <div className="mt-2 overflow-x-auto">
          <table className="min-w-max border-collapse text-xs">
            <caption className="sr-only">{title}</caption>
            <thead>
              <tr>
                <th scope="col" className="px-2 py-1 text-left">
                  Date
                </th>
                {series.map((s) => (
                  <th key={s.name} scope="col" className="px-2 py-1 text-right">
                    {s.name}
                  </th>
                ))}
              </tr>
            </thead>
            <tbody>
              {x.map((label, i) => (
                <tr key={`${label}-${i}`} className="border-t border-border">
                  <th scope="row" className="px-2 py-1 text-left font-normal">
                    {label}
                  </th>
                  {series.map((s) => (
                    <td key={s.name} className="px-2 py-1 text-right tabular-nums">
                      {s.values[i] ?? "n/a"}
                    </td>
                  ))}
                </tr>
              ))}
            </tbody>
          </table>
        </div>
      </details>
    </figure>
  );
}

export function StackedBar({
  title,
  segments,
}: {
  title: string;
  segments: { label: string; value: number; className: string }[];
}) {
  const total = segments.reduce((a, s) => a + s.value, 0);
  return (
    <div>
      <div role="img" aria-label={`${title}: ${segments.map((s) => `${s.label} ${s.value}`).join(", ")}`} className="flex h-4 w-full overflow-hidden rounded bg-muted">
        {total > 0
          ? segments.map((s) =>
              s.value > 0 ? <div key={s.label} className={cn("h-full", s.className)} style={{ width: `${(s.value / total) * 100}%` }} /> : null,
            )
          : null}
      </div>
      <ul className="mt-1 flex flex-wrap gap-x-4 gap-y-1 text-xs">
        {segments.map((s) => (
          <li key={s.label} className="flex items-center gap-1">
            <span aria-hidden="true" className={cn("inline-block size-2.5 rounded-sm", s.className)} />
            {s.label}: <span className="font-semibold tabular-nums">{s.value}</span>
          </li>
        ))}
      </ul>
    </div>
  );
}

export function Sparkline({ values, title }: { values: number[]; title: string }) {
  const W = 100;
  const H = 24;
  const max = Math.max(1, ...values);
  const d = values.map((v, i) => `${i ? "L" : "M"}${values.length <= 1 ? W / 2 : (i * W) / (values.length - 1)},${H - (v / max) * (H - 2) - 1}`).join("");
  return (
    <svg viewBox={`0 0 ${W} ${H}`} role="img" aria-label={`${title}: ${values.join(", ")}`} className="h-6 w-24 text-primary">
      <path d={d} fill="none" stroke="currentColor" strokeWidth="1.5" />
    </svg>
  );
}
