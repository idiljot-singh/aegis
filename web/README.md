# AEGIS web

React + Vite + TypeScript (strict), Tailwind CSS v4, shadcn/ui-style components, TanStack Router and Query. Builds to static files in `dist/`; no Node server in production.

```
npm install        # install (exact versions, lockfile committed)
npm run dev        # dev server (CSP meta tag is stripped in dev only)
npm test           # Vitest, single run
npm run lint       # ESLint
npm run typecheck  # tsc
npm run build      # typecheck + production build to dist/
npm run format     # Prettier
npm run gen:api    # regenerate src/lib/api/schema.d.ts
npm run e2e        # Playwright exit test (needs the development stack, see the header of e2e/phase2-exit.spec.ts)
```

- API: same origin (ADR 0020). Code calls relative `/api/v1/...` through `src/lib/api/client.ts`; `npm run dev` proxies `/api` to `http://localhost:8080`. Types come from `docs/api/openapi.json`: run `npm run gen:api` after it changes and commit `src/lib/api/schema.d.ts`.
- CSP: set in `index.html` (`default-src 'none'`, self-only scripts, styles, fonts, images, connections). No inline scripts or styles, no CDN assets; the pre-paint theme script is `public/theme-init.js`.
- Navigation comes from `src/nav.ts` (phase 3 to 8 sections are added back with their phase). Each area has `src/routes/<area>/index.ts` exporting a route factory; `src/router.tsx` collects them.
