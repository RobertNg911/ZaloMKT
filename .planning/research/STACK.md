# Stack Research

**Domain:** Zalo OA Bulk Messaging Web Platform (Internal Tool)
**Researched:** 2026-05-28
**Confidence:** HIGH

## Executive Summary

For a single-team internal tool at <1K messages/day scale, the stack prioritizes **simplicity, maintainability, and rapid development** over raw performance or horizontal scalability. The recommended stack uses Node.js/TypeScript with Fastify (backend), SQLite via better-sqlite3 (database), Drizzle ORM (data access), and React 19 + Vite + shadcn/ui (frontend). This combination eliminates infrastructure overhead (no database server, no Redis, no message broker) while providing a professional-grade admin interface.

## Recommended Stack

### Core Technologies

| Technology | Version | Purpose | Why Recommended |
|------------|---------|---------|-----------------|
| **Node.js** | 22 LTS | Runtime | Current LTS (Oct 2025). Built-in SQLite support (`node:sqlite` — experimental) if needed. Stable, widely supported, works seamlessly with all ecosystem tools. |
| **TypeScript** | 5.7+ | Language | Non-negotiable for a new Node.js project in 2026. Type safety catches API integration errors (Zalo API payloads) before runtime. Use `strict: true` in tsconfig. |
| **Fastify** | 5.x | HTTP Framework | Fastify is the best choice for a new Node.js API in 2026: native TypeScript support, schema validation via JSON Schema (catches shape errors on Zalo API payloads at runtime), plugin ecosystem (`@fastify/rate-limit`, `@fastify/cors`, `@fastify/swagger`), and 2-3x faster throughput than Express. Express (v5) is in maintenance mode. Hono is excellent but its edge-runtime strengths are irrelevant here (this is a single-server internal tool). |
| **SQLite** | 3.x | Database | Perfect fit: single-server, single-OA, <1K msg/day. Zero configuration (no database server), single-file backup, no Docker/Infra needed. SQLite handles this workload easily — the performance debate with PostgreSQL only matters at 100x this scale. |
| **better-sqlite3** | 11.x | SQLite Driver | Fastest Node.js SQLite driver (synchronous API, C++ native bindings). Synchronous API is a feature here — no callback complexity, simpler code, faster than async drivers for SQLite (which has file-level locking anyway). Avoid `sqlite3` (the callback-based driver) — it's slower and requires more boilerplate. |
| **Drizzle ORM** | 0.40+ | ORM / Query Builder | TypeScript-native schemas (no `.prisma` DSL), zero code generation step, SQL-like API that maps 1:1 to generated SQL, ~57KB bundle vs Prisma's ~1.6MB. Excellent SQLite support with `drizzle-orm/better-sqlite3` driver. Drizzle Kit handles migrations via `drizzle-kit push` and `drizzle-kit generate`. Avoid Prisma for SQLite — its abstraction overhead isn't justified for this schema complexity. |
| **React** | 19.x | Frontend Library | Current stable. The app needs interactive dashboard, campaign management, contact list CRUD — all well-served by React's component model. |
| **Vite** | 6.x | Build Tool | Industry standard for React SPAs in 2026. Fast HMR, zero-config TypeScript support, optimal production bundling. |
| **shadcn/ui** | latest | UI Components | Dominant component library paradigm for new React projects in 2026. Copy-paste model means you **own the code** — no npm dependency lock-in, full customization. Built on Radix UI primitives (accessibility). Includes production-ready table, dialog, form, dropdown, and chart components. Pairs with Tailwind CSS v4. |
| **Tailwind CSS** | 4.x | Styling | Paired with shadcn/ui. v4 uses CSS-first configuration (no `tailwind.config.js` needed). Utility-first approach makes custom admin layouts fast. |
| **TanStack Query** | 5.x | Server State Management | Automatic caching, background refetching, optimistic updates for campaign send status, dashboard metrics. Eliminates manual `useEffect` + `useState` data fetching boilerplate. v5 is stable and mature. |
| **React Router** | 7.x | Routing | Standard SPA routing for React. All routes are behind auth (login page + dashboard pages). Don't need TanStack Router's type-safe routing for an internal tool. |
| **Recharts** | 2.x | Charts | Most popular React charting library. Lightweight, composable, works with Tailwind/shadcn/ui. Use for dashboard delivery rate charts, campaign performance widgets. |

### Supporting Libraries

