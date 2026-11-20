import { api, ApiError, setCsrfToken } from "@/lib/api/client";
import { problemText } from "@/lib/problem";
import { formatDate } from "@/lib/format";

afterEach(() => setCsrfToken(null));

test("state-changing requests carry the CSRF token, reads do not, cookies are same-origin", async () => {
  const seen: { method?: string; headers: Record<string, string>; credentials?: string }[] = [];
  globalThis.fetch = (async (_u: RequestInfo | URL, init?: RequestInit) => {
    seen.push({ method: init?.method, headers: init?.headers as Record<string, string>, credentials: init?.credentials });
    return new Response("{}", { status: 200 });
  }) as typeof fetch;
  setCsrfToken("tok");
  await api.get("/api/v1/session");
  await api.post("/api/v1/assets", { body: { type: "agent", name: "x" } });
  expect(seen[0]!.headers["X-CSRF-Token"]).toBeUndefined();
  expect(seen[1]!.headers["X-CSRF-Token"]).toBe("tok");
  expect(seen[1]!.credentials).toBe("same-origin");
});

test("Problem Details become a typed error", async () => {
  globalThis.fetch = (async () =>
    new Response(JSON.stringify({ code: "evidence_required", title: "Evidence required", status: 409, type: "t", errors: [{ field: "a", code: "c", message: "m" }] }), {
      status: 409,
      headers: { "Content-Type": "application/problem+json" },
    })) as typeof fetch;
  const e = await api.get("/api/v1/session").catch((x: unknown) => x);
  expect(e).toBeInstanceOf(ApiError);
  expect((e as ApiError).code).toBe("evidence_required");
  expect((e as ApiError).errors).toHaveLength(1);
  expect(problemText(e)).toContain("Add evidence first");
});

test("path parameters are encoded and dates use Intl", async () => {
  let url = "";
  globalThis.fetch = (async (u: RequestInfo | URL) => {
    url = String(u);
    return new Response("{}", { status: 200 });
  }) as typeof fetch;
  await api.get("/api/v1/assets/{id}/links", { params: { id: "a/b" }, query: { direction: "incoming" } });
  expect(url).toBe("/api/v1/assets/a%2Fb/links?direction=incoming");
  expect(formatDate("2026-11-19")).toMatch(/2026/);
});
