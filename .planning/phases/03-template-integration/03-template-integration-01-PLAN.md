---
phase: 03-template-integration
plan: 01
type: execute
wave: 1
depends_on: []
files_modified:
  - src-tauri/Cargo.toml
  - src-tauri/src/lib.rs
  - src-tauri/src/commands/mod.rs
  - src-tauri/src/zalo/mod.rs
  - src-tauri/src/zalo/api_client.rs
files_created:
  - src-tauri/src/templates/mod.rs
  - src-tauri/src/templates/models.rs
  - src-tauri/src/templates/sync.rs
  - src-tauri/src/templates/handler.rs
  - src-tauri/src/commands/templates_commands.rs
autonomous: true
requirements:
  - TMPL-01
  - TMPL-02
user_setup: []

must_haves:
  truths:
    - "Templates can be fetched from Zalo API and stored in local DB"
    - "Stored templates can be queried from the frontend with tag filter"
    - "Contact list names and first-row sample data are available for preview"
    - "Sync status is trackable so frontend shows when templates were last updated"
  artifacts:
    - path: "src-tauri/src/templates/models.rs"
      provides: "Template, TemplateParam, TemplateListResponse types for Zalo API response + DB row"
      min_lines: 40
    - path: "src-tauri/src/templates/sync.rs"
      provides: "Zalo API template fetch + DB upsert logic"
      exports: ["fetch_and_sync_templates", "fetch_templates_from_zalo"]
      min_lines: 60
    - path: "src-tauri/src/templates/handler.rs"
      provides: "Business logic for get_templates (with tag filter), get_contact_lists"
      exports: ["get_templates", "get_contact_lists", "sync_and_get_templates"]
      min_lines: 40
    - path: "src-tauri/src/commands/templates_commands.rs"
      provides: "Tauri commands: sync_templates, get_templates, get_contact_lists"
      exports: ["sync_templates", "get_templates", "get_contact_lists"]
    - path: "src-tauri/src/lib.rs"
      provides: "Registration of templates module + commands"
      contains: "mod templates"
  key_links:
    - from: "src-tauri/src/templates/sync.rs"
      to: "src-tauri/src/zalo/api_client.rs"
      via: "ZaloApiClient::new(oauth_manager)"
      pattern: "ZaloApiClient"
    - from: "src-tauri/src/templates/handler.rs"
      to: "src-tauri/src/db/migrations/001_initial.sql"
      via: "sqlx::query_as! on templates table"
      pattern: "SELECT.*FROM templates"
    - from: "src-tauri/src/commands/templates_commands.rs"
      to: "src-tauri/src/auth/SessionManager"
      via: "session validation pattern"
      pattern: "session_manager\\.validate_session"
---

<objective>
Create Rust backend for ZBS template sync and query operations.

**Purpose:** Fetch ZBS templates from Zalo API, store in local SQLite DB, and provide query commands for the frontend. This is the data foundation for the Templates page and parameter mapping UI built in Plan 02.

**Output:** Template sync module (models, Zalo API fetch, DB upsert), query handler, and Tauri commands.
</objective>

<execution_context>
@$HOME/.config/opencode/get-shit-done/workflows/execute-plan.md
@$HOME/.config/opencode/get-shit-done/templates/summary.md
</execution_context>

<context>
@.planning/phases/03-template-integration/03-CONTEXT.md
@.planning/project-history.md
@.planning/PROJECT.md

<interfaces>
From src-tauri/src/zalo/api_client.rs (existing ZaloApiClient pattern):
```rust
pub struct ZaloApiClient {
    client: reqwest::Client,
    oauth_manager: Arc<OAuthManager>,
}

impl ZaloApiClient {
    pub fn new(oauth_manager: Arc<OAuthManager>) -> Self { ... }
    pub async fn get_oa_info(&self) -> Result<OaInfo, String> { ... }
}
```

From src-tauri/src/zalo/models.rs (existing response pattern):
```rust
pub struct OaInfoResponse {
    pub data: Option<OaInfo>,
    pub error: Option<i64>,
    pub message: Option<String>,
}
```

