import { createRoute, useParams } from "@tanstack/react-router";
import type { RouteFactory } from "@/lib/routes";
import { InventoryList } from "./List";
import { NewAsset } from "./NewAsset";
import { AssetEditor } from "./Editor";
import { RelationshipGraph } from "./Graph";

const useAssetId = () => (useParams({ strict: false }) as { assetId: string }).assetId;

function EditorRoute() {
  return <AssetEditor assetId={useAssetId()} />;
}
function GraphRoute() {
  return <RelationshipGraph assetId={useAssetId()} />;
}

export const routes: RouteFactory = (root) => [
  createRoute({ getParentRoute: () => root, path: "/inventory", component: InventoryList }),
  createRoute({ getParentRoute: () => root, path: "/inventory/new", component: NewAsset }),
  createRoute({ getParentRoute: () => root, path: "/inventory/$assetId", component: EditorRoute }),
  createRoute({ getParentRoute: () => root, path: "/inventory/$assetId/graph", component: GraphRoute }),
];