| Library | Version | Purpose | When to Use |
|---------|---------|---------|-------------|
| **multer** | 1.4.x | File Upload Handling | Every CSV/Excel import. Handles multipart/form-data parsing, file storage to disk buffer. Standard for Node.js file uploads since 2015 — battle-tested, zero surprises. |
| **csv-parse** | 6.x | CSV Parsing | Importing phone number lists from CSV. Streaming parser (via Node.js `stream.Transform`), handles quotes/escapes/encodings correctly, no dependencies. Use the sync API for small files (<10K rows), streaming for larger imports. |
| **ExcelJS** | 4.x | Excel (.xlsx) Parsing | Importing phone number lists from Excel files. Handles all .xlsx edge cases: merged cells, date serial numbers, formulas, multi-sheet workbooks. More complete than `xlsx` (SheetJS) for read+write operations. |
| **@fastify/cors** | 10.x | CORS Handling | Required for Vite dev server (frontend on port 5173, backend on port 3000). |
| **@fastify/rate-limit** | 10.x | Rate Limiting | Protect internal API endpoints from accidental abuse. Set global limit (e.g., 100 req/min per IP) which is generous for single-team use but prevents runaway scripts. |
| **@fastify/swagger** | 9.x | API Documentation | Auto-generate OpenAPI spec from Fastify route schemas. Useful for documenting the API for future maintainers. |
| **node-cron** | 4.x | Job Scheduling | Check for scheduled campaigns due for sending (every minute). Simple, zero-dependency cron scheduling. At <1K msg/day, persistence across restarts isn't needed — campaigns are stored in SQLite with `status` and `scheduled_at` fields; the cron job queries for pending campaigns. |
| **zustand** | 5.x | Client State Management | **Optional** — only if you need non-server state (sidebar collapsed state, active tab, campaign compose form wizard state). TanStack Query handles all server state. |
| **zod** | 3.x | Schema Validation | Validate CSV column headers, phone number formats, template data payloads before sending to Zalo API. Use alongside Drizzle schemas for a validation layer. |
| **date-fns** | 4.x | Date/Time Utilities | Campaign scheduling timezone handling, dashboard date range filters, delivery time formatting. Preferred over Moment.js (deprecated) or Day.js (less featureful). Tree-shakeable. |
| **dotenv** | 16.x | Environment Config | Load Zalo API credentials (`ZALO_APP_ID`, `ZALO_SECRET_KEY`, `ZALO_REFRESH_TOKEN`, `OA_ID`) from `.env` file in development. |
| **pino** | 9.x | Logging | Fastify's default logger. Structured JSON logging. Configure log level per environment (debug in dev, info in production). |
| **react-dropzone** | 14.x | Drag-and-drop file upload | Optional enhancement for CSV/Excel import UI. Built on native HTML drag-and-drop API. |

### Development Tools

| Tool | Purpose | Notes |
|------|---------|-------|
| **pnpm** | Package Manager | Faster than npm/yarn, disk-efficient with content-addressable storage. Use `pnpm` over npm for new projects. |
| **Biome** | Linter + Formatter | Replaces ESLint + Prettier with a single, fast Rust-based tool. Zero-config, 10x faster on large projects. |
| **tsx** | TypeScript Execution | Use `tsx watch src/server.ts` for development instead of `ts-node` or `tsc` + `nodemon`. Fast TypeScript execution via esbuild. |
| **drizzle-kit** | Database Migrations | Push schema changes to SQLite during development: `npx drizzle-kit push:sqlite`. Generate migration SQL for production: `npx drizzle-kit generate:sqlite`. |
| **Husky** | Git Hooks | Optional. Pre-commit linting (Biome check) to catch issues early. Not essential for single-developer internal tool but good practice. |
| **nodemon** | Dev Server Restart | Optional if using tsx watch (which has its own file watching). Use if tsx watch proves unreliable. |

## Installation

```bash
# Create project
mkdir zalomkt && cd zalomkt
pnpm init

# Backend - Core
pnpm add fastify @fastify/cors @fastify/rate-limit @fastify/swagger
pnpm add better-sqlite3 drizzle-orm
pnpm add multer csv-parse exceljs
pnpm add node-cron zod date-fns dotenv pino

# Backend - Types
pnpm add -D @types/better-sqlite3 @types/multer @types/node tsx
pnpm add -D drizzle-kit biome typescript

# Frontend
cd client
pnpm create vite@latest . --template react-ts
pnpm add @tanstack/react-query react-router-dom recharts zustand react-dropzone

# Initialize shadcn/ui (follow prompts)
pnpm dlx shadcn@latest init
pnpm dlx shadcn@latest add table dialog form dropdown-menu tabs card button input select
```

