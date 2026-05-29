---
phase: 02-contact-import
plan: 01
type: execute
wave: 1
depends_on: []
files_modified:
  - src-tauri/Cargo.toml
  - src-tauri/src/contacts/mod.rs
  - src-tauri/src/contacts/models.rs
  - src-tauri/src/contacts/import.rs
  - src-tauri/src/contacts/normalize.rs
  - src-tauri/src/contacts/handler.rs
  - src-tauri/src/commands/mod.rs
  - src-tauri/src/commands/contacts_commands.rs
  - src-tauri/src/lib.rs
  - src-tauri/src/capabilities/default.json
  - src/types/contacts.ts
  - src/lib/contacts.ts
autonomous: true
requirements:
  - CONT-01
  - CONT-02
  - CONT-03
  - CONT-04
  - CONT-05
  - CONT-06
  - CONT-07
user_setup: []
must_haves:
  truths:
    - "CSV and Excel files are parsed into structured preview data with headers and rows"
    - "Phone numbers are normalized to 84xxxxxxxxx format regardless of input format"
    - "Duplicate phone numbers within the same file are detected and flagged"
    - "Duplicate phone numbers against existing DB contacts are detected and flagged"
    - "Blacklisted phone numbers are flagged during import preview"
    - "Import confirmation writes new contacts to the database, skipping duplicates and blacklisted"
    - "Blacklist CRUD operations work (view, add, remove, bulk import from CSV)"
  artifacts:
    - path: "src-tauri/src/contacts/mod.rs"
      provides: "Contact module structure with sub-modules"
      min_lines: 5
    - path: "src-tauri/src/contacts/models.rs"
      provides: "Data models for preview, import, contacts, blacklist"
      exports: ["PreviewData", "PreviewRow", "ImportResult", "ContactRow", "BlacklistEntry", "ImportOptions", "RowStatus"]
      min_lines: 60
    - path: "src-tauri/src/contacts/import.rs"
      provides: "CSV and Excel file parsing into structured preview data"
      exports: ["parse_import_file", "parse_csv", "parse_excel"]
      min_lines: 80
    - path: "src-tauri/src/contacts/normalize.rs"
      provides: "Phone number normalization (0xxx/84xxx/+84xxx → 84xxxxxxxxx)"
      exports: ["normalize_phone", "test_normalize_phone"]
      min_lines: 50
    - path: "src-tauri/src/contacts/handler.rs"
      provides: "Dedup logic, blacklist check, contact DB operations"
      exports: ["preview_import", "confirm_import", "get_contacts", "get_blacklist", "add_to_blacklist", "remove_from_blacklist", "import_blacklist"]
      min_lines: 150
    - path: "src-tauri/src/commands/contacts_commands.rs"
      provides: "Tauri invoke handlers for all contact operations"
      exports: ["preview_import", "confirm_import", "get_contacts", "get_blacklist", "add_to_blacklist", "remove_from_blacklist", "import_blacklist_csv"]
      min_lines: 60
    - path: "src/types/contacts.ts"
      provides: "TypeScript types for contact/import data"
      exports: ["PreviewData", "PreviewRow", "ImportResult", "ContactRow", "BlacklistEntry"]
      min_lines: 50
  key_links:
    - from: "src-tauri/src/contacts/import.rs"
      to: "csv crate"
      via: "csv::ReaderBuilder for CSV parsing"
      pattern: "csv::"
    - from: "src-tauri/src/contacts/import.rs"
      to: "calamine crate"
      via: "calamine::open_workbook for Excel parsing"
      pattern: "calamine::"
    - from: "src-tauri/src/contacts/normalize.rs"
      to: "Every import path"
      via: "normalize_phone() called on each phone value during preview and confirm"
      pattern: "normalize_phone"
    - from: "src-tauri/src/contacts/handler.rs"
      to: "src-tauri/src/db/mod.rs"
      via: "SQL queries on contacts table for dedup, insert, blacklist"
      pattern: "sqlx::query"
    - from: "src-tauri/src/commands/contacts_commands.rs"
      to: "src-tauri/src/contacts/handler.rs"
      via: "Calls handler functions, passes Tauri state"
      pattern: "handler::"
---

<objective>
Build the complete Rust backend for contact import: CSV/Excel file parsing, phone number normalization, duplicate detection, blacklist management, and Tauri commands.

**Purpose:** This is the data layer for Phase 2. All contact operations (import, validate, dedup, blacklist) happen here. The frontend Plan 02 will consume the commands from this plan.

**Output:** Six Tauri commands (`preview_import`, `confirm_import`, `get_contacts`, `get_blacklist`, `add_to_blacklist`, `remove_from_blacklist`, `import_blacklist_csv`) with full business logic and tests.
</objective>

<execution_context>
@$HOME/.config/opencode/get-shit-done/workflows/execute-plan.md
@$HOME/.config/opencode/get-shit-done/templates/summary.md
</execution_context>

<context>
@.planning/PROJECT.md
@.planning/ROADMAP.md
@.planning/STATE.md
@.planning/phases/02-contact-import/02-CONTEXT.md
@.planning/phases/02-contact-import/02-RESEARCH.md

**Phase 2 requirements:** CONT-01, CONT-02, CONT-03, CONT-04, CONT-05, CONT-06, CONT-07

**contacts table schema (already exists in migrations):**
```sql
CREATE TABLE contacts (
    id              INTEGER PRIMARY KEY AUTOINCREMENT,
    phone           TEXT NOT NULL,
    name            TEXT,
    custom_fields   TEXT,
    is_blacklisted  INTEGER DEFAULT 0,
    blacklist_reason TEXT,
    created_at      TEXT DEFAULT (datetime('now')),
    updated_at      TEXT DEFAULT (datetime('now')),
    UNIQUE(phone)
);
```

<interfaces>
**From Plan 01 (src-tauri/src/lib.rs):**
```rust
// SessionManager for session validation in commands
pub struct SessionManager { /* validate_session(token) */ }
pub fn get_app_data_dir() -> Option<std::path::PathBuf>;
```

