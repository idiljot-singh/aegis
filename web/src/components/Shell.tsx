import { useEffect, useState } from "react";
import { Link, Outlet, useRouterState } from "@tanstack/react-router";
import { Menu, Moon, Shield, Sun } from "lucide-react";
import { Button } from "@/components/ui/button";
import { NAV } from "@/nav";
import { cn } from "@/lib/utils";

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

export function Shell() {
  const { dark, toggle } = useTheme();
  const [open, setOpen] = useState(false);
  const pathname = useRouterState({ select: (s) => s.location.pathname });
  const current = NAV.find((n) => n.path === pathname);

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
            {NAV.map(({ path, title, icon: Icon }) => (
              <li key={path}>
                <Link
                  to={path}
                  onClick={() => setOpen(false)}
                  activeOptions={{ exact: true }}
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
          <div className="ml-auto">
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
          <Outlet />
        </main>
      </div>
    </div>
  );
}