## Alternatives Considered

| Category | Recommended | Alternative | Why Not |
|----------|-------------|-------------|---------|
| HTTP Framework | **Fastify** | Express v5 | Express is in maintenance mode. No native TypeScript. No schema validation built-in. Performance gap is small at this scale but DX difference is real. |
| HTTP Framework | **Fastify** | Hono | Hono's main strength is multi-runtime (edge/Cloudflare Workers). For a single internal server, that's irrelevant. The plugin ecosystem is smaller. Fastify's `@fastify/swagger`, `@fastify/rate-limit`, etc. are more mature. |
| Database | **SQLite** | PostgreSQL | PostgreSQL requires a server process, Docker setup, user management, connection pooling — unnecessary infrastructure for an internal tool at <1K msg/day. SQLite handles this workload with zero ops. Revisit if the app ever needs concurrent writes >100/sec or multi-server deployment. |
| ORM | **Drizzle** | Prisma | Prisma requires a generation step (`prisma generate`), has a ~1.6MB bundle (vs Drizzle's ~57KB), and its `.prisma` DSL is one more thing to learn. Drizzle's TypeScript-native schemas integrate directly with Zod for validation. Prisma's strengths (managed services, complex migrations) don't justify the overhead here. |
| ORM | **Drizzle** | Kysely | Kysely is a query builder, not an ORM. No migration tooling built-in. Drizzle provides both query builder and migration toolkit (drizzle-kit) in one package. |
| SPA Framework | **React + Vite** | Next.js | Next.js is optimized for SSR/SSG. This is an internal tool — no SEO, no public pages. Next.js adds routing complexity (App Router vs Pages Router), server components mental model, and longer build times. Vite SPA is simpler and faster to develop. |
| UI Library | **shadcn/ui** | MUI (Material UI) | MUI is bundle-heavy (~100KB+), opinionated design system, harder to customize. shadcn/ui is lighter, you own the code, and Tailwind CSS integration is more flexible for internal tools that need a "no-frills" look. |
| UI Library | **shadcn/ui** | Ant Design | Ant Design is popular in Vietnamese development but heavier, more opinionated, and harder to customize outside its design system. shadcn/ui gives more control for an internal tool. |
| Job Scheduler | **node-cron** | BullMQ | BullMQ requires Redis. For <1K msg/day, a Redis dependency is unjustified. node-cron handles "check every minute for pending campaigns" perfectly. |
| Job Scheduler | **node-cron** | Bree | Bree uses worker threads for sandboxed execution — useful if jobs could crash the process. Our campaign sending is just HTTP calls to Zalo API; worker isolation isn't needed. Bree adds complexity without benefit at this scale. |
| Job Scheduler | **node-cron** | Agenda | Agenda requires MongoDB. Unnecessary infrastructure for this use case. |
| Chart Library | **Recharts** | Tremor | Tremor is newer, shadcn/ui-native, and great for dashboards. However, it has fewer chart types and smaller community. Recharts is more battle-tested and flexible. Use Tremor if the dashboard is simple (bar, line, pie only). |
| Package Manager | **pnpm** | npm | npm works fine for single-developer projects. pnpm's disk efficiency doesn't matter much at this scale. Use either — consistency matters more. |

## What NOT to Use

| Avoid | Why | Use Instead |
|-------|-----|-------------|
| **Express.js** | Maintenance mode, no native TypeScript, no schema validation, callback-based middleware. New Node.js projects in 2026 should not start with Express. | Fastify |
| **Moment.js** | Deprecated, large bundle, mutable API. | date-fns or Day.js |
| **ESLint + Prettier** | Slow, complex config, two tools doing overlapping jobs. | Biome (single tool, Rust-based, 10x faster) |
| **TypeORM** | Slower than Drizzle/Prisma, decorator-based (legacy pattern), less active development. | Drizzle ORM |
| **Sequelize** | Heavier, less TypeScript-friendly, older patterns (class-based models, callback-style). | Drizzle ORM |
| **Redux Toolkit** | Overkill for an internal tool with limited client state. TanStack Query handles server state; zustand handles any remaining client state. | TanStack Query + zustand |
| **JWT for internal auth** | Adds complexity (token refresh, storage, expiry) when a simple session-based auth with password hash would suffice for a single-team internal tool. | Session-based auth (express-session or Fastify's @fastify/session) |
| **Docker** (dev requirement) | For a database that's a single file (SQLite), Docker adds unnecessary complexity in development. Skip Docker unless deploying to a containerized production environment. | Native Node.js + SQLite |

## Stack Patterns by Variant

**If the app needs to scale beyond 1 OA to multi-OA management in the future:**
- Add a `zalo_oas` table with a foreign key on campaigns
- The token management layer already supports multiple tokens (just add an OA identifier)
- SQLite can handle this at low scale; migrate to PostgreSQL if multi-tenancy adds significant data volume

**If the team prefers a full-stack framework over React SPA:**
- Use **Remix** instead of Vite + React Router + TanStack Query. Remix has built-in data loading, form handling, and progressive enhancement. The server-side data patterns actually work well for campaign management (form submissions, list loading).
- Trade-off: larger learning curve, more opinionated, longer build times.
- _Not recommended for this project_ — Vite SPA is simpler for a team likely familiar with standard React patterns.

**If deploying to a VM/server instead of bare metal:**
- Add Docker + Docker Compose
- Services: app container (Node.js) + SQLite file mounted as a volume
- No change to the stack itself — SQLite works identically in Docker
- Use `better-sqlite3` with its prebuilt binaries or rebuild via `docker build`

**If the team has strong Python preference:**
- Use Python + FastAPI + SQLite (via aiosqlite) + Jinja2 templates (no SPA)
- Equivalent in simplicity, more familiar to Python devs
- _Not recommended_ because the Zalo API integration patterns and async HTTP handling are equally well-served by Node.js, and the Node.js ecosystem is better for real-time polling/scenario checking

## Version Compatibility

| Package A | Compatible With | Notes |
|-----------|-----------------|-------|
| `better-sqlite3@11` | Node.js 18+ | Prebuild binaries available for Node.js 20, 22, 23. On Windows requires `node-gyp` and build tools (Visual Studio Build Tools). Use `@anatine/esm-loader` if using ESM-only imports. |
| `drizzle-orm@0.40+` | `better-sqlite3@11` | Drizzle `better-sqlite3` driver uses synchronous API correctly. No async adaptation issues. |
| `fastify@5` | `@fastify/*@9+` | Fastify v5 has breaking changes from v4. Ensure all `@fastify/*` plugins are v5-compatible. Key ones: `@fastify/cors@10`, `@fastify/rate-limit@10`, `@fastify/swagger@9`. |
| `shadcn/ui` components | React 19, Tailwind CSS 4 | shadcn/ui components are copy-pasted, so version compatibility is "at time of copy." Re-run `npx shadcn@latest add` to get latest component source. |
| `@tanstack/react-query@5` | React 18+ | v5 requires React 18+. Works with React 19. No breaking changes expected. |
| `react-router-dom@7` | React 18+ | v7 works with React 19. v7 is a major release from v6 — check the upgrade guide if coming from v6. |
| `exceljs@4` | Node.js 18+ | Heaviest dependency (~2MB installed). Only loaded on the import route, not in the main request path. |
| `multer@1.4` | Fastify | Multer is Express middleware. Use `@fastify/multipart` instead for native Fastify file upload handling. |

## Zalo API Integration Specifics

### OAuth Token Lifecycle (Critical)
Zalo OA API v3 uses OAuth v4 endpoints:
- **Token endpoint:** `https://oauth.zaloapp.com/v4/access_token`
- **Grant type:** `authorization_code` (initial) + `refresh_token` (ongoing)
- **Access token TTL:** 90 days (returned as `expires_in: 7776000` seconds)
- **Refresh token:** Provided with first access token; single-use (new one returned with each refresh)
- **Token storage:** Encrypt tokens at rest in SQLite (use a simple AES-256-GCM encryption with a server-side secret)

**Implementation pattern:**
```typescript
// Token manager with auto-refresh
// On app startup, load tokens from DB
// Schedule a daily check: if token expires within 7 days, refresh
// Wrap all API calls with: if 401 → refresh token → retry request
```

### Rate Limiting Strategy
Zalo doesn't publicly document hard rate limits but applies per-OA throttling based on:
- **Daily quota:** Varies by OA tier and template quality score
- **Send rate:** Typically ~10-30 requests/second for ZNS API
- **Concurrent sends:** Limit to 5-10 concurrent requests

**Implementation:**
```typescript
// Token bucket rate limiter
// 10 requests/second burst, 5/second sustained
// Track quota usage in SQLite (reset daily)
// Queue messages when approaching per-second limit
```

### Webhook Receiver
Zalo POSTs delivery events to your configured webhook URL:
- **Event:** `user_received_message` — user's device received the message
- **Payload:** Includes `template_id`, `phone`, `msg_id`, `event_name`, `timestamp`, `status`
- **Verification:** Callback URL must respond to Zalo's webhook verification request (GET with `challenge` parameter)
- **Processing:** Update campaign message status in SQLite; increment dashboard counters

**Implementation:**
```typescript
// POST /api/webhooks/zalo/delivery
// Respond with 200 immediately (to acknowledge receipt)
// Process event asynchronously: update message status, trigger dashboard update
// Verify HMAC signature if Zalo provides one (check latest docs)
```

## Sources

- **Node.js Version:** [nodejs.org](https://nodejs.org/en/download/) — Node.js 22 LTS released Oct 2025, active LTS through 2027. HIGH confidence.
- **Fastify vs Express vs Hono 2026:** [PkgPulse comparison](https://www.pkgpulse.com/blog/hono-vs-express-vs-fastify-2026), [HireNodeJS benchmark](https://www.hirenodejs.com/blog/nodejs-frameworks-compared-2026), [TechPlained](https://www.techplained.com/hono-vs-express-vs-fastify) — all recommend Fastify for new Node.js APIs. HIGH confidence.
- **shadcn/ui 2026:** [Usedatabrain React Dashboard Guide](https://www.usedatabrain.com/how-to/create-react-dashboard), [Dev.to shadcn dashboard tutorial](https://dev.to/ausrobdev/how-to-build-a-modern-admin-dashboard-with-shadcnui-in-2026-3477), [DesignRevision component library ranking](https://designrevision.com/blog/best-react-component-libraries) — shadcn/ui is the dominant choice. HIGH confidence.
- **SQLite vs PostgreSQL for single-server:** [SchemaLens guide](https://www.schemalens.tech/blog/sqlite-vs-postgresql-when-to-switch.html) — SQLite wins for single-server, <100 concurrent writes. Our scale is well within that. HIGH confidence.
- **better-sqlite3 benchmark:** [SQG benchmark](https://sqg.dev/blog/sqlite-driver-benchmark/) — better-sqlite3 fastest SQLite driver for Node.js (Jan 2026). HIGH confidence.
- **Drizzle vs Prisma 2026:** [Encore comparison](https://encore.dev/articles/drizzle-vs-prisma), [MakerKit comparison](https://makerkit.dev/blog/tutorials/drizzle-vs-prisma), [Tech Insider](https://tech-insider.org/drizzle-vs-prisma-2026/) — Drizzle wins for SQLite/serverless, Prisma wins for team abstraction. HIGH confidence.
- **CSV Parsing:** [FileFeed.io comparison](https://www.filefeed.io/blog/top-5-javascript-csv-parsers) — csv-parse best for Node.js streaming. [npm csv-parse](https://www.npmjs.com/package/csv-parse) v6.2.1 current. HIGH confidence.
- **Excel Parsing:** [Xlork guide](https://xlork.com/blog/import-excel-xlsx-nodejs), [ExcelJS.org](https://exceljs.org/) — ExcelJS most complete .xlsx handler. HIGH confidence.
- **Job Scheduling:** [PkgPulse comparison](https://www.pkgpulse.com/blog/node-cron-vs-node-schedule-vs-agenda-job-scheduling-2026) — node-cron v4.2.1 current, best for simple cron. HIGH confidence.
- **Zalo OA API OAuth:** [Logto OAuth Explorer](https://logto.io/oauth-providers-explorer/zalo) — Zalo OAuth v4 endpoints: `oauth.zaloapp.com/v4/access_token`. MEDIUM confidence (third-party source for endpoint URLs; Zalo's own documentation behind translation wall).
- **ZBS Template Message API:** [Infobip Docs](https://www.infobip.com/docs/zalo/message-types) — ZBS consolidated API, template tags (Tag 1/2/3), sending methods (phone/UID), quotas. MEDIUM confidence (Infobip is a reliable aggregator but not Zalo's own docs).
- **ZBS API PDF:** [ZBS Template Message API v1 PDF](https://stc-cms-developers.zdn.vn/2025/12/ZBS_Template_Mesage_API_v1.pdf) — Official Zalo PDF documenting template management, send, webhook APIs. HIGH confidence (official Zalo developer domain).
- **TanStack Query v5:** [npm @tanstack/react-query](https://www.npmjs.com/package/@tanstack/react-query) — v5.100.14 current (May 2026). HIGH confidence.
- **Recharts:** [npm recharts](https://www.npmjs.com/package/recharts) — latest v2.x. Standard React charting library. HIGH confidence.

---
*Stack research for: Zalo Bulk Messaging Platform (ZaloMKT)*
*Researched: 2026-05-28*