From src-tauri/src/db/migrations/001_initial.sql (existing templates table):
```sql
CREATE TABLE IF NOT EXISTS templates (
    id              INTEGER PRIMARY KEY AUTOINCREMENT,
    zalo_template_id TEXT NOT NULL,
    name            TEXT NOT NULL,
    tag             TEXT,
    template_type   TEXT,
    params          TEXT,
    preview_url     TEXT,
    status          TEXT DEFAULT 'active',
    is_uid_template INTEGER DEFAULT 0,
    created_at      TEXT DEFAULT (datetime('now')),
    UNIQUE(zalo_template_id)
);
```

From src-tauri/src/commands/contacts_commands.rs (command pattern):
```rust
#[tauri::command]
pub async fn get_contacts(
    pool: State<'_, SqlitePool>,
    session_manager: State<'_, SessionManager>,
    token: String,
    search: Option<String>,
    page: Option<usize>,
) -> Result<(Vec<ContactRow>, usize), String> {
    session_manager.validate_session(&token).ok_or("Unauthorized")?;
    handler::get_contacts(&pool, search, page.unwrap_or(1), 50).await
}
```
</interfaces>
</context>

<tasks>

<task type="auto" tdd="true">
  <name>task 1: create template module with models, Zalo API fetch, and DB sync</name>
  <files>
    src-tauri/src/templates/mod.rs,
    src-tauri/src/templates/models.rs,
    src-tauri/src/templates/sync.rs,
    src-tauri/src/templates/handler.rs
  </files>
  <behavior>
    - Test 1: Template struct serializes/deserializes correctly with all fields
    - Test 2: Template response from Zalo API mock parses correctly
    - Test 3: sync_templates_to_db upserts templates correctly (insert new, skip existing)
    - Test 4: get_templates returns filtered by tag when tag provided
    - Test 5: get_contact_lists returns list of list names + first row sample data
  </behavior>
  <action>
    Create the template module under `src-tauri/src/templates/` with the established pattern (models handler, sync split by concern).

    **models.rs** — Define types:
    ```rust
    // DB row matching templates table
    #[derive(Debug, Clone, Serialize, Deserialize, sqlx::FromRow)]
    pub struct TemplateRow {
        pub id: i64,
        pub zalo_template_id: String,
        pub name: String,
        pub tag: Option<String>,           // "transaction" | "cskh" | "promotion"
        pub template_type: Option<String>,
        pub params: Option<String>,        // JSON array of TemplateParam
        pub preview_url: Option<String>,
        pub status: Option<String>,        // "active" | "inactive" | etc.
        pub is_uid_template: Option<bool>,
        pub created_at: String,
    }

    // Serializable version for frontend (params as parsed JSON)
    #[derive(Debug, Clone, Serialize, Deserialize)]
    pub struct Template {
        pub id: i64,
        pub zalo_template_id: String,
        pub name: String,
        pub tag: Option<String>,
        pub template_type: Option<String>,
        pub params: Vec<TemplateParam>,
        pub preview_url: Option<String>,
        pub status: Option<String>,
        pub is_uid_template: Option<bool>,
        pub created_at: String,
    }

    #[derive(Debug, Clone, Serialize, Deserialize)]
    pub struct TemplateParam {
        pub name: String,
        pub param_type: Option<String>,    // Zalo param type
        pub desc: Option<String>,          // Vietnamese description from Zalo
        pub optional: Option<bool>,
    }

    // Zalo API response shape for template listing
    #[derive(Debug, Deserialize)]
    pub struct ZaloTemplateApiResponse {
        pub data: Option<Vec<ZaloTemplateItem>>,
        pub error: Option<i64>,
        pub message: Option<String>,
    }

    #[derive(Debug, Deserialize)]
    pub struct ZaloTemplateItem {
        pub template_id: Option<String>,
        pub template_name: Option<String>,
        pub tag: Option<String>,
        pub template_type: Option<String>,
        pub params: Option<Vec<ZaloTemplateParamResponse>>,
        pub preview_url: Option<String>,
        pub status: Option<String>,
        pub is_uid_template: Option<i64>,
    }

    #[derive(Debug, Deserialize)]
    pub struct ZaloTemplateParamResponse {
        pub name: Option<String>,
        pub param_type: Option<String>,
        pub desc: Option<String>,
        pub optional: Option<bool>,
    }

    // For frontend contact list selection
    #[derive(Debug, Clone, Serialize, Deserialize)]
    pub struct ContactListInfo {
        pub name: String,
        pub contacts_count: i64,
        pub sample_row: Vec<String>,       // First row values (one entry per header)
        pub headers: Vec<String>,
    }

    // Sync result returned to frontend
    #[derive(Debug, Serialize, Deserialize)]
    pub struct SyncResult {
        pub templates_count: usize,
        pub synced_at: String,
    }
    ```

    **sync.rs** — Zalo API integration:
    - Create function `fetch_templates_from_zalo(oauth_manager: Arc<OAuthManager>) -> Result<Vec<ZaloTemplateItem>, String>`
    - Use `ZaloApiClient` pattern: get token from `oauth_manager.ensure_valid_token()`, call Zalo template listing API endpoint
    - Zalo template list endpoint (based on ZBS API docs): `GET https://openapi.zalo.me/v3.0/oa/message/template` with `access_token` header
    - Parse response into `ZaloTemplateApiResponse`, extract `data` field
    - Handle 401/token errors with retry (same pattern as api_client.rs `get_oa_info`)
    - Function `sync_templates_to_db(pool: &SqlitePool, items: Vec<ZaloTemplateItem>, synced_at: &str) -> Result<usize, String>`
    - For each template item, parse params into JSON string, insert or ignore on `zalo_template_id` UNIQUE conflict
    - Write `last_synced_at` to a simple key-value table or store in memory; use a new column `synced_at` on the templates table approach: insert a `sync_metadata` row or just return the timestamp. Keep it simple — just track `synced_at` as a local variable, frontend can infer sync status from whether templates exist.
    - Add `sync_and_get_templates(pool, oauth_manager) -> Result<(Vec<Template>, String), String>` that fetches, syncs, returns templates + synced_at timestamp

    **handler.rs** — Business logic:
    - `get_templates(pool: &SqlitePool, tag: Option<&str>) -> Result<Vec<Template>, String>`
      - Query templates from DB, optionally filtered by tag
      - Parse `params` JSON string into `Vec<TemplateParam>`
      - Return sorted by name
    - `sync_and_get_templates(pool: &SqlitePool, oauth_manager: Arc<OAuthManager>) -> Result<(Vec<Template>, SyncResult), String>`
      - Call `sync::fetch_templates_from_zalo`, then `sync::sync_templates_to_db`, then `get_templates(None)`
      - Return templates + SyncResult with count and timestamp
    - `get_contact_lists(pool: &SqlitePool) -> Result<Vec<ContactListInfo>, String>`
      - Query contact lists: `SELECT created_at as name, COUNT(*) as cnt FROM contacts GROUP BY created_at`
      - For each group, get the first row's headers + values using `SELECT name, custom_fields FROM contacts WHERE ... LIMIT 1`
      - Actually simpler: query `SELECT name, custom_fields, created_at FROM contacts ORDER BY created_at DESC` and group by created_at date
      - Return list info with sample first row data

    **mod.rs** — Module exports:
    ```rust
    pub mod models;
    pub mod sync;
    pub mod handler;
    ```
  </action>
  <verify>
    <automated>cargo test --package zalomkt_lib --lib templates:: 2>&1 | findstr /r "test result:"</automated>
  </verify>
  <done>
    All template module tests pass. Template structs parse correctly. Zalo API mock test passes. DB upsert works with UNIQUE constraint.
  </done>
