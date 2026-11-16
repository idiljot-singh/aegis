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
```

- API base URL: `VITE_API_BASE_URL` (see `.env.example`), read in `src/lib/api.ts`, where the generated OpenAPI client will be plugged in.
- CSP: set in `index.html` (`default-src 'none'`, self-only scripts, styles, fonts, images, connections). If the API lives on another origin, add it to `connect-src`. No inline scripts or styles, no CDN assets; the pre-paint theme script is `public/theme-init.js`.
- Navigation and placeholder pages come from `src/nav.ts`.
