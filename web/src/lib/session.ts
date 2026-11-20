import { useQuery } from "@tanstack/react-query";
import { api, setCsrfToken } from "@/lib/api/client";

/** GET /session. Also hands the CSRF token to the API client. 401 means signed out. */
export const sessionQuery = {
  queryKey: ["session"],
  queryFn: async () => {
    const s = await api.get("/api/v1/session");
    setCsrfToken(s.csrf_token ?? null);
    return s;
  },
  retry: false,
  staleTime: 5 * 60_000,
} as const;

export const useSession = () => useQuery(sessionQuery);

/** True when the signed-in user holds the permission. The front end has no copy of the role table (ADR 0005). */
export function usePermitted(perm: string | string[]): boolean {
  const { data } = useSession();
  const need = Array.isArray(perm) ? perm : [perm];
  return !!data && need.some((p) => data.permissions.includes(p));
}
