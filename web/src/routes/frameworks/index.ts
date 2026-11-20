import type { RouteFactory } from "@/lib/routes";

// F2 owns this folder. Return createRoute({ getParentRoute: () => root, path: "/frameworks", ... }) entries.
export const routes: RouteFactory = () => [];
