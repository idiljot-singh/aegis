import {
  Boxes,
  ClipboardCheck,
  FileText,
  Grid3x3,
  LayoutDashboard,
  LineChart,
  Library,
  Scale,
  Settings,
  Target,
  type LucideIcon,
} from "lucide-react";

export interface NavItem {
  path: string;
  title: string;
  icon: LucideIcon;
  /** Permission needed to see the entry (from GET /session; ADR 0005). Omitted: always shown. */
  perm?: string | string[];
}

// Phase 3 to 8 sections (Intelligence, Validation, Training, Assistant, Integrations) come back with their phase.
export const NAV: NavItem[] = [
  { path: "/", title: "Dashboard", icon: LayoutDashboard, perm: "assessments:read" },
  { path: "/inventory", title: "Inventory", icon: Boxes, perm: "assets:read" },
  { path: "/profile", title: "Threat Profile", icon: Target, perm: "assessments:read" },
  { path: "/controls", title: "Controls", icon: ClipboardCheck, perm: "controls:read" },
  { path: "/risk", title: "Risk exceptions", icon: Scale, perm: "controls:read" },
  { path: "/heatmap", title: "Heatmap", icon: Grid3x3, perm: "assessments:read" },
  { path: "/trends", title: "Trends", icon: LineChart, perm: "assessments:read" },
  { path: "/frameworks", title: "Frameworks", icon: Library, perm: "controls:read" },
  { path: "/reports", title: "Reports", icon: FileText, perm: "reports:export" },
  { path: "/settings", title: "Settings", icon: Settings, perm: ["tenant:configure", "members:manage", "audit:read"] },
];
