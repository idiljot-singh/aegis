import { useEffect, useState } from "react";
import { Link, Navigate, Outlet, useRouterState } from "@tanstack/react-router";
import { LogOut, Menu, Moon, Shield, Sun } from "lucide-react";
import { Button } from "@/components/ui/button";
import { NAV } from "@/nav";
import { cn } from "@/lib/utils";
import { api } from "@/lib/api/client";
import { useSession } from "@/lib/session";
import { Loading, ProblemMessage } from "@/components/common";
import { ApiError } from "@/lib/api/client";

function useTheme() {
  const [dark, setDark] = useState(() => document.documentElement.classList.contains("dark"));
  const toggle = () => {
    const next = !dark;
    setDark(next);
    document.documentElement.classList.toggle("dark", next);
    try {
      localStorage.setItem("aegis-theme", next ? "dark" : "light");
    } catch {
      /* storage unavailable: theme still applies for this session */
    }
  };
  return { dark, toggle };
}

const PUBLIC = ["/sign-in", "/choose-tenant"];

export function Shell() {
  const pathname = useRouterState({ select: (s) => s.location.pathname });
  if (PUBLIC.includes(pathname)) return <Outlet />;
  return <SignedInShell pathname={pathname} />;
}

function SignedInShell({ pathname }: { pathname: string }) {
  const { dark, toggle } = useTheme();
  const session = useSession();
  const [open, setOpen] = useState(false);
  const perms = session.data?.permissions ?? [];
  const nav = NAV.filter((n) => !n.perm || (Array.isArray(n.perm) ? n.perm : [n.perm]).some((p) => perms.includes(p)));
  const current = NAV.find((n) => (n.path === "/" ? pathname === "/" : pathname.startsWith(n.path)));
  const signOut = async () => {
    try {
      const r = await api.post("/api/v1/auth/logout");
      window.location.assign(r.redirect_to);
    } catch {
      window.location.assign("/sign-in");
    }
  };

  useEffect(() => {
    if (current) document.title = `${current.title} | AEGIS`;
  }, [current]);

  return (
    <div className="min-h-screen md:flex">
      <a
        href="#main"
        className="sr-only focus:not-sr-only focus:fixed focus:left-2 focus:top-2 focus:z-50 focus:rounded-md focus:bg-primary focus:px-3 focus:py-2 focus:text-primary-foreground"
      >
        Skip to content
      </a>

      <aside
        className={cn(
          "w-full shrink-0 border-b border-border bg-sidebar md:sticky md:top-0 md:h-screen md:w-60 md:overflow-y-auto md:border-b-0 md:border-r",
          "md:block",
          open ? "block" : "hidden",
        )}
        id="sidebar"
      >
        <div className="hidden items-center gap-2 px-4 py-3 md:flex">
          <Shield className="size-5 text-primary" aria-hidden="true" />
          <span className="font-semibold tracking-wide">AEGIS</span>
        </div>
        <nav aria-label="Main">
          <ul className="space-y-0.5 p-2">
            {nav.map(({ path, title, icon: Icon }) => (
              <li key={path}>
                <Link
                  to={path}
                  onClick={() => setOpen(false)}
                  activeOptions={{ exact: path === "/" }}
                  className="flex items-center gap-2 rounded-md px-3 py-2 text-sm hover:bg-accent focus-visible:outline-2 focus-visible:outline-offset-[-2px] focus-visible:outline-ring"
                  activeProps={{ className: "bg-accent font-medium", "aria-current": "page" }}
                >
                  <Icon className="size-4" aria-hidden="true" />
                  {title}
                </Link>
              </li>
            ))}
          </ul>
        </nav>
      </aside>

      <div className="flex min-w-0 flex-1 flex-col">
        <header className="sticky top-0 z-10 flex h-12 items-center gap-2 border-b border-border bg-background px-3 md:px-6">
          <Button
            variant="ghost"
            size="icon"
            className="md:hidden"
            aria-label="Toggle navigation"
            aria-expanded={open}
            aria-controls="sidebar"
            onClick={() => setOpen((o) => !o)}
          >
            <Menu className="size-5" aria-hidden="true" />
          </Button>
          <span className="font-semibold tracking-wide md:hidden">AEGIS</span>
          <span className="hidden text-sm text-muted-foreground md:inline">
            AI Exploit, Governance &amp; Intelligence Shield
          </span>
          <div className="ml-auto flex items-center gap-1">
            {session.data ? (
              <span className="hidden text-sm text-muted-foreground sm:inline">
                {session.data.tenant.name} | {session.data.user.display_name}
              </span>
            ) : null}
            {session.data ? (
              <Button variant="ghost" size="icon" aria-label="Sign out" onClick={signOut}>
                <LogOut className="size-4" aria-hidden="true" />
              </Button>
            ) : null}
            <Button
              variant="ghost"
              size="icon"
              aria-label={dark ? "Switch to light theme" : "Switch to dark theme"}
              onClick={toggle}
            >
              {dark ? (
                <Sun className="size-4" aria-hidden="true" />
              ) : (
                <Moon className="size-4" aria-hidden="true" />
              )}
            </Button>
          </div>
        </header>
        <main id="main" tabIndex={-1} className="flex-1 p-4 md:p-6">
          {session.isLoading ? (
            <Loading label="Loading session" />
          ) : session.error instanceof ApiError && session.error.status === 401 ? (
            <Navigate to="/sign-in" />
          ) : session.error ? (
            <ProblemMessage error={session.error} />
          ) : (
            <Outlet />
          )}
        </main>
      </div>
    </div>
  );
}