</task>

<task type="auto">
  <name>task 2: create Tauri commands and wire into app</name>
  <files>
    src-tauri/src/commands/templates_commands.rs,
    src-tauri/src/commands/mod.rs,
    src-tauri/src/lib.rs,
    src-tauri/src/zalo/mod.rs
  </files>
  <action>
    Create Tauri commands that wrap the template handler functions, following the established pattern from `contacts_commands.rs`:

    **templates_commands.rs:**
    ```rust
    use std::sync::Arc;
    use tauri::State;
    use sqlx::SqlitePool;
    use crate::auth::SessionManager;
    use crate::templates;
    use crate::zalo::oauth::OAuthManager;

    #[tauri::command]
    pub async fn get_templates(
        pool: State<'_, SqlitePool>,
        session_manager: State<'_, SessionManager>,
        token: String,
        tag: Option<String>,
    ) -> Result<Vec<templates::models::Template>, String> {
        session_manager.validate_session(&token).ok_or("Unauthorized")?;
        templates::handler::get_templates(pool.inner(), tag.as_deref()).await
    }

    #[tauri::command]
    pub async fn sync_templates(
        pool: State<'_, SqlitePool>,
        session_manager: State<'_, SessionManager>,
        oauth_manager: State<'_, Arc<OAuthManager>>,
        token: String,
    ) -> Result<(Vec<templates::models::Template>, templates::models::SyncResult), String> {
        session_manager.validate_session(&token).ok_or("Unauthorized")?;
        templates::handler::sync_and_get_templates(pool.inner(), oauth_manager.inner().clone()).await
    }

    #[tauri::command]
    pub async fn get_contact_lists(
        pool: State<'_, SqlitePool>,
        session_manager: State<'_, SessionManager>,
        token: String,
    ) -> Result<Vec<templates::models::ContactListInfo>, String> {
        session_manager.validate_session(&token).ok_or("Unauthorized")?;
        templates::handler::get_contact_lists(pool.inner()).await
    }
    ```

    **Wire in commands/mod.rs:**
    Add `pub mod templates_commands;`

    **Wire in lib.rs:**
    - Add `mod templates;` after `mod contacts;`
    - Register commands in `invoke_handler`: `commands::templates_commands::get_templates,` `commands::templates_commands::sync_templates,` `commands::templates_commands::get_contact_lists,`

    **Wire in zalo/mod.rs:**
    No changes needed — `api_client.rs` and `oauth` are already accessible.

    Do NOT add `tauri_plugin_dialog` or other plugins — template module uses only existing dependencies (reqwest, sqlx, serde, serde_json).

    **Add `last_synced_at` column to templates table:**
    Since templates table already exists in `001_initial.sql`, create a new migration file `002_sync_metadata.sql`:
    ```sql
    -- Track when templates were last synced from Zalo API
    CREATE TABLE IF NOT EXISTS sync_metadata (
        key TEXT PRIMARY KEY,
        value TEXT NOT NULL,
        updated_at TEXT DEFAULT (datetime('now'))
    );
    
    INSERT OR IGNORE INTO sync_metadata (key, value) VALUES ('templates_last_synced_at', '1970-01-01T00:00:00Z');
    ```
    This allows querying sync status without altering the existing templates table.
    Also add a helper function in the handler to read/write sync timestamp.

    Do NOT add new Rust dependencies — reqwest and serde/serde_json are already in Cargo.toml.
  </action>
  <verify>
    <automated>cargo build 2>&1 | findstr /r "^error"</automated>
  </verify>
  <done>
    `cargo build` passes with no errors. All three commands registered. New migration file created. Module structure follows contacts pattern.
  </done>
</task>

</tasks>

<verification>
1. `cargo build` passes cleanly (no new dependency errors)
2. `cargo test` passes (all existing tests + new template tests)
3. Migration `002_sync_metadata.sql` exists and runs successfully
4. Template module structure matches existing contacts module pattern
5. All three commands are registered in lib.rs invoke_handler
</verification>

<success_criteria>
- Rust backend compiles and all tests pass
- Templates module is wired into the app with sync, query, and contact list commands
- Sync metadata migration creates `sync_metadata` table for tracking last sync time
- Commands follow established session validation pattern
</success_criteria>

<output>
After completion, create `.planning/phases/03-template-integration/03-template-integration-01-SUMMARY.md`
</output>
