import { useInfiniteQuery, type QueryKey } from "@tanstack/react-query";

interface PageShape<T> {
  items: T[];
  next_cursor?: string | null;
}

/**
 * Cursor-paged list (ADR 0010). `fetchPage(cursor)` returns one page.
 * Returns { items, hasMore, loadMore, isLoading, isFetchingMore, error, refetch }.
 */
export function usePaged<T>(key: QueryKey, fetchPage: (cursor: string | undefined) => Promise<PageShape<T>>) {
  const q = useInfiniteQuery({
    queryKey: key,
    queryFn: ({ pageParam }) => fetchPage(pageParam),
    initialPageParam: undefined as string | undefined,
    getNextPageParam: (last) => last.next_cursor ?? undefined,
  });
  return {
    items: q.data?.pages.flatMap((p) => p.items) ?? [],
    hasMore: !!q.hasNextPage,
    loadMore: () => void q.fetchNextPage(),
    isLoading: q.isLoading,
    isFetchingMore: q.isFetchingNextPage,
    error: q.error,
    refetch: q.refetch,
  };
}
