---
phase: 01-foundation
plan: 01
type: execute
wave: 1
depends_on: []
files_modified:
  - src-tauri/Cargo.toml
  - src-tauri/tauri.conf.json
  - src-tauri/src/main.rs
  - src-tauri/src/lib.rs
  - src-tauri/src/db/mod.rs
  - src-tauri/src/db/migrations/001_initial.sql
  - src-tauri/src/auth/mod.rs
  - src-tauri/src/auth/handlers.rs
  - src-tauri/src/auth/models.rs
  - src-tauri/src/commands/mod.rs
  - src-tauri/src/commands/auth_commands.rs
  - package.json
  - vite.config.ts
  - index.html
  - src/App.tsx
  - src/main.tsx
  - src/pages/Login.tsx
  - src/pages/Dashboard.tsx
  - src/components/ui/button.tsx
  - src/components/ui/input.tsx
  - src/components/ui/card.tsx
  - src/components/Layout.tsx
  - src/lib/auth.ts
  - src/lib/api.ts
  - src/types/auth.ts
  - tsconfig.json
  - tailwind.config.ts
  - .env.example
autonomous: true
requirements:
  - AUTH-01
  - SYS-03
user_setup: []
must_haves:
  truths:
    - "User can launch the Tauri desktop app and see the login screen"
    - "User can log in with local credentials (default admin)"
    - "After login, user sees the main dashboard UI"
    - "SQLite database is initialized with all schema tables on first launch"
    - "Invalid credentials show error message, no access to dashboard"
    - "Unauthenticated users are redirected to login"
  artifacts:
    - path: "src-tauri/Cargo.toml"
      provides: "Rust backend dependencies (tauri, sqlx, bcrypt, tokio, serde)"
      min_lines: 30
    - path: "src-tauri/src/db/migrations/001_initial.sql"
      provides: "Complete database schema (users, oa_credentials, templates, campaigns, contacts, campaign_contacts, messages, webhook_events, scheduler_log)"
      min_lines: 80
    - path: "src-tauri/src/auth/mod.rs"
      provides: "Password hashing, verification, session management"
      exports: ["hash_password", "verify_password", "create_session", "validate_session"]
    - path: "src/pages/Login.tsx"
      provides: "Login form UI with username/password fields, submit handler, error display"
      min_lines: 40
    - path: "src/pages/Dashboard.tsx"
      provides: "Main app shell after login, placeholder for future phase content"
      min_lines: 30
  key_links:
    - from: "src/pages/Login.tsx"
      to: "src-tauri/src/commands/auth_commands.rs"
      via: "Tauri invoke('login', { username, password })"
      pattern: "invoke\\(.*login"
    - from: "src-tauri/src/commands/auth_commands.rs"
      to: "src-tauri/src/auth/mod.rs"
      via: "verify_password + create_session call"
      pattern: "auth::"
    - from: "src-tauri/src/auth/mod.rs"
      to: "src-tauri/src/db/mod.rs"
      via: "database query for user lookup and session storage"
      pattern: "db::"
    - from: "src/App.tsx"
      to: "src/pages/Login.tsx"
      via: "Route redirect when session is invalid"
      pattern: "Login|auth"
---

<objective>
Initialize the Tauri v2 desktop app with Rust backend, React frontend, SQLite database with all schema tables, and internal user authentication.

**Purpose:** This is the foundational layer everything else builds on. The scaffold must support: Rust backend for business logic, React frontend for UI, SQLite for data persistence, and session-based auth to gate access.

**Output:** A working Tauri desktop app that starts, creates all database tables, shows a login screen, and lets the user authenticate to see the main dashboard.
</objective>

<execution_context>
@$HOME/.config/opencode/get-shit-done/workflows/execute-plan.md
@$HOME/.config/opencode/get-shit-done/templates/summary.md
</execution_context>

<context>
@.planning/PROJECT.md
@.planning/ROADMAP.md
@.planning/STATE.md
@.planning/RESEARCH.md
@.planning/REQUIREMENTS.md
@.planning/research/STACK.md
@.planning/research/ARCHITECTURE.md
@.planning/research/FEATURES.md

**Important stack note:** Research assumed Fastify/Node.js stack. This project uses **Tauri (Rust backend + React frontend + SQLite)** per PROJECT.md. Rust crates replace Node packages at the implementation level but the deliverables (auth, DB, OAuth) are identical.

**Phase 1 requirements:** AUTH-01 (local login), SYS-03 (SQLite schema)

**Project is NOT a web app** — it's a Tauri v2 desktop app for Windows with system tray support. Frontend is loaded via Tauri WebView, not served via HTTP.
</context>

