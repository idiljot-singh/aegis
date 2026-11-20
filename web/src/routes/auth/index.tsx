import { createRoute, useSearch } from "@tanstack/react-router";
import { useMutation, useQuery } from "@tanstack/react-query";
import { Shield } from "lucide-react";
import type { RouteFactory } from "@/lib/routes";
import { api, ApiError } from "@/lib/api/client";
import { Button } from "@/components/ui/button";
import { EmptyState, Loading, ProblemMessage } from "@/components/common";

const ERRORS: Record<string, string> = {
  expired: "Your sign-in took too long. Please try again.",
  invalid: "The sign-in could not be checked. Please try again.",
  idp: "The identity provider reported a problem. Please try again or ask your administrator.",
  no_access: "Your account has no access to any organisation here. Ask an administrator to invite you.",
};

function Frame({ children }: { children: React.ReactNode }) {
  return (
    <main id="main" className="mx-auto mt-16 max-w-md px-4">
      <div className="mb-6 flex items-center gap-2">
        <Shield className="size-6 text-primary" aria-hidden="true" />
        <span className="text-xl font-semibold tracking-wide">AEGIS</span>
      </div>
      {children}
    </main>
  );
}

export function SignInPage({ error }: { error?: string }) {
  return (
    <Frame>
      <h1 className="text-2xl font-semibold">Sign in</h1>
      <p className="mt-2 text-sm text-muted-foreground">Use your organisation's identity provider.</p>
      {error ? (
        <p role="alert" className="mt-4 rounded-md border border-red-700/40 bg-red-100 px-3 py-2 text-sm text-red-950 dark:bg-red-950 dark:text-red-100">
          {ERRORS[error] ?? "Sign-in failed. Please try again."}
        </p>
      ) : null}
      <Button asChild className="mt-4">
        {/* a real navigation: the API redirects to the identity provider */}
        <a href="/api/v1/auth/login">Sign in</a>
      </Button>
    </Frame>
  );
}

export function ChooseTenantPage() {
  const tenants = useQuery({ queryKey: ["auth-tenants"], queryFn: () => api.get("/api/v1/auth/tenants"), retry: false });
  const select = useMutation({
    mutationFn: (tenant_id: string) => api.post("/api/v1/auth/select-tenant", { body: { tenant_id } }),
    onSuccess: (r) => window.location.assign(r.redirect_to),
  });
  const expired = tenants.error instanceof ApiError && tenants.error.status === 401;
  return (
    <Frame>
      <h1 className="text-2xl font-semibold">Choose an organisation</h1>
      {tenants.isLoading ? <Loading /> : null}
      {expired ? (
        <p className="mt-3 text-sm">
          Your sign-in has ended. <a className="underline" href="/sign-in">Sign in again</a>.
        </p>
      ) : tenants.error ? (
        <ProblemMessage error={tenants.error} />
      ) : null}
      {tenants.data && tenants.data.items.length === 0 ? <EmptyState title="No organisations" /> : null}
      <ul className="mt-4 space-y-2">
        {tenants.data?.items.map((t) => (
          <li key={t.tenant_id}>
            <Button variant="outline" className="h-auto w-full justify-between py-3" disabled={select.isPending} onClick={() => select.mutate(t.tenant_id)}>
              <span>{t.tenant_name}</span>
              <span className="text-xs text-muted-foreground">{t.role.replace(/_/g, " ")}</span>
            </Button>
          </li>
        ))}
      </ul>
      {select.error ? <div className="mt-3"><ProblemMessage error={select.error} /></div> : null}
    </Frame>
  );
}

export const routes: RouteFactory = (root) => [
  createRoute({
    getParentRoute: () => root,
    path: "/sign-in",
    validateSearch: (s: Record<string, unknown>) => ({ error: typeof s.error === "string" ? s.error : undefined }),
    component: function SignIn() {
      const { error } = useSearch({ strict: false }) as { error?: string };
      return <SignInPage error={error} />;
    },
  }),
  createRoute({ getParentRoute: () => root, path: "/choose-tenant", component: ChooseTenantPage }),
];

