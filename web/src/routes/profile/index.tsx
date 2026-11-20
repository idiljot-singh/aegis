import { createRoute, useParams } from "@tanstack/react-router";
import type { RouteFactory } from "@/lib/routes";
import { ThreatProfile } from "./Profile";
import { ProfileHistory, ProfilePicker } from "./Pages";

const useAssetId = () => (useParams({ strict: false }) as { assetId: string }).assetId;

function ProfileRoute() {
  return <ThreatProfile assetId={useAssetId()} />;
}
function HistoryRoute() {
  return <ProfileHistory assetId={useAssetId()} />;
}

export const routes: RouteFactory = (root) => [
  createRoute({ getParentRoute: () => root, path: "/profile", component: ProfilePicker }),
  createRoute({ getParentRoute: () => root, path: "/profile/$assetId", component: ProfileRoute }),
  createRoute({ getParentRoute: () => root, path: "/profile/$assetId/history", component: HistoryRoute }),
];