<tasks>

<task type="auto">
  <name>task 1: Initialize Tauri v2 project with Rust backend + React frontend scaffold</name>
  <files>
    src-tauri/Cargo.toml,
    src-tauri/tauri.conf.json,
    src-tauri/src/main.rs,
    src-tauri/src/lib.rs,
    src-tauri/build.rs,
    src-tauri/capabilities/default.json,
    package.json,
    vite.config.ts,
    index.html,
    tsconfig.json,
    tsconfig.node.json,
    tailwind.config.ts,
    postcss.config.js,
    .env.example
  </files>
  <action>
    Create the Tauri v2 project with the following structure. Use `npm create tauri-app@latest` or scaffold manually.

    **1. package.json** — Create with these dependencies:
    - react, react-dom (19.x)
    - @tauri-apps/api (v2.x)
    - @tauri-apps/plugin-shell
    - typescript, @types/react, @types/react-dom
    - vite, @vitejs/plugin-react (latest)
    - tailwindcss, @tailwindcss/vite (v4)
    - shadcn/ui (npx shadcn@latest init)
    - @radix-ui/react-dialog, @radix-ui/react-label, @radix-ui/react-slot
    - class-variance-authority, clsx, tailwind-merge, lucide-react

    Use `npm create tauri-app@latest . -- --template react-ts` as baseline or scaffold manually.

    **2. Cargo.toml** — Rust dependencies:
    - tauri (v2, features = ["devtools"])
    - tauri-build (v2)
    - serde + serde_json (1.x, features = ["derive"])
    - sqlx (0.8+, features = ["runtime-tokio", "sqlite"])
    - tokio (1.x, features = ["full"])
    - bcrypt (0.16+)
    - chrono (0.4+)
    - uuid (1.x, features = ["v4"])
    - dirs (6.x)
    - log + env_logger

    **3. tauri.conf.json** — Configure:
    - identifier: com.zalomkt.app
    - productName: ZaloMKT
    - window: title "ZaloMKT", width 1200, height 800, resizable true, center true
    - security: allowlist for shell (open browser for OAuth), HTTP requests to Zalo API
    - bundle: Windows (.msi), system tray support

    **4. Vite config** — Standard React + TypeScript + Tailwind CSS v4 plugin setup.
    Point dev server at localhost:1420 (Tauri default).

    **5. Tailwind CSS v4** — Use `@tailwindcss/vite` plugin in vite.config.ts.
    Use CSS-first configuration (no tailwind.config.js needed in v4):
    ```css
    /* src/styles.css */
    @import "tailwindcss";
    ```
    Include shadcn/ui CSS variables for theming.

    **6. shadcn/ui setup** — Run `npx shadcn@latest init` with:
    - style: default
    - baseColor: slate
    - CSS variables: yes
    Then add base components: `npx shadcn@latest add button input card dialog label`

    **7. Project structure** — Create these directories (empty placeholders for now):
    ```
    src-tauri/src/
      db/         (database module)
      auth/       (authentication module)
      commands/   (Tauri command handlers)
      models/     (data models)
    src/
      pages/      (page components)
      components/ (shared components)
      lib/        (utils, API wrappers)
      types/      (TypeScript type definitions)
    ```

    **8. env.example** — Document environment variables:
    ```
    ZALO_APP_ID=your_zalo_app_id
    ZALO_SECRET_KEY=your_zalo_secret_key
    ZALO_OA_ID=your_zalo_oa_id
    ```

    **Why:** Tauri v2 is the latest stable version with improved plugin system, permission model, and system tray API. Using the React/TypeScript template minimizes custom scaffold work. shadcn/ui gives production-ready components without framework lock-in — the "copy-paste model" means we own the component code.
  </action>
  <verify>
    <automated>cd src-tauri && cargo check 2>&1 | Select-String -Pattern "error" -NotMatch | Select-Object -First 1</automated>
  </verify>
  <done>
    - `cargo check` passes with no errors
    - `npm run tauri dev` launches the app window showing a blank page
    - Project structure has all expected directories
    - shadcn/ui button, input, card components are available in src/components/ui/
  </done>
</task>

