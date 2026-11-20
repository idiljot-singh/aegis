import { createRoute, useParams } from "@tanstack/react-router";
import type { RouteFactory } from "@/lib/routes";
import { ControlsList } from "./List";
import { ControlDetail } from "./Detail";

function DetailRoute() {
  return <ControlDetail controlId={(useParams({ strict: false }) as { controlId: string }).controlId} />;
}

export const routes: RouteFactory = (root) => [
  createRoute({ getParentRoute: () => root, path: "/controls", component: ControlsList }),
  createRoute({ getParentRoute: () => root, path: "/controls/$controlId", component: DetailRoute }),
];
