import { createRootRoute, createRoute, createRouter } from "@tanstack/react-router";
import { Shell } from "@/components/Shell";
import { Placeholder } from "@/routes/Placeholder";
import { NAV } from "@/nav";

const rootRoute = createRootRoute({ component: Shell });

const routes = NAV.map((item) =>
  createRoute({
    getParentRoute: () => rootRoute,
    path: item.path,
    component: () => <Placeholder item={item} />,
  }),
);

export const routeTree = rootRoute.addChildren(routes);

export function makeRouter(history?: Parameters<typeof createRouter>[0]["history"]) {
  return createRouter({ routeTree, history });
}

declare module "@tanstack/react-router" {
  interface Register {
    router: ReturnType<typeof makeRouter>;
  }
}
