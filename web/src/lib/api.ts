// Placeholder for the generated OpenAPI client (see docs/PLAN.md section 2).
// When the client is generated, configure it here and export it; no endpoints are defined yet.
export const API_BASE_URL: string = import.meta.env.VITE_API_BASE_URL ?? "/api";

export async function apiFetch(path: string, init?: RequestInit): Promise<Response> {
  const res = await fetch(`${API_BASE_URL}${path}`, { credentials: "same-origin", ...init });
  if (!res.ok) throw new Error(`API ${res.status} ${res.statusText}`);
  return res;
}
