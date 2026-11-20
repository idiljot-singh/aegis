// Small typed fetch wrapper over the generated schema (handoff U5).
// - same-origin cookies, relative URLs (ADR 0020)
// - X-CSRF-Token on state-changing requests, taken from GET /session
// - Problem Details (RFC 9457) turned into ApiError
//
// Usage:
//   api.get("/api/v1/assets", { query: { limit: 50 } })       -> typed Page<AssetSummary>
//   api.get("/api/v1/assets/{id}", { params: { id } })
//   api.post("/api/v1/assets", { body })  api.patch(...)  api.del(...)
//   api.upload("/api/v1/controls/{id}/evidence/file", { params, form })   (FormData, no JSON)
import type { components, paths } from "./schema";

export type Schemas = components["schemas"];
type Method = "get" | "post" | "patch" | "delete";
type PathsWith<M extends Method> = {
  [P in keyof paths]: paths[P] extends Record<M, infer O> ? (O extends undefined ? never : P) : never;
}[keyof paths];
type Op<P extends keyof paths, M extends Method> = paths[P] extends Record<M, infer O> ? O : never;
type Json<R> = R extends { content: { "application/json": infer B } } ? B : never;
type Success<O> = O extends { responses: infer R }
  ? Json<R extends { 200: infer A } ? A : never> | Json<R extends { 201: infer B } ? B : never>
  : never;
type Q<O> = O extends { parameters: { query?: infer X } } ? NonNullable<X> : never;
type PP<O> = O extends { parameters: { path: infer X } } ? X : never;
type Body<O> = O extends { requestBody?: infer R }
  ? [NonNullable<R>] extends [never]
    ? never
    : NonNullable<R> extends { content: { "application/json": infer B } }
    ? B
    : never
  : never;
type Opts<O> = ([PP<O>] extends [never] ? { params?: undefined } : { params: PP<O> }) &
  ([Q<O>] extends [never] ? { query?: undefined } : { query?: Q<O> }) &
  ([Body<O>] extends [never] ? { body?: undefined } : { body: Body<O> });

export type FieldError = Schemas["FieldError"];

/** Problem Details turned into an error. Switch on `code`, never on the message. */
export class ApiError extends Error {
  status: number;
  code: string;
  title: string;
  detail: string | null;
  errors: FieldError[];
  requestId: string | null;
  retryAfter: number | null;
  constructor(status: number, problem: Partial<Schemas["Problem"]>, retryAfter: number | null = null) {
    super(problem.detail ?? problem.title ?? `HTTP ${status}`);
    this.name = "ApiError";
    this.status = status;
    this.code = problem.code ?? "unknown";
    this.title = problem.title ?? `HTTP ${status}`;
    this.detail = problem.detail ?? null;
    this.errors = problem.errors ?? [];
    this.requestId = problem.request_id ?? null;
    this.retryAfter = retryAfter;
  }
}

let csrf: string | null = null;
export const setCsrfToken = (t: string | null) => {
  csrf = t;
};

function fill(path: string, params?: Record<string, unknown>): string {
  return path.replace(/\{(\w+)\}/g, (_, k: string) => encodeURIComponent(String(params?.[k] ?? "")));
}

export function withQuery(url: string, query?: object): string {
  const sp = new URLSearchParams();
  for (const [k, v] of Object.entries(query ?? {})) {
    if (v !== undefined && v !== null && v !== "") sp.set(k, String(v));
  }
  const s = sp.toString();
  return s ? `${url}?${s}` : url;
}

async function send(method: string, url: string, body?: BodyInit, json = false): Promise<Response> {
  const headers: Record<string, string> = { Accept: "application/json" };
  if (json) headers["Content-Type"] = "application/json";
  if (method !== "GET" && csrf) headers["X-CSRF-Token"] = csrf;
  let res: Response;
  try {
    res = await fetch(url, { method, headers, body, credentials: "same-origin" });
  } catch {
    throw new ApiError(0, { code: "network", title: "Network error", detail: "Could not reach the server." });
  }
  if (!res.ok) {
    let problem: Partial<Schemas["Problem"]> = {};
    try {
      problem = (await res.json()) as Partial<Schemas["Problem"]>;
    } catch {
      /* not JSON (for example a proxy error) */
    }
    const ra = Number(res.headers.get("Retry-After"));
    throw new ApiError(res.status, problem, Number.isFinite(ra) && ra > 0 ? ra : null);
  }
  return res;
}

async function call<O>(
  method: string,
  path: string,
  o: { params?: unknown; query?: unknown; body?: unknown },
): Promise<Success<O>> {
  const url = withQuery(fill(path, o.params as Record<string, unknown>), o.query as object);
  const hasBody = o.body !== undefined;
  const res = await send(method, url, hasBody ? JSON.stringify(o.body) : undefined, hasBody);
  if (res.status === 204) return undefined as Success<O>;
  return (await res.json()) as Success<O>;
}

export const api = {
  get: <P extends PathsWith<"get">>(path: P, o?: Opts<Op<P, "get">>) =>
    call<Op<P, "get">>("GET", path, o ?? {}),
  post: <P extends PathsWith<"post">>(path: P, o?: Opts<Op<P, "post">>) =>
    call<Op<P, "post">>("POST", path, o ?? {}),
  patch: <P extends PathsWith<"patch">>(path: P, o?: Opts<Op<P, "patch">>) =>
    call<Op<P, "patch">>("PATCH", path, o ?? {}),
  del: <P extends PathsWith<"delete">>(path: P, o?: Opts<Op<P, "delete">>) =>
    call<Op<P, "delete">>("DELETE", path, o ?? {}),
  /** multipart upload; the browser sets the boundary */
  upload: async (path: string, o: { params?: Record<string, unknown>; form: FormData }) => {
    const res = await send("POST", fill(path, o.params), o.form);
    return (await res.json()) as Schemas["Evidence"];
  },
};

/** URL for a download: navigate to it or use <a href download>; never build files in the browser. */
export const downloadUrl = (path: string, query?: object) => withQuery(path, query);