<task type="auto" tdd="true">
  <name>task 2: Define SQLite database schema with all tables via sqlx migrations</name>
  <files>
    src-tauri/src/db/mod.rs,
    src-tauri/src/db/migrations/001_initial.sql
  </files>
  <behavior>
    - Migration creates all 8 tables: users, oa_credentials, templates, campaigns, contacts, campaign_contacts, messages, webhook_events, scheduler_log
    - Tables have correct columns, types, constraints, and indexes matching ARCHITECTURE.md schema
    - users table has UNIQUE on username
    - contacts table has UNIQUE on phone
    - messages table has indexes on status, campaign_id, msg_id
    - campaign_contacts has UNIQUE(campaign_id, contact_id)
    - webhook_events has index on msg_id
    - Timestamps use TEXT with datetime('now') default (SQLite format)
    - migration runs automatically on app startup (sqlx::migrate!())
  </behavior>
  <action>
    Create the complete SQLite database schema as a sqlx migration.

    **1. Migration file** — Create `src-tauri/src/db/migrations/001_initial.sql` with CREATE TABLE statements for ALL tables defined in ARCHITECTURE.md:

    All tables use INTEGER PRIMARY KEY (SQLite auto-increment), TEXT for dates (ISO 8601), and appropriate constraints.

    **Tables to create (from ARCHITECTURE.md Database Schema Recommendations):**
    - `oa_credentials` — app_id, access_token (TEXT — encrypted), refresh_token (TEXT — encrypted), expires_at (INTEGER unix ts), oa_id, created_at, updated_at
    - `users` — username, password_hash, role (default 'admin'), created_at (UNIQUE on username)
    - `templates` — zalo_template_id, name, tag, template_type, params (JSON text), preview_url, status, is_uid_template, created_at (UNIQUE on zalo_template_id)
    - `campaigns` — name, description, status (draft/scheduled/sending/completed/partial/failed/archived), template_id FK, scheduled_at, timezone, started_at, completed_at, total_contacts, sent_count, delivered_count, failed_count, quota_used, created_by FK, created_at, updated_at
    - `contacts` — phone (normalized format), name, custom_fields JSON, is_blacklisted, blacklist_reason, created_at, updated_at (UNIQUE on phone)
    - `campaign_contacts` — campaign_id FK, contact_id FK, template_data JSON, status (pending/queued/sent/delivered/failed), error, attempt_count (UNIQUE on campaign_id+contact_id)
    - `messages` — id TEXT PRIMARY KEY (UUID v4), campaign_id FK, contact_id FK, phone, template_id FK, template_data JSON, msg_id, status (queued/sent/delivered/failed), error_code, error_message, attempt_count, sent_at, delivered_at, quota_remaining, tracking_id, created_at, updated_at
    - `webhook_events` — event_name, payload JSON, msg_id, received_at, processed (INTEGER default 0)
    - `scheduler_log` — campaign_id FK, action, details, created_at

    Add indexes:
    - idx_messages_status ON messages(status)
    - idx_messages_campaign ON messages(campaign_id)
    - idx_messages_msg_id ON messages(msg_id)
    - idx_webhook_msg_id ON webhook_events(msg_id)

    **2. db/mod.rs** — Create database module:
    - `pub fn init_db() -> Result<SqlitePool, sqlx::Error>` — creates/opens SQLite database file in app data directory (use dirs::data_dir() or Tauri's app_data_dir)
    - `pub fn run_migrations(pool: &SqlitePool) -> Result<(), sqlx::Error>` — runs sqlx migrations on startup
    - Store DB path in Tauri app data dir: `{APPDATA}/com.zalomkt.app/zalomkt.db`
    - Use sqlx migrate! macro with the embedded migration

    **3. Include migration in lib.rs** — On app setup, call `db::init_db()` then `db::run_migrations()` before any commands.

    **Why:** sqlx provides compile-time checked queries, async SQLite access via tokio runtime, and built-in migration system. The single migration file creates all tables so future phases can insert data without schema changes. ARCHITECTURE.md schema was designed for campaign management and already accounts for all 7 phases.
  </action>
  <verify>
    <automated>cd src-tauri && cargo test 2>&1 | Select-String -Pattern "error" -NotMatch | Select-Object -First 1</automated>
  </verify>
  <done>
    - sqlx migration creates all 8+ tables with correct columns and constraints
    - Database file is created at app data directory on first launch
    - `cargo check` passes with migrations embedded
    - UNIQUE constraints prevent duplicate usernames and phone numbers
    - Indexes exist for common query patterns (status, campaign_id, msg_id)
  </done>
</task>

<task type="auto" tdd="true">
  <name>task 3: Implement internal user authentication (login/logout/session)</name>
  <files>
    src-tauri/src/auth/mod.rs,
    src-tauri/src/auth/models.rs,
    src-tauri/src/auth/handlers.rs,
    src-tauri/src/commands/mod.rs,
    src-tauri/src/commands/auth_commands.rs,
    src-tauri/src/lib.rs,
    src/pages/Login.tsx,
    src/pages/Dashboard.tsx,
    src/App.tsx,
    src/main.tsx,
    src/lib/auth.ts,
    src/lib/api.ts,
    src/types/auth.ts,
    src/components/Layout.tsx
  </files>
  <behavior>
    - Login command: accepts {username, password}, validates against users table (bcrypt hash), returns session token on success, error on failure
    - Password hash uses bcrypt with cost factor 12
    - Session token is a UUID v4 stored in memory (HashMap), expires after 24h inactivity
    - Logout command: invalidates session token
    - Get current user command: returns user info if session valid, error if not
    - All future Tauri commands must check session validity first
    - Default admin user is seeded on first launch: username "admin", password "admin123"
    - Login form validates non-empty fields before submit
    - Failed login shows error message "Invalid username or password" (no hint at which field is wrong)
    - After login, user sees Dashboard page. Unauthenticated access redirects to Login.
    - Frontend stores session token in memory (not localStorage) — lost on app close = fresh login
  </behavior>
  <action>
    Implement the full auth flow in Rust backend + React frontend.

    **RUST BACKEND:**

    **auth/models.rs:**
    ```rust
    use serde::{Deserialize, Serialize};
    use chrono::{DateTime, Utc};

    #[derive(Debug, Serialize, Deserialize, sqlx::FromRow)]
    pub struct User {
        pub id: i64,
        pub username: String,
        pub password_hash: String,
        pub role: String,
        pub created_at: String,
    }

    #[derive(Debug, Serialize, Deserialize)]
    pub struct Session {
        pub token: String,
        pub user_id: i64,
        pub username: String,
        pub role: String,
        pub created_at: DateTime<Utc>,
        pub last_activity: DateTime<Utc>,
    }

    #[derive(Debug, Deserialize)]
    pub struct LoginRequest {
        pub username: String,
        pub password: String,
    }

    #[derive(Debug, Serialize)]
    pub struct LoginResponse {
        pub token: String,
        pub user: UserInfo,
    }

    #[derive(Debug, Serialize)]
    pub struct UserInfo {
        pub id: i64,
        pub username: String,
        pub role: String,
    }
    ```

    **auth/mod.rs:**
    - `pub async fn hash_password(password: &str) -> Result<String, bcrypt::BcryptError>` — bcrypt hash with cost 12
    - `pub async fn verify_password(password: &str, hash: &str) -> Result<bool, bcrypt::BcryptError>` — bcrypt verify
    - `pub struct SessionManager` — holds `HashMap<String, Session>` behind a Mutex (for thread safety)
    - `SessionManager::new()` — create empty session store
    - `SessionManager::create_session(user_id, username, role) -> String` — generate UUID token, store session, return token
    - `SessionManager::validate_session(token: &str) -> Option<Session>` — check token exists and not expired (24h from last_activity), update last_activity
    - `SessionManager::invalidate_session(token: &str)` — remove session from map
    - Session expiry check: if `Utc::now() - session.last_activity > chrono::Duration::hours(24)`, remove and return None
    - Seed default admin on first launch: during app setup, check if users table is empty, if so INSERT admin user with bcrypt-hashed password

    **auth/handlers.rs:**
    - `pub async fn login(req: LoginRequest, pool: &SqlitePool, sessions: &SessionManager) -> Result<LoginResponse, String>` — SQL query for user by username, verify password, create session
    - `pub async fn logout(token: &str, sessions: &SessionManager)` — invalidate session
    - `pub async fn get_current_user(token: &str, sessions: &SessionManager) -> Result<UserInfo, String>` — validate session, return user info
    - Error handling: use `Result<T, String>` with human-readable messages. Never leak whether username or password was wrong — always "Invalid username or password"

    **commands/auth_commands.rs:**
    - `#[tauri::command] fn login(state, username, password) -> Result<LoginResponse, String>` — calls auth handler
    - `#[tauri::command] fn logout(state, token) -> Result<(), String>` — calls auth handler
    - `#[tauri::command] fn get_current_user(state, token) -> Result<UserInfo, String>` — calls auth handler
    - Register these commands in `lib.rs` via `.invoke_handler(tauri::generate_handler![login, logout, get_current_user])`
    - The `state` parameter uses Tauri's state management: `app.manage(session_manager)` and `app.manage(db_pool)` in setup

    **lib.rs:**
    - In `tauri::Builder::default().setup(|app| { ... })`:
      1. Initialize database (init_db + run_migrations)
      2. Seed default admin user if no users exist
      3. Create SessionManager and manage as Tauri state
    - Register all command handlers
    
    **REACT FRONTEND:**

    **types/auth.ts:**
    ```typescript
    export interface UserInfo { id: number; username: string; role: string; }
    export interface LoginRequest { username: string; password: string; }
    export interface LoginResponse { token: string; user: UserInfo; }
    ```

    **lib/api.ts:**
    ```typescript
    // Wrapper around Tauri invoke() for type-safe backend calls
    import { invoke } from '@tauri-apps/api/core';
    export async function invokeCommand<T>(cmd: string, args?: Record<string, unknown>): Promise<T> {
      return invoke<T>(cmd, args);
    }
    ```

    **lib/auth.ts:**
    ```typescript
    // Auth state management
    // Store token and user info in module-level variable (not React state — persists across route changes)
    let currentToken: string | null = null;
    let currentUser: UserInfo | null = null;

    export async function login(username: string, password: string): Promise<UserInfo> {
      const response = await invokeCommand<LoginResponse>('login', { username, password });
      currentToken = response.token;
      currentUser = response.user;
      return response.user;
    }

    export async function logout(): Promise<void> {
      if (currentToken) await invokeCommand('logout', { token: currentToken }).catch(() => {});
      currentToken = null;
      currentUser = null;
    }

    export function getToken(): string | null { return currentToken; }
    export function getUser(): UserInfo | null { return currentUser; }
    export function isAuthenticated(): boolean { return currentToken !== null; }
    ```

    **pages/Login.tsx:**
    - Full-page login form with:
      - App logo/title "ZaloMKT" at top
      - Username input (shadcn Input component)
      - Password input (shadcn Input, type="password")
      - "Sign In" button (shadcn Button, full width)
      - Error message display area (red text, only shown on failed login)
    - States: idle (form visible), loading (button disabled, shows spinner), error (red message), success (redirect to dashboard)
    - On successful login via `auth.login()`, navigate to /
    - Validation: both fields required before enabling submit button

    **pages/Dashboard.tsx:**
    - Simple dashboard placeholder with:
      - Welcome message: "Welcome, {username}"
      - Logout button in header
      - Placeholder sections: "Campaigns", "Contacts", "Templates" (gray boxes saying "Coming in Phase X")
      - App version/status info
    - Style: clean admin layout with sidebar or top navigation structure ready for future phase content

    **components/Layout.tsx:**
    - Main app layout wrapper with:
      - Sidebar navigation (collapsible): Dashboard (home icon), Campaigns, Contacts, Templates, Settings
      - Top bar: app name, user info dropdown (with logout option)
      - Content area: renders children
      - For Phase 1: only Dashboard link is active; others are grayed out with "Coming soon" tooltip

    **App.tsx:**
    - Simple routing: if not authenticated → show Login page, if authenticated → show Dashboard/Layout
    - Use React state to track auth status (call `isAuthenticated()` on mount)
    - On mount, check if session still valid (by calling get_current_user)
    - Wrap in Layout when authenticated

    **Why:** Session-based auth is simpler and more secure than JWT for a single-user internal desktop app. Tokens in memory (not localStorage) means closing the app = secure logout. The Tauri command pattern (invoke) provides type-safe backend communication. bcrypt cost 12 balances security with responsiveness on a desktop app.
  </action>
  <verify>
    <automated>cd src-tauri && cargo test 2>&1 | Select-String -Pattern "FAILED" -NotMatch | Select-Object -First 1</automated>
  </verify>
  <done>
    - `cargo check` and `cargo test` pass
    - App launches, creates DB, seeds default admin user
    - Login form accepts "admin/admin123" and shows dashboard
    - Invalid credentials show error message
    - Logout returns to login screen
    - Closing and reopening app requires re-login (session is in-memory)
  </done>
</task>

</tasks>

<verification>
1. `cd src-tauri && cargo build` succeeds
2. `npm run tauri dev` launches the app window
3. Login screen appears on first launch
4. Default credentials "admin" / "admin123" authenticate successfully
5. Dashboard shows after login
6. Invalid credentials show error message
7. SQLite database file exists at app data directory
8. Database has all 9 tables with correct schemas (verify with sqlite3 CLI or equivalent)
9. Logout returns to login screen
</verification>

<success_criteria>
- [ ] Tauri v2 app launches and renders React frontend in WebView
- [ ] SQLite database is auto-created with all schema tables on first launch
- [ ] Default admin user is seeded (admin/admin123)
- [ ] Login flow works end-to-end (form → invoke → verify → session → dashboard)
- [ ] Logout clears session and returns to login
- [ ] Unauthenticated users cannot access dashboard
- [ ] `cargo build` and `cargo test` pass without errors
</success_criteria>

<output>
After completion, create `.planning/phases/01-foundation/01-foundation-01-SUMMARY.md`
</output>
