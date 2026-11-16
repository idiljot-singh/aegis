import type { NavItem } from "@/nav";

export function Placeholder({ item }: { item: NavItem }) {
  return (
    <div className="max-w-2xl">
      <h1 className="text-2xl font-semibold tracking-tight">{item.title}</h1>
      <p className="mt-2 text-muted-foreground">{item.blurb}</p>
    </div>
  );
}
