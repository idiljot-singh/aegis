import {
  Boxes,
  ClipboardCheck,
  FileText,
  GraduationCap,
  Grid3x3,
  LayoutDashboard,
  Library,
  Newspaper,
  Plug,
  Settings,
  ShieldCheck,
  Target,
  Bot,
  type LucideIcon,
} from "lucide-react";

export interface NavItem {
  path: string;
  title: string;
  blurb: string;
  icon: LucideIcon;
}

export const NAV: NavItem[] = [
  {
    path: "/",
    title: "Dashboard",
    icon: LayoutDashboard,
    blurb: "Organisation-wide coverage, open gaps and recent change at a glance.",
  },
  {
    path: "/inventory",
    title: "Inventory",
    icon: Boxes,
    blurb: "The AI agents, models, tools and data sources you run, and how they connect.",
  },
  {
    path: "/threat-profile",
    title: "Threat Profile",
    icon: Target,
    blurb: "The ATLAS techniques that apply to each asset, with the rule that triggered each one.",
  },
  {
    path: "/controls",
    title: "Controls",
    icon: ClipboardCheck,
    blurb: "Mitigations per asset with owner, status, evidence and risk acceptances.",
  },
  {
    path: "/heatmap",
    title: "Heatmap",
    icon: Grid3x3,
    blurb: "Technique coverage per asset and across the organisation, with trends.",
  },
  {
    path: "/frameworks",
    title: "Frameworks",
    icon: Library,
    blurb: "Crosswalks from ATLAS to OWASP, NIST, ISO/IEC 42001 and the EU AI Act.",
  },
  {
    path: "/intelligence",
    title: "Intelligence",
    icon: Newspaper,
    blurb: "Threat intelligence matched to the techniques and assets that matter to you.",
  },
  {
    path: "/validation",
    title: "Validation",
    icon: ShieldCheck,
    blurb: "Configuration scans and red-team results that test whether controls hold.",
  },
  {
    path: "/training",
    title: "Training",
    icon: GraduationCap,
    blurb: "Awareness courses and quizzes for the people who build and run AI agents.",
  },
  {
    path: "/assistant",
    title: "Assistant",
    icon: Bot,
    blurb: "An optional assistant on your own connected model, grounded in your AEGIS data.",
  },
  {
    path: "/integrations",
    title: "Integrations",
    icon: Plug,
    blurb: "Ticketing, chat, SIEM and identity connections.",
  },
  {
    path: "/reports",
    title: "Reports",
    icon: FileText,
    blurb: "Exportable audit and coverage reports.",
  },
  {
    path: "/settings",
    title: "Settings",
    icon: Settings,
    blurb: "Users, roles, model connections and the audit log.",
  },
];
