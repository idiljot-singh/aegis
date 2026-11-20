import { render } from "@testing-library/react";
import { QueryClient, QueryClientProvider } from "@tanstack/react-query";
import { createMemoryHistory, RouterProvider } from "@tanstack/react-router";
import { makeRouter } from "@/router";
import { setCsrfToken } from "@/lib/api/client";

export const SESSION = {
  auth: "session",
  user: { id: "u1", email: "analyst@aegis.test", display_name: "Ann Analyst" },
  tenant: { id: "t1", name: "Acme" },
  role: "security_analyst",
  permissions: ["assessments:read", "assets:read", "assets:write", "assessments:run", "controls:read", "risk:request", "reports:export", "atlas:read"],
  csrf_token: "csrf-1",
  expires_at: "2030-01-01T00:00:00Z",
  edition: "self_hosted",
  rules: { id: "aegis-core", version: "1.0.0", bundle_sha256: "x", signed: true },
};

type Handler = unknown | ((url: URL, init?: RequestInit) => unknown);
export type Routes = Record<string, Handler>;

/** Fake fetch: keys are "METHOD /path" (no query). Unknown routes answer 404 Problem Details. */
export function mockApi(routes: Routes) {
  const calls: { method: string; url: URL; init?: RequestInit }[] = [];
  globalThis.fetch = (async (input: RequestInfo | URL, init?: RequestInit) => {
    const url = new URL(String(input), "http://localhost");
    const method = init?.method ?? "GET";
    calls.push({ method, url, init });
    const h = routes[`${method} ${url.pathname}`];
    if (h === undefined) {
      return new Response(JSON.stringify({ code: "not_found", title: "Not found", status: 404, type: "x" }), { status: 404, headers: { "Content-Type": "application/problem+json" } });
    }
    const body = typeof h === "function" ? (h as (u: URL, i?: RequestInit) => unknown)(url, init) : h;
    if (body instanceof Response) return body;
    return new Response(JSON.stringify(body), { status: 200, headers: { "Content-Type": "application/json" } });
  }) as typeof fetch;
  return calls;
}

export function renderApp(path: string, routes: Routes) {
  setCsrfToken(null);
  const calls = mockApi({ "GET /api/v1/session": SESSION, "GET /api/v1/vocabulary": VOCAB, ...routes });
  const client = new QueryClient({ defaultOptions: { queries: { retry: false } } });
  const router = makeRouter(createMemoryHistory({ initialEntries: [path] }));
  render(
    <QueryClientProvider client={client}>
      <RouterProvider router={router} />
    </QueryClientProvider>,
  );
  return calls;
}

export const VOCAB = {
  version: 1,
  asset_types: { agent: { label: "AI agent", description: "d" }, model: { label: "AI model", description: "d" } },
  links: [{ from: "agent", rel: "uses", to: ["model"] }],
  value_sets: { capability: { shell_exec: { label: "Run shell commands", description: "d" }, file_read: { label: "Read files", description: "d" } } },
  attributes: {
    internet_exposed: { type: "bool", applies_to: ["agent"], label: "Reachable", question: "Can it be reached from the internet?" },
    autonomy: { type: "enum", values: { supervised: { label: "Supervised", description: "d" }, autonomous: { label: "Autonomous", description: "d" } }, applies_to: ["agent"], label: "Autonomy", question: "How independent is it?" },
    capabilities: { type: "set", values: "capability", applies_to: ["agent"], label: "Capabilities", question: "What can it do?" },
    effective_capabilities: { type: "set", values: "capability", applies_to: ["agent"], label: "Effective", derived: true },
  },
};