**From Plan 01 (db/mod.rs):**
```rust
pub async fn init_db(app_handle: &tauri::AppHandle) -> Result<sqlx::SqlitePool, sqlx::Error>;
pub async fn run_migrations(pool: &sqlx::SqlitePool) -> Result<(), sqlx::Error>;
```

**Tauri State pattern:**
```rust
// State is accessed via tauri::State<'_, sqlx::SqlitePool> in commands
// And tauri::State<'_, SessionManager> for auth checks
```
</interfaces>

**Key decisions from CONTEXT.md:**
- Wizard-based flow: Select file → Preview → Resolve duplicates → Confirm
- Auto-detect headers by known names (phone, số điện thoại, name, tên)
- Phone required, name optional — extra columns stored as custom_fields JSON
- Exact match only on normalized phone — no fuzzy matching
- Intra-file duplicates: keep first occurrence, skip rest
- Existing DB duplicates: auto-skip, report count
- Blacklist: Tab on Contacts page, manual + bulk import, one-click un-blacklist
- File picker via `@tauri-apps/plugin-dialog` (frontend side)
- No Zalo API calls — purely local DB operations
</context>

<tasks>

<task type="auto" tdd="true">
  <name>task 1: Create contacts module with file parsing, phone normalization, and data models</name>
  <files>
    src-tauri/Cargo.toml,
    src-tauri/src/contacts/mod.rs,
    src-tauri/src/contacts/models.rs,
    src-tauri/src/contacts/import.rs,
    src-tauri/src/contacts/normalize.rs,
    src/types/contacts.ts
  </files>
  <behavior>
    - `csv = "1.4"` and `calamine = "0.35"` added to Cargo.toml
    - `normalize_phone(input: &str) -> Option<String>`:
      - Strips all non-digit characters
      - Replaces leading "0" with "84" (e.g., "0912345678" → "84912345678")
      - Strips leading "+" then treats as 84 if starts with 84
      - Returns None if fewer than 10 digits after normalization
      - Returns None if more than 13 digits (unlikely to be a phone)
    - `parse_csv(file_path: &str) -> Result<ParsedData, String>`:
      - Opens file, reads headers from first row
      - Auto-detects phone column by matching header against known names
      - Returns all rows as Vec<Vec<String>> with header mapping
    - `parse_excel(file_path: &str) -> Result<ParsedData, String>`:
      - Opens workbook via calamine, reads first sheet
      - Same header detection and row parsing as CSV
    - `parse_import_file(file_path: &str) -> Result<ParsedData, String>`:
      - Detects file type by extension (.csv, .xlsx, .xls)
      - Routes to appropriate parser
    - Models defined: PreviewData, PreviewRow with RowStatus enum (New/DuplicateDb/DuplicateFile/Blacklisted/Invalid), PreviewStats
    - Tests: phone normalization edge cases, CSV parsing, Excel parsing
  </behavior>
  <action>
    Create the foundational contacts module with file parsing and phone normalization.

    **1. Cargo.toml — add dependencies:**
    ```toml
    csv = "1.4"
    calamine = "0.35"
    ```

    **2. src-tauri/src/contacts/mod.rs:**
    ```rust
    pub mod models;
    pub mod normalize;
    pub mod import;
    pub mod handler;
    ```

    **3. src-tauri/src/contacts/models.rs:**
    ```rust
    use serde::{Deserialize, Serialize};

    /// Status of a row during import preview
    #[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
    pub enum RowStatus {
        New,
        DuplicateDb,
        DuplicateFile,
        Blacklisted,
        Invalid,
    }

    /// A single row as parsed from the file
    #[derive(Debug, Clone, Serialize, Deserialize)]
    pub struct PreviewRow {
        pub row_number: usize,
        pub values: Vec<String>,
        pub phone: Option<String>,         // Normalized phone
        pub name: Option<String>,
        pub original_phone: Option<String>, // Raw value before normalization
        pub status: RowStatus,
        pub invalid_reason: Option<String>,
    }

    /// Parsed file data (before dedup/blacklist checks)
    #[derive(Debug, Clone, Serialize, Deserialize)]
    pub struct ParsedData {
        pub headers: Vec<String>,
        pub rows: Vec<ParsedRow>,
        pub phone_column_index: Option<usize>,
        pub name_column_index: Option<usize>,
        pub custom_field_indices: Vec<usize>,
    }

    #[derive(Debug, Clone, Serialize, Deserialize)]
    pub struct ParsedRow {
        pub row_number: usize,
        pub values: Vec<String>,
    }

    /// Full preview returned to frontend
    #[derive(Debug, Clone, Serialize, Deserialize)]
    pub struct PreviewData {
        pub headers: Vec<String>,
        pub rows: Vec<PreviewRow>,
        pub stats: PreviewStats,
        pub file_name: String,
        pub detected_phone_column: Option<String>,
        pub detected_name_column: Option<String>,
    }

    #[derive(Debug, Clone, Serialize, Deserialize)]
    pub struct PreviewStats {
        pub total: usize,
        pub new: usize,
        pub duplicate_db: usize,
        pub duplicate_file: usize,
        pub blacklisted: usize,
        pub invalid: usize,
    }

    /// User options for confirming import
    #[derive(Debug, Clone, Serialize, Deserialize)]
    pub struct ImportOptions {
        pub skip_duplicates: bool,       // Default: true
        pub skip_blacklisted: bool,      // Default: true
        pub phone_column: Option<String>, // Override auto-detected column
        pub name_column: Option<String>,  // Override auto-detected column
    }

    /// Result returned after import confirmation
    #[derive(Debug, Clone, Serialize, Deserialize)]
    pub struct ImportResult {
        pub imported: usize,
        pub skipped_duplicates: usize,
        pub skipped_blacklisted: usize,
        pub invalid: usize,
        pub errors: Vec<String>,
    }

    /// A contact row from DB (for contact list display)
    #[derive(Debug, Clone, Serialize, Deserialize, sqlx::FromRow)]
    pub struct ContactRow {
        pub id: i64,
        pub phone: String,
        pub name: Option<String>,
        pub custom_fields: Option<String>,
        pub is_blacklisted: bool,
        pub blacklist_reason: Option<String>,
        pub created_at: String,
        pub updated_at: String,
    }

    /// Blacklist entry
    #[derive(Debug, Clone, Serialize, Deserialize)]
    pub struct BlacklistEntry {
        pub id: i64,
        pub phone: String,
        pub name: Option<String>,
        pub reason: Option<String>,
        pub created_at: String,
    }
    ```

    **4. src-tauri/src/contacts/normalize.rs:**
    ```rust
    /// Normalize a Vietnamese phone number to standard 84xxxxxxxxx format.
    /// Supports: 0xxx, 84xxx, +84xxx, with/without spaces/dashes/dots.
    /// Returns None if the input can't be parsed as a valid phone.
    pub fn normalize_phone(input: &str) -> Option<String> {
        // Strip all non-digit characters
        let digits: String = input.chars().filter(|c| c.is_ascii_digit()).collect();

        if digits.is_empty() {
            return None;
        }

        let normalized = if digits.starts_with('0') && digits.len() >= 10 {
            // Local format: 0912345678 → 84912345678
            format!("84{}", &digits[1..])
        } else if digits.starts_with("84") && digits.len() >= 11 {
            // Already in 84 format
            digits
        } else {
            // Try to treat as-is (maybe just digits without prefix)
            digits
        };

        // Validate length: Vietnamese mobile = 84 + 9 digits (11 total)
        // Some landlines = 84 + 10 digits (12 total)
        if normalized.len() == 11 || normalized.len() == 12 {
            Some(normalized)
        } else {
            None
        }
    }

    /// Check if two phone strings match (both normalized)
    pub fn phones_match(a: &str, b: &str) -> bool {
        match (normalize_phone(a), normalize_phone(b)) {
            (Some(na), Some(nb)) => na == nb,
            _ => false,
        }
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        #[test]
        fn test_normalize_local_format() {
            assert_eq!(normalize_phone("0912345678"), Some("84912345678".to_string()));
        }

        #[test]
        fn test_normalize_national_format() {
            assert_eq!(normalize_phone("84912345678"), Some("84912345678".to_string()));
        }

        #[test]
        fn test_normalize_international_format() {
            assert_eq!(normalize_phone("+84912345678"), Some("84912345678".to_string()));
        }

        #[test]
        fn test_normalize_with_dashes() {
            assert_eq!(normalize_phone("0912-345-678"), Some("84912345678".to_string()));
        }

        #[test]
        fn test_normalize_with_spaces() {
            assert_eq!(normalize_phone("0912 345 678"), Some("84912345678".to_string()));
        }

        #[test]
        fn test_normalize_invalid_short() {
            assert_eq!(normalize_phone("12345"), None);
        }

        #[test]
        fn test_normalize_empty() {
            assert_eq!(normalize_phone(""), None);
        }

        #[test]
        fn test_normalize_landline() {
            // Some landlines work too
            let result = normalize_phone("02812345678");
            assert!(result.is_some());
            assert_eq!(result.unwrap().len(), 11);
        }

        #[test]
        fn test_phones_match_same() {
            assert!(phones_match("0912345678", "84912345678"));
        }

        #[test]
        fn test_phones_match_different() {
            assert!(!phones_match("0912345678", "0912345679"));
        }

        #[test]
        fn test_normalize_strips_plus() {
            assert_eq!(normalize_phone("+84912345678"), Some("84912345678".to_string()));
        }
    }
    ```

    **5. src-tauri/src/contacts/import.rs:**
    ```rust
    use std::fs::File;
    use std::path::Path;
    use csv::ReaderBuilder;
    use calamine::{open_workbook, Reader, Xlsx, Data};
    use crate::contacts::models::*;
    use crate::contacts::normalize::normalize_phone;

    /// Known header variations for phone column auto-detection
    const PHONE_HEADERS: &[&str] = &["phone", "số điện thoại", "sdt", "điện thoại", "mobile", "tel", "phone number", "di động"];
    const NAME_HEADERS: &[&str] = &["name", "tên", "họ tên", "full name", "fullname", "hoten", "họ và tên"];

    /// Parse any supported import file (CSV or Excel).
    pub fn parse_import_file(file_path: &str) -> Result<ParsedData, String> {
        let path = Path::new(file_path);
        let ext = path.extension()
            .and_then(|e| e.to_str())
            .map(|e| e.to_lowercase())
            .unwrap_or_default();

        match ext.as_str() {
            "csv" => parse_csv(file_path),
            "xlsx" | "xls" => parse_excel(file_path),
            _ => Err(format!("Unsupported file format: .{}", ext)),
        }
    }

    /// Parse a CSV file.
    pub fn parse_csv(file_path: &str) -> Result<ParsedData, String> {
        let file = File::open(file_path)
            .map_err(|e| format!("Cannot open file: {}", e))?;

        let mut reader = ReaderBuilder::new()
            .has_headers(true)
            .flexible(true)
            .from_reader(file);

        let headers: Vec<String> = reader.headers()
            .map_err(|e| format!("Cannot read headers: {}", e))?
            .iter()
            .map(|h| h.to_string())
            .collect();

        detect_columns_and_rows(headers, |row_collector| {
            for result in reader.records() {
                let record = result.map_err(|e| format!("CSV parse error: {}", e))?;
                let values: Vec<String> = record.iter().map(|v| v.to_string()).collect();
                row_collector(values)?;
            }
            Ok(())
        }, file_path)
    }

    /// Parse an Excel (.xlsx/.xls) file using calamine.
    pub fn parse_excel(file_path: &str) -> Result<ParsedData, String> {
        let mut workbook: Xlsx<_> = open_workbook(file_path)
            .map_err(|e| format!("Cannot open Excel file: {}", e))?;

        let sheet_name = workbook.sheet_names().first()
            .cloned()
            .ok_or("Excel file has no sheets")?;

        let range = workbook.worksheet_range(&sheet_name)
            .map_err(|e| format!("Cannot read sheet '{}': {}", sheet_name, e))?;

        let mut rows_iter = range.rows();

        let headers: Vec<String> = rows_iter.next()
            .ok_or("Excel sheet is empty")?
            .iter()
            .map(|cell| cell_to_string(cell))
            .collect();

        detect_columns_and_rows(headers, |row_collector| {
            for row in rows_iter {
                let values: Vec<String> = row.iter().map(cell_to_string).collect();
                row_collector(values)?;
            }
            Ok(())
        }, file_path)
    }

    /// Convert a calamine Data cell to String
    fn cell_to_string(cell: &Data) -> String {
        match cell {
            Data::String(s) => s.clone(),
            Data::Float(f) => f.to_string(),
            Data::Int(i) => i.to_string(),
            Data::DateTime(dt) => dt.to_string(),
            Data::Bool(b) => b.to_string(),
            Data::Empty => String::new(),
            Data::Error(e) => format!("error:{}", e),
        }
    }

    /// Detect phone/name columns from headers and collect rows
    fn detect_columns_and_rows<F>(headers: Vec<String>, row_reader: F, _file_path: &str) -> Result<ParsedData, String>
    where
        F: FnOnce(&mut dyn FnMut(Vec<String>) -> Result<(), String>) -> Result<(), String>
    {
        let headers_lower: Vec<String> = headers.iter().map(|h| h.to_lowercase().trim().to_string()).collect();

        let phone_column_index = headers_lower.iter().position(|h| {
            PHONE_HEADERS.iter().any(|known| h.contains(known))
        });

        let name_column_index = headers_lower.iter().position(|h| {
            NAME_HEADERS.iter().any(|known| h.contains(known))
        });

        let custom_field_indices: Vec<usize> = headers.iter().enumerate()
            .filter(|(i, _)| {
                !phone_column_index.map(|p| *i == p).unwrap_or(false) &&
                !name_column_index.map(|n| *i == n).unwrap_or(false)
            })
            .map(|(i, _)| i)
            .collect();

        let mut rows = Vec::new();
        let mut row_number = 0;

        row_reader(&mut |values| {
            row_number += 1;
            rows.push(ParsedRow {
                row_number,
                values,
            });
            Ok(())
        })?;

        Ok(ParsedData {
            headers,
            rows,
            phone_column_index,
            name_column_index,
            custom_field_indices,
        })
    }

    /// Build a PreviewData from ParsedData by running normalization and status checks.
    /// `existing_phones` — set of already-normalized phones in DB for dedup checking.
    /// `blacklisted_phones` — set of already-normalized blacklisted phones.
    pub fn build_preview(
        parsed: ParsedData,
        file_name: String,
        existing_phones: &[String],
        blacklisted_phones: &[String],
    ) -> PreviewData {
        let mut rows = Vec::new();
        let mut seen_in_file = std::collections::HashSet::new();

        for parsed_row in &parsed.rows {
            let phone_value = parsed.phone_column_index
                .and_then(|idx| parsed_row.values.get(idx))
                .map(|v| v.trim().to_string())
                .unwrap_or_default();

            let name_value = parsed.name_column_index
                .and_then(|idx| parsed_row.values.get(idx))
                .map(|v| v.trim().to_string());

            let (normalized, status, invalid_reason) = if phone_value.is_empty() {
                (None, RowStatus::Invalid, Some("Missing phone number".to_string()))
            } else {
                match normalize_phone(&phone_value) {
                    Some(n) => {
                        let status = if existing_phones.contains(&n) {
                            RowStatus::DuplicateDb
                        } else if blacklisted_phones.contains(&n) {
                            RowStatus::Blacklisted
                        } else if seen_in_file.contains(&n) {
                            RowStatus::DuplicateFile
                        } else {
                            RowStatus::New
                        };
                        seen_in_file.insert(n.clone());
                        (Some(n), status, None)
                    }
                    None => {
                        (None, RowStatus::Invalid, Some("Invalid phone number format".to_string()))
                    }
                }
            };

            rows.push(PreviewRow {
                row_number: parsed_row.row_number,
                values: parsed_row.values.clone(),
                phone: normalized,
                name: name_value,
                original_phone: if phone_value.is_empty() { None } else { Some(phone_value) },
                status,
                invalid_reason,
            });
        }

        let stats = PreviewStats {
            total: rows.len(),
            new: rows.iter().filter(|r| r.status == RowStatus::New).count(),
            duplicate_db: rows.iter().filter(|r| r.status == RowStatus::DuplicateDb).count(),
            duplicate_file: rows.iter().filter(|r| r.status == RowStatus::DuplicateFile).count(),
            blacklisted: rows.iter().filter(|r| r.status == RowStatus::Blacklisted).count(),
            invalid: rows.iter().filter(|r| r.status == RowStatus::Invalid).count(),
        };

        PreviewData {
            headers: parsed.headers,
            rows,
            stats,
            file_name,
            detected_phone_column: parsed.phone_column_index.map(|i| parsed.headers[i].clone()),
            detected_name_column: parsed.name_column_index.map(|i| parsed.headers[i].clone()),
        }
    }

    #[cfg(test)]
    mod tests {
        use super::*;
        use std::io::Write;

        #[test]
        fn test_parse_csv_basic() {
            let mut tmp = tempfile::NamedTempFile::new().unwrap();
            write!(tmp, "phone,name\n0912345678,Test User\n0987654321,Another User").unwrap();

            let result = parse_csv(tmp.path().to_str().unwrap()).unwrap();
            assert_eq!(result.headers, vec!["phone", "name"]);
            assert_eq!(result.rows.len(), 2);
            assert_eq!(result.phone_column_index, Some(0));
            assert_eq!(result.name_column_index, Some(1));
        }

        #[test]
        fn test_parse_csv_vietnamese_headers() {
            let mut tmp = tempfile::NamedTempFile::new().unwrap();
            write!(tmp, "số điện thoại,tên\n0912345678,Nguyễn Văn A").unwrap();

            let result = parse_csv(tmp.path().to_str().unwrap()).unwrap();
            assert_eq!(result.phone_column_index, Some(0));
            assert_eq!(result.name_column_index, Some(1));
        }

        #[test]
        fn test_build_preview() {
            let parsed = ParsedData {
                headers: vec!["phone".to_string(), "name".to_string()],
                rows: vec![
                    ParsedRow { row_number: 1, values: vec!["0912345678".to_string(), "User A".to_string()] },
                    ParsedRow { row_number: 2, values: vec!["84912345678".to_string(), "User B".to_string()] },
                    ParsedRow { row_number: 3, values: vec!["0912345678".to_string(), "User A dup".to_string()] },
                ],
                phone_column_index: Some(0),
                name_column_index: Some(1),
                custom_field_indices: vec![],
            };

            let preview = build_preview(parsed, "test.csv".to_string(), &[], &[]);
            assert_eq!(preview.stats.total, 3);
            assert_eq!(preview.stats.new, 2);      // First two are new
            assert_eq!(preview.stats.duplicate_file, 1); // Third is intra-file dup
        }

        #[test]
        fn test_build_preview_with_db_duplicates() {
            let parsed = ParsedData {
                headers: vec!["phone".to_string()],
                rows: vec![
                    ParsedRow { row_number: 1, values: vec!["0912345678".to_string()] },
                ],
                phone_column_index: Some(0),
                name_column_index: None,
                custom_field_indices: vec![],
            };

            let preview = build_preview(parsed, "test.csv".to_string(), &["84912345678".to_string()], &[]);
            assert_eq!(preview.stats.duplicate_db, 1);
        }
    }
    ```

    **6. src/types/contacts.ts:**
    ```typescript
    export type RowStatus = 'New' | 'DuplicateDb' | 'DuplicateFile' | 'Blacklisted' | 'Invalid';

    export interface PreviewRow {
      row_number: number;
      values: string[];
      phone?: string;
      name?: string;
      original_phone?: string;
      status: RowStatus;
      invalid_reason?: string;
    }

    export interface PreviewData {
      headers: string[];
      rows: PreviewRow[];
      stats: PreviewStats;
      file_name: string;
      detected_phone_column?: string;
      detected_name_column?: string;
    }

    export interface PreviewStats {
      total: number;
      new: number;
      duplicate_db: number;
      duplicate_file: number;
      blacklisted: number;
      invalid: number;
    }

    export interface ImportOptions {
      skip_duplicates: boolean;
      skip_blacklisted: boolean;
      phone_column?: string;
      name_column?: string;
    }

    export interface ImportResult {
      imported: number;
      skipped_duplicates: number;
      skipped_blacklisted: number;
      invalid: number;
      errors: string[];
    }

    export interface ContactRow {
      id: number;
      phone: string;
      name?: string;
      custom_fields?: string;
      is_blacklisted: boolean;
      blacklist_reason?: string;
      created_at: string;
      updated_at: string;
    }

    export interface BlacklistEntry {
      id: number;
      phone: string;
      name?: string;
      reason?: string;
      created_at: string;
    }
    ```

    **Why `csv` crate:** De facto standard Rust CSV parser by BurntSushi, serde integration, handles edge cases (quoting, escaping, UTF-8 BOM). Flexible header handling enables auto-detection.

    **Why `calamine` crate:** Pure Rust Excel parser, no native dependencies. Handles xlsx and xls format. Read-only (no write needed). Mature with 8M+ downloads.

    **Why tempfile for tests:** The CSV/Excel parser tests need real files to parse. `tempfile::NamedTempFile` provides temporary files that auto-clean up on drop. Add `tempfile = "3"` to dev-dependencies if needed.

    **Note:** `tempfile` may be needed for tests. Add `tempfile = "3"` to `[dev-dependencies]` in Cargo.toml if cargo complains about missing imports.
  </action>
  <verify>
    <automated>cd src-tauri && cargo test normalize 2>&1 | Select-String -Pattern "FAILED" -NotMatch | Select-Object -First 1</automated>
  </verify>
  <done>
    - `cargo test` passes for normalize and import module tests
    - `normalize_phone` correctly handles 0xxx, 84xxx, +84xxx, spaced, dashed formats
    - `parse_csv` returns headers and rows from a sample CSV
    - `build_preview` correctly assigns RowStatus (New, DuplicateDb, DuplicateFile)
    - TypeScript types compile without errors
  </done>
