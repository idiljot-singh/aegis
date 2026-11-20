import { createRoute, Link, Outlet } from "@tanstack/react-router";
import type { RouteFactory } from "@/lib/routes";
import { usePermitted } from "@/lib/session";
import { PageHeader } from "@/components/common";
import { TenantSettings } from "./Tenant";
import { Members } from "./Members";
import { AuditLog } from "./AuditLog";

const tabs = [
  { to: "/settings", label: "Organisation", perm: "tenant:configure" },
  { to: "/settings/members", label: "Members", perm: "members:manage" },
  { to: "/settings/audit-log", label: "Audit log", perm: "audit:read" },
];

function Tab({ to, label, perm }: (typeof tabs)[number]) {
  const ok = usePermitted(perm);
  if (!ok) return null;
  return (
    <li>
      <Link
        to={to}
        activeOptions={{ exact: true }}
        className="block rounded-md px-3 py-1.5 text-sm hover:bg-accent focus-visible:outline-2 focus-visible:outline-ring"
        activeProps={{ className: "bg-accent font-medium", "aria-current": "page" }}
      >
        {label}
      </Link>
    </li>
  );
}

function SettingsLayout() {
  return (
    <div>
      <PageHeader title="Settings" />
      <nav aria-label="Settings" className="mb-4">
        <ul className="flex flex-wrap gap-1">
          {tabs.map((t) => (
            <Tab key={t.to} {...t} />
          ))}
        </ul>
      </nav>
      <Outlet />
    </div>
  );
}

function Guard({ perm, children }: { perm: string; children: React.ReactNode }) {
  return usePermitted(perm) ? <>{children}</> : <p className="text-sm">You need a different role to see this page.</p>;
}

export const routes: RouteFactory = (root) => {
  const layout = createRoute({ getParentRoute: () => root, path: "/settings", component: SettingsLayout });
  return [
    layout.addChildren([
      createRoute({ getParentRoute: () => layout, path: "/", component: () => <Guard perm="tenant:configure"><TenantSettings /></Guard> }),
      createRoute({ getParentRoute: () => layout, path: "/members", component: () => <Guard perm="members:manage"><Members /></Guard> }),
      createRoute({ getParentRoute: () => layout, path: "/audit-log", component: () => <Guard perm="audit:read"><AuditLog /></Guard> }),
    ]),
  ];
};
