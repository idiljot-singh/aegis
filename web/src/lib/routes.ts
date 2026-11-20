import type { AnyRoute } from "@tanstack/react-router";

/** Every area exports `routes: RouteFactory` from `routes/<area>/index.ts`; router.tsx collects them. */
export type RouteFactory = (root: AnyRoute) => AnyRoute[];