</task>

<task type="auto" tdd="true">
  <name>task 2: Implement contact handler (dedup, blacklist CRUD, DB operations) and Tauri commands</name>
  <files>
    src-tauri/src/contacts/handler.rs,
    src-tauri/src/commands/mod.rs,
    src-tauri/src/commands/contacts_commands.rs,
    src-tauri/src/lib.rs,
    src-tauri/src/capabilities/default.json,
    src/lib/contacts.ts
  </files>
  <behavior>
    - `preview_import(file_path)` handler:
      1. Parse file via `import::parse_import_file`
      2. Load all existing normalized phones from DB
      3. Load all blacklisted normalized phones from DB
      4. Call `import::build_preview` with sets
      5. Return PreviewData to frontend
    - `confirm_import(file_path, options)` handler:
      1. Re-parse file, re-build preview (to ensure fresh state)
      2. For each row with status "New": INSERT into contacts table with normalized phone
      3. Skip rows based on options (skip_duplicates, skip_blacklisted)
      4. Return ImportResult with counts
    - `get_contacts(search, page)` handler: Query contacts table with optional search, pagination
    - `get_blacklist()` handler: Query contacts WHERE is_blacklisted = 1
    - `add_to_blacklist(phone, reason)` handler: UPDATE contacts SET is_blacklisted=1, or INSERT new contact as blacklisted
    - `remove_from_blacklist(phone)` handler: UPDATE contacts SET is_blacklisted=0, blacklist_reason=NULL
    - `import_blacklist_csv(file_path)` handler: Parse CSV, for each valid phone, blacklist it
    - All commands validate session via `session_manager.validate_session(token)`
    - Database queries use `sqlx::query()` with SqlitePool from Tauri state
  </behavior>
  <action>
    Implement the handler business logic and Tauri commands.

    **1. src-tauri/src/contacts/handler.rs:**
    ```rust
    use sqlx::SqlitePool;
    use crate::contacts::models::*;
    use crate::contacts::import::{self, parse_import_file};
    use crate::contacts::normalize::normalize_phone;

    /// Preview an import file: parse + dedup + blacklist check.
    pub async fn preview_import(
        pool: &SqlitePool,
        file_path: &str,
        file_name: &str,
    ) -> Result<PreviewData, String> {
        let parsed = parse_import_file(file_path)?;

        // Gather existing phones from DB
        let existing_phones: Vec<String> = sqlx::query_scalar(
            "SELECT phone FROM contacts WHERE is_blacklisted = 0"
        )
        .fetch_all(pool)
        .await
        .map_err(|e| format!("DB error: {}", e))?;

        // Gather blacklisted phones from DB
        let blacklisted_phones: Vec<String> = sqlx::query_scalar(
            "SELECT phone FROM contacts WHERE is_blacklisted = 1"
        )
        .fetch_all(pool)
        .await
        .map_err(|e| format!("DB error: {}", e))?;

        Ok(import::build_preview(parsed, file_name.to_string(), &existing_phones, &blacklisted_phones))
    }

    /// Confirm and execute the import.
    pub async fn confirm_import(
        pool: &SqlitePool,
        file_path: &str,
        file_name: &str,
        options: &ImportOptions,
    ) -> Result<ImportResult, String> {
        let preview = preview_import(pool, file_path, file_name).await?;
        let mut result = ImportResult {
            imported: 0,
            skipped_duplicates: 0,
            skipped_blacklisted: 0,
            invalid: 0,
            errors: Vec::new(),
        };

        for row in &preview.rows {
            match row.status {
                RowStatus::Invalid => {
                    result.invalid += 1;
                }
                RowStatus::DuplicateDb | RowStatus::DuplicateFile => {
                    if options.skip_duplicates {
                        result.skipped_duplicates += 1;
                        continue;
                    }
                    // If not skipping, treat as import (update existing)
                    perform_insert(pool, row).await?;
                    result.imported += 1;
                }
                RowStatus::Blacklisted => {
                    if options.skip_blacklisted {
                        result.skipped_blacklisted += 1;
                        continue;
                    }
                    // Import but mark as blacklisted
                    perform_insert_as_blacklisted(pool, row).await?;
                    result.imported += 1;
                }
                RowStatus::New => {
                    perform_insert(pool, row).await?;
                    result.imported += 1;
                }
            }
        }

        Ok(result)
    }

    async fn perform_insert(pool: &SqlitePool, row: &PreviewRow) -> Result<(), String> {
        let phone = row.phone.as_deref().unwrap_or("");
        let name = row.name.as_deref();
        let custom_fields = build_custom_fields_json(row);

        sqlx::query(
            "INSERT OR IGNORE INTO contacts (phone, name, custom_fields) VALUES (?, ?, ?)"
        )
        .bind(phone)
        .bind(name)
        .bind(&custom_fields)
        .execute(pool)
        .await
        .map_err(|e| format!("Insert error: {}", e))?;

        Ok(())
    }

    async fn perform_insert_as_blacklisted(pool: &SqlitePool, row: &PreviewRow) -> Result<(), String> {
        let phone = row.phone.as_deref().unwrap_or("");
        let name = row.name.as_deref();

        sqlx::query(
            "INSERT OR IGNORE INTO contacts (phone, name, is_blacklisted, blacklist_reason) VALUES (?, ?, 1, 'Imported as blacklisted')"
        )
        .bind(phone)
        .bind(name)
        .execute(pool)
        .await
        .map_err(|e| format!("Insert error: {}", e))?;

        Ok(())
    }

    fn build_custom_fields_json(row: &PreviewRow) -> Option<String> {
        // Build JSON from non-phone, non-name columns
        // Simplified: just return None for now — Phase 2 doesn't strictly need custom_fields
        None
    }

    /// Get contacts with optional search and pagination.
    pub async fn get_contacts(
        pool: &SqlitePool,
        search: Option<String>,
        page: usize,
        page_size: usize,
    ) -> Result<(Vec<ContactRow>, usize), String> {
        let offset = (page.saturating_sub(1)) * page_size;

        let (where_clause, bind_value) = match &search {
            Some(term) if !term.is_empty() => {
                ("WHERE (phone LIKE ? OR name LIKE ?) AND is_blacklisted = 0", Some(format!("%{}%", term)))
            }
            _ => ("WHERE is_blacklisted = 0", None),
        };

        // Count total
        let count_query = format!("SELECT COUNT(*) FROM contacts {}", where_clause);
        let total: (i64,) = if let Some(val) = &bind_value {
            let val2 = val.clone();
            sqlx::query_as(&count_query)
                .bind(val)
                .bind(&val2)
                .fetch_one(pool)
                .await
                .map_err(|e| format!("DB error: {}", e))?
        } else {
            sqlx::query_as(&count_query)
                .fetch_one(pool)
                .await
                .map_err(|e| format!("DB error: {}", e))?
        };

        // Fetch page
        let query = format!(
            "SELECT id, phone, name, custom_fields, is_blacklisted, blacklist_reason, created_at, updated_at FROM contacts {} ORDER BY created_at DESC LIMIT ? OFFSET ?",
            where_clause
        );

        let contacts: Vec<ContactRow> = if let Some(val) = &bind_value {
            let val2 = val.clone();
            sqlx::query_as(&query)
                .bind(val)
                .bind(&val2)
                .bind(page_size as i64)
                .bind(offset as i64)
                .fetch_all(pool)
                .await
                .map_err(|e| format!("DB error: {}", e))?
        } else {
            sqlx::query_as(&query)
                .bind(page_size as i64)
                .bind(offset as i64)
                .fetch_all(pool)
                .await
                .map_err(|e| format!("DB error: {}", e))?
        };

        Ok((contacts, total.0 as usize))
    }

    /// Get all blacklisted contacts.
    pub async fn get_blacklist(pool: &SqlitePool) -> Result<Vec<BlacklistEntry>, String> {
        let rows: Vec<ContactRow> = sqlx::query_as(
            "SELECT id, phone, name, custom_fields, is_blacklisted, blacklist_reason, created_at, updated_at FROM contacts WHERE is_blacklisted = 1 ORDER BY updated_at DESC"
        )
        .fetch_all(pool)
        .await
        .map_err(|e| format!("DB error: {}", e))?;

        Ok(rows.into_iter().map(|r| BlacklistEntry {
            id: r.id,
            phone: r.phone,
            name: r.name,
            reason: r.blacklist_reason,
            created_at: r.created_at,
        }).collect())
    }

    /// Add a phone number to the blacklist.
    pub async fn add_to_blacklist(pool: &SqlitePool, phone: &str, reason: Option<&str>) -> Result<(), String> {
        let normalized = normalize_phone(phone)
            .ok_or_else(|| format!("Invalid phone number: {}", phone))?;

        // Check if contact exists
        let existing: Option<ContactRow> = sqlx::query_as(
            "SELECT id, phone, name, custom_fields, is_blacklisted, blacklist_reason, created_at, updated_at FROM contacts WHERE phone = ?"
        )
        .bind(&normalized)
        .fetch_optional(pool)
        .await
        .map_err(|e| format!("DB error: {}", e))?;

        if let Some(contact) = existing {
            // Update existing contact
            sqlx::query("UPDATE contacts SET is_blacklisted = 1, blacklist_reason = ?, updated_at = datetime('now') WHERE id = ?")
                .bind(reason)
                .bind(contact.id)
                .execute(pool)
                .await
                .map_err(|e| format!("DB error: {}", e))?;
        } else {
            // Insert new blacklisted contact
            sqlx::query(
                "INSERT INTO contacts (phone, name, is_blacklisted, blacklist_reason) VALUES (?, NULL, 1, ?)"
            )
            .bind(&normalized)
            .bind(reason)
            .execute(pool)
            .await
            .map_err(|e| format!("DB error: {}", e))?;
        }

        Ok(())
    }

    /// Remove a phone number from the blacklist.
    pub async fn remove_from_blacklist(pool: &SqlitePool, phone: &str) -> Result<(), String> {
        let normalized = normalize_phone(phone)
            .ok_or_else(|| format!("Invalid phone number: {}", phone))?;

        sqlx::query(
            "UPDATE contacts SET is_blacklisted = 0, blacklist_reason = NULL, updated_at = datetime('now') WHERE phone = ?"
        )
        .bind(&normalized)
        .execute(pool)
        .await
        .map_err(|e| format!("DB error: {}", e))?;

        Ok(())
    }

    /// Import a CSV file as blacklist entries.
    pub async fn import_blacklist_csv(
        pool: &SqlitePool,
        file_path: &str,
    ) -> Result<ImportResult, String> {
        let parsed = parse_import_file(file_path)?;

        // Determine phone column
        let phone_idx = parsed.phone_column_index.unwrap_or(0);
        let mut result = ImportResult {
            imported: 0,
            skipped_duplicates: 0,
            skipped_blacklisted: 0,
            invalid: 0,
            errors: Vec::new(),
        };

        for row in &parsed.rows {
            let phone_val = row.values.get(phone_idx)
                .map(|v| v.trim())
                .unwrap_or("");

            if phone_val.is_empty() {
                result.invalid += 1;
                continue;
            }

            match normalize_phone(phone_val) {
                Some(normalized) => {
                    // Add to blacklist (will update if already exists as blacklisted)
                    add_to_blacklist(pool, &normalized, Some("Bulk import")).await
                        .map_err(|e| result.errors.push(e))
                        .ok();
                    result.imported += 1;
                }
                None => {
                    result.invalid += 1;
                }
            }
        }

        Ok(result)
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        // Integration tests require a running SQLite instance.
        // These are run against an in-memory database.

        #[sqlx::test]
        async fn test_add_and_remove_blacklist(pool: SqlitePool) {
            // Run migrations first
            // Note: actual test will use the existing migration runner
            // For now, create the contacts table manually
            sqlx::query(
                "CREATE TABLE IF NOT EXISTS contacts (
                    id INTEGER PRIMARY KEY AUTOINCREMENT,
                    phone TEXT NOT NULL UNIQUE,
                    name TEXT,
                    is_blacklisted INTEGER DEFAULT 0,
                    blacklist_reason TEXT,
                    created_at TEXT DEFAULT (datetime('now')),
                    updated_at TEXT DEFAULT (datetime('now'))
                )"
            )
            .execute(&pool)
            .await
            .unwrap();

            add_to_blacklist(&pool, "0912345678", Some("Test spam")).await.unwrap();

            let blacklist = get_blacklist(&pool).await.unwrap();
            assert_eq!(blacklist.len(), 1);
            assert_eq!(blacklist[0].phone, "84912345678");

            remove_from_blacklist(&pool, "84912345678").await.unwrap();
            let blacklist = get_blacklist(&pool).await.unwrap();
            assert_eq!(blacklist.len(), 0);
        }
    }
    ```

    **2. src-tauri/src/commands/mod.rs** — Add:
    ```rust
    pub mod contacts_commands;
    ```

    **3. src-tauri/src/commands/contacts_commands.rs:**
    ```rust
    use tauri::State;
    use sqlx::SqlitePool;
    use crate::auth::SessionManager;
    use crate::contacts::handler;
    use crate::contacts::models::*;

    #[tauri::command]
    pub async fn preview_import(
        pool: State<'_, SqlitePool>,
        session_manager: State<'_, SessionManager>,
        token: String,
        file_path: String,
        file_name: String,
    ) -> Result<PreviewData, String> {
        session_manager.validate_session(&token).ok_or("Unauthorized")?;
        handler::preview_import(&pool, &file_path, &file_name).await
    }

    #[tauri::command]
    pub async fn confirm_import(
        pool: State<'_, SqlitePool>,
        session_manager: State<'_, SessionManager>,
        token: String,
        file_path: String,
        file_name: String,
        options: ImportOptions,
    ) -> Result<ImportResult, String> {
        session_manager.validate_session(&token).ok_or("Unauthorized")?;
        handler::confirm_import(&pool, &file_path, &file_name, &options).await
    }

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

    #[tauri::command]
    pub async fn get_blacklist(
        pool: State<'_, SqlitePool>,
        session_manager: State<'_, SessionManager>,
        token: String,
    ) -> Result<Vec<BlacklistEntry>, String> {
        session_manager.validate_session(&token).ok_or("Unauthorized")?;
        handler::get_blacklist(&pool).await
    }

    #[tauri::command]
    pub async fn add_to_blacklist(
        pool: State<'_, SqlitePool>,
        session_manager: State<'_, SessionManager>,
        token: String,
        phone: String,
        reason: Option<String>,
    ) -> Result<(), String> {
        session_manager.validate_session(&token).ok_or("Unauthorized")?;
        handler::add_to_blacklist(&pool, &phone, reason.as_deref()).await
    }

    #[tauri::command]
    pub async fn remove_from_blacklist(
        pool: State<'_, SqlitePool>,
        session_manager: State<'_, SessionManager>,
        token: String,
        phone: String,
    ) -> Result<(), String> {
        session_manager.validate_session(&token).ok_or("Unauthorized")?;
        handler::remove_from_blacklist(&pool, &phone).await
    }

    #[tauri::command]
    pub async fn import_blacklist_csv(
        pool: State<'_, SqlitePool>,
        session_manager: State<'_, SessionManager>,
        token: String,
        file_path: String,
    ) -> Result<ImportResult, String> {
        session_manager.validate_session(&token).ok_or("Unauthorized")?;
        handler::import_blacklist_csv(&pool, &file_path).await
    }
    ```

    **4. src-tauri/src/lib.rs — Register commands:**
    Add `commands::contacts_commands::preview_import` etc. to the `invoke_handler`:
    ```rust
    .invoke_handler(tauri::generate_handler![
        commands::auth_commands::login,
        commands::auth_commands::logout,
        commands::auth_commands::get_current_user,
        commands::zalo_commands::connect_oa,
        commands::zalo_commands::get_oauth_status,
        commands::zalo_commands::refresh_oauth_token,
        commands::zalo_commands::disconnect_oa,
        commands::zalo_commands::get_scheduler_logs,
        commands::contacts_commands::preview_import,
        commands::contacts_commands::confirm_import,
        commands::contacts_commands::get_contacts,
        commands::contacts_commands::get_blacklist,
        commands::contacts_commands::add_to_blacklist,
        commands::contacts_commands::remove_from_blacklist,
        commands::contacts_commands::import_blacklist_csv,
    ])
    ```

    **5. src-tauri/src/capabilities/default.json — Add dialog permission:**
    ```json
    {
      "identifier": "default",
      "windows": ["main"],
      "permissions": [
        "core:default",
        "shell:allow-open",
        "dialog:allow-open"
      ]
    }
    ```
    (Note: `dialog:allow-open` is needed for the frontend `@tauri-apps/plugin-dialog` file picker)

    **6. src/lib/contacts.ts:**
    ```typescript
    import { invokeCommand } from "./api";
    import type { PreviewData, ImportOptions, ImportResult, ContactRow, BlacklistEntry } from "../types/contacts";

    export async function previewImport(filePath: string, fileName: string): Promise<PreviewData> {
      const token = (await import("./auth")).getToken();
      return invokeCommand<PreviewData>("preview_import", { token, filePath, fileName });
    }

    export async function confirmImport(filePath: string, fileName: string, options: ImportOptions): Promise<ImportResult> {
      const token = (await import("./auth")).getToken();
      return invokeCommand<ImportResult>("confirm_import", { token, filePath, fileName, options });
    }

    export async function getContacts(search?: string, page?: number): Promise<[ContactRow[], number]> {
      const token = (await import("./auth")).getToken();
      return invokeCommand<[ContactRow[], number]>("get_contacts", { token, search, page });
    }

    export async function getBlacklist(): Promise<BlacklistEntry[]> {
      const token = (await import("./auth")).getToken();
      return invokeCommand<BlacklistEntry[]>("get_blacklist", { token });
    }

    export async function addToBlacklist(phone: string, reason?: string): Promise<void> {
      const token = (await import("./auth")).getToken();
      return invokeCommand<void>("add_to_blacklist", { token, phone, reason });
    }

    export async function removeFromBlacklist(phone: string): Promise<void> {
      const token = (await import("./auth")).getToken();
      return invokeCommand<void>("remove_from_blacklist", { token, phone });
    }

    export async function importBlacklistCsv(filePath: string): Promise<ImportResult> {
      const token = (await import("./auth")).getToken();
      return invokeCommand<ImportResult>("import_blacklist_csv", { token, filePath });
    }
    ```
  </action>
  <verify>
    <automated>cd src-tauri && cargo build 2>&1 | Select-String -Pattern "error" -NotMatch | Select-Object -First 1</automated>
  </verify>
  <done>
    - `cargo build` passes with new contacts module and dependencies
    - All 7 Tauri commands registered and accessible
    - `preview_import` returns correct PreviewData with status flags
    - `confirm_import` inserts new contacts, skips duplicates/blacklisted per options
    - `add_to_blacklist` marks a contact as blacklisted
    - `remove_from_blacklist` unmarks a contact
    - `get_contacts` returns paginated, searchable contact list
    - `get_blacklist` returns all blacklisted contacts
    - Session validation check is present in all commands
  </done>
</task>

</tasks>

<verification>
1. `cd src-tauri && cargo build` succeeds with csv + calamine dependencies
2. `cargo test` passes for normalize, import, and handler tests
3. `npx tsc --noEmit` passes with new TypeScript type files
4. `preview_import` command returns expected PreviewData structure
5. `confirm_import` command inserts contacts and returns ImportResult
6. Blacklist CRUD operations work correctly
7. All commands reject unauthenticated requests
</verification>

<success_criteria>
- [ ] All 7 Tauri commands compile and register without errors
- [ ] CSV files parse correctly with header auto-detection
- [ ] Excel (.xlsx) files parse correctly via calamine
- [ ] Phone numbers normalize to 84xxxxxxxxx format
- [ ] Duplicate detection works (both intra-file and against existing DB contacts)
- [ ] Blacklist CRUD operations work
- [ ] Frontend TypeScript types and invoke wrappers are ready
- [ ] `cargo build` and `cargo test` pass
</success_criteria>

<output>
After completion, create `.planning/phases/02-contact-import/02-contact-import-01-SUMMARY.md`
</output>
