// Accessible table and ranked list.
// DataTable<T> props:
//   caption      string, visually hidden table caption (required, names the table for screen readers)
//   columns      { key, header, cell(row), className?, numeric? }[]
//   rows         T[]
//   rowKey       (row) => string
//   footer?      ReactNode shown under the table (for example a "Load more" button)
// RankedList<T> props:
//   items        T[] already in rank order
//   render       (item, rank) => ReactNode, rank starts at 1
//   itemKey      (item) => string
//   label        accessible name of the list
import type { ReactNode } from "react";
import { cn } from "@/lib/utils";

export interface Column<T> {
  key: string;
  header: ReactNode;
  cell: (row: T) => ReactNode;
  className?: string;
  numeric?: boolean;
}

export function DataTable<T>({
  caption,
  columns,
  rows,
  rowKey,
  footer,
}: {
  caption: string;
  columns: Column<T>[];
  rows: T[];
  rowKey: (row: T) => string;
  footer?: ReactNode;
}) {
  return (
    <div>
      <div className="overflow-x-auto rounded-md border border-border">
        <table className="w-full min-w-max border-collapse text-sm">
          <caption className="sr-only">{caption}</caption>
          <thead className="bg-muted text-left">
            <tr>
              {columns.map((c) => (
                <th key={c.key} scope="col" className={cn("px-3 py-2 font-medium", c.numeric && "text-right", c.className)}>
                  {c.header}
                </th>
              ))}
            </tr>
          </thead>
          <tbody>
            {rows.map((r) => (
              <tr key={rowKey(r)} className="border-t border-border align-top">
                {columns.map((c) => (
                  <td key={c.key} className={cn("px-3 py-2", c.numeric && "text-right tabular-nums", c.className)}>
                    {c.cell(r)}
                  </td>
                ))}
              </tr>
            ))}
          </tbody>
        </table>
      </div>
      {footer ? <div className="mt-2">{footer}</div> : null}
    </div>
  );
}

export function RankedList<T>({
  items,
  render,
  itemKey,
  label,
}: {
  items: T[];
  render: (item: T, rank: number) => ReactNode;
  itemKey: (item: T) => string;
  label: string;
}) {
  return (
    <ol aria-label={label} className="divide-y divide-border rounded-md border border-border">
      {items.map((it, i) => (
        <li key={itemKey(it)} className="flex items-start gap-3 px-3 py-2">
          <span className="mt-0.5 w-6 shrink-0 text-right text-sm font-semibold tabular-nums text-muted-foreground" aria-hidden="true">
            {i + 1}
          </span>
          <div className="min-w-0 flex-1">{render(it, i + 1)}</div>
        </li>
      ))}
    </ol>
  );
}
