import { createRoute, useSearch } from "@tanstack/react-router";
import type { RouteFactory } from "@/lib/routes";
import { RiskNew, RiskRegister } from "./Register";

const str = (v: unknown) => (typeof v === "string" && v ? v : undefined);

function NewRoute() {
  const s = useSearch({ strict: false }) as { asset?: string; technique?: string };
  return <RiskNew asset={s.asset} technique={s.technique} />;
}

export const routes: RouteFactory = (root) => [
  createRoute({ getParentRoute: () => root, path: "/risk", component: RiskRegister }),
  createRoute({
    getParentRoute: () => root,
    path: "/risk/new",
    validateSearch: (s: Record<string, unknown>) => ({ asset: str(s.asset), technique: str(s.technique) }),
    component: NewRoute,
  }),
];
