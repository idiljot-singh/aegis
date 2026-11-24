import { createRootRoute, createRoute, createRouter } from "@tanstack/react-router";
import { Shell } from "@/components/Shell";
import { routes as auth } from "@/routes/auth";
import { routes as dashboard } from "@/routes/dashboard";
import { routes as inventory } from "@/routes/inventory";
import { routes as profile } from "@/routes/profile";
import { routes as atlas } from "@/routes/atlas";
import { routes as settings } from "@/routes/settings";
import { routes as controls } from "@/routes/controls";
import { routes as risk } from "@/routes/risk";
import { routes as heatmap } from "@/routes/heatmap";
import { routes as trends } from "@/routes/trends";
import { routes as frameworks } from "@/routes/frameworks";
import { routes as reports } from "@/routes/reports";
import { routes as imports } from "@/routes/imports";

const rootRoute = createRootRoute({ component: Shell, notFoundComponent: NotFound });

function NotFound() {
  return (
    <div>
      <h1 className="text-2xl font-semibold">Not found</h1>
      <p className="mt-2 text-muted-foreground">There is nothing at this address.</p>
    </div>
  );
}

// Each area (F1 and F2) owns routes/<area>/index.ts and exports a route factory.
const factories = [auth, dashboard, inventory, profile, atlas, settings, controls, risk, heatmap, trends, frameworks, reports, imports];
const children = factories.flatMap((f) => f(rootRoute));
void createRoute;

export const routeTree = rootRoute.addChildren(children);

export function makeRouter(history?: Parameters<typeof createRouter>[0]["history"]) {
  return createRouter({ routeTree, history });
}

declare module "@tanstack/react-router" {
  interface Register {
    router: ReturnType<typeof makeRouter>;
  }
}
