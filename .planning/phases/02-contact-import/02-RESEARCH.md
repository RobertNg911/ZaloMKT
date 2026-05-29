# Phase 2: Contact Import - Research

**Completed:** 2026-05-29  
**Depth:** Level 2 — Standard Research  

## Research Questions

1. How to parse CSV files in Rust? (csv crate)
2. How to parse Excel .xlsx files in Rust? (calamine crate)
3. How to use Tauri's native file dialog for file selection?
4. Phone number normalization patterns for Vietnam/Zalo format
5. Tauri plugin architecture for dialog plugin

---

## 1. CSV Parsing: `csv` crate v1.4.0

**Crate:** `csv = "1.4"` (crates.io, by BurntSushi)  
**MSRV:** 1.73  
**Downloads:** 185M+  

### Key Capabilities
- Fast streaming CSV reader with serde deserialization support
- Supports flexible quoting, escaping, and delimiter configuration
- `csv::Reader` reads from any `io::Read` source (file, bytes, etc.)
- `csv::ReaderBuilder` for custom delimiters, flexible headers, etc.
- Serde deserialization via `deserialize()` on each record into typed structs
- `StringRecord` and `ByteRecord` for raw/byte-level access
- Flexible header handling: first row as headers, or custom headers

### Usage Pattern for Import
```rust
use csv::ReaderBuilder;
use std::fs::File;

let file = File::open("contacts.csv")?;
let mut reader = ReaderBuilder::new()
    .has_headers(true)
    .flexible(true)   // Allow rows with varying column counts
    .from_reader(file);

// Get headers for auto-detection
let headers = reader.headers()?.clone();
for header in headers.iter() {
    println!("Column: {}", header);
}

// Read records
for result in reader.records() {
    let record = result?;
    let phone = record.get(0).unwrap_or("");
    let name = record.get(1).unwrap_or("");
}
```

### Why csv over alternatives
- **csv crate**: De facto standard, serde integration, 185M+ downloads
- **polars**: Too heavy for <1K contact files, designed for dataframes
- **Manual parsing**: Error-prone, edge cases with quoting/escaping

---

## 2. Excel Parsing: `calamine` crate v0.35.0

**Crate:** `calamine = "0.35"` (crates.io, by tafia)  
**MSRV:** 1.83  
**Downloads:** 8M+  

### Key Capabilities
- Pure Rust — no system dependencies (no need for Microsoft Office or libxls)
- Supports `xls`, `xlsx`, `xlsm`, `xlsb`, `xla`, `xlam`, `ods`
- Read-only library (no write support — not needed for import)
- Lazy loading for xlsx/xlsb (memory efficient for large sheets)
- `chrono` feature for date/time deserialization
- `open_workbook_auto()` for runtime file type detection
- `Data` enum types: String, Float, Int, DateTime, Bool, Error, Empty

### Usage Pattern for Import
```rust
use calamine::{open_workbook, Reader, Xlsx, Data};

let mut workbook: Xlsx<_> = open_workbook("contacts.xlsx")?;
let sheet_name = workbook.sheet_names().first().cloned()
    .ok_or("No sheets found")?;

if let Ok(range) = workbook.worksheet_range(&sheet_name) {
    let mut rows = range.rows();
    
    // First row = headers
    if let Some(header_row) = rows.next() {
        for cell in header_row {
            match cell {
                Data::String(s) => println!("Header: {}", s),
                _ => println!("Header: {:?}", cell),
            }
        }
    }
    
    // Data rows
    for row in rows {
        for cell in row {
            match cell {
                Data::String(s) => {/* use string value */},
                Data::Float(f) => {/* format as string */},
                Data::Int(i) => {/* format as string */},
                Data::Empty => {/* skip */},
                _ => {/* handle other types */},
            }
        }
    }
}
```

### File Size Consideration
- calamine is 1.5x faster than ClosedXML (C#) and openpyxl (Python) based on benchmarks with 1M-row datasets
- For <1K contact files, performance is irrelevant — both csv and calamine parse in milliseconds

### Why calamine over alternatives
- **calamine**: Pure Rust, no native dependencies, fast, supports both xls and xlsx
- **rust_xlsxwriter**: Write-only (not useful for reading)
- **xlsx-rs**: Less maintained, fewer features

---

## 3. Tauri v2 Dialog Plugin (File Picker)

**Plugin:** `@tauri-apps/plugin-dialog` (v2)  

### Installation
```bash
npm install @tauri-apps/plugin-dialog
cargo add tauri-plugin-dialog
```

### Rust Registration
```rust
// In lib.rs .plugin() chain
tauri::Builder::default()
    .plugin(tauri_plugin_dialog::init())
    // ...
```

### Capabilities
In `src-tauri/capabilities/default.json`:
```json
{
  "identifier": "default",
  "windows": ["main"],
  "permissions": [
    "dialog:allow-open"
  ]
}
```

### Frontend Usage (for file picker)
```typescript
import { open } from '@tauri-apps/plugin-dialog';

const file = await open({
  multiple: false,
  directory: false,
  filters: [{
    name: 'Contact Files',
    extensions: ['csv', 'xlsx', 'xls']
  }]
});
// Returns file path as string, or null if cancelled
```

### Rust Backend Usage
```rust
use tauri_plugin_dialog::DialogExt;

// From a Tauri command (needs app handle)
let file_path = app.dialog()
    .file()
    .add_filter("Contact Files", &["csv", "xlsx", "xls"])
    .blocking_pick_file();
```

### Why frontend-side picker
- CONTEXT.md specifies Tauri's native file dialog
- Frontend-side `open()` from plugin-dialog returns the path
- Path can be passed to a Rust Tauri command for parsing
- This keeps UI feedback in the frontend (loading states, preview rendering)

---

## 4. Phone Number Normalization (Vietnam/Zalo Format)

### Zalo Phone Number Format
Zalo uses the Vietnamese mobile format: `84` + 9 digits (no leading + or 0)

| Input Format | Example | Normalized |
|---|---|---|
| Local (0xxx) | 0912345678 | 84912345678 |
| National (84xxx) | 84912345678 | 84912345678 |
| International (+84xxx) | +84912345678 | 84912345678 |
| With dashes | 0912-345-678 | 84912345678 |
| With spaces | 0912 345 678 | 84912345678 |
| Landline (028...) | 02812345678 | 842812345678 |

### Normalization Algorithm
```rust
pub fn normalize_phone(input: &str) -> Option<String> {
    // Step 1: Strip all non-digit characters (spaces, dashes, dots, parens)
    let digits: String = input.chars().filter(|c| c.is_ascii_digit()).collect();
    
    if digits.is_empty() {
        return None;
    }
    
    // Step 2: Normalize prefix
    let normalized = if digits.starts_with("84") && digits.len() >= 11 {
        // Already in 84 format — just ensure correct length
        digits
    } else if digits.starts_with("0") && digits.len() >= 10 {
        // Local format: replace leading 0 with 84
        format!("84{}", &digits[1..])
    } else if digits.starts_with("84") && digits.len() == 12 {
        // 84 + full number with extra leading digit, trim
        digits  // e.g., "84123456789" might be overflow
    } else {
        // Unrecognized format — try as-is
        digits
    };
    
    // Step 3: Validate length
    // Vietnamese phone numbers: 84 + 9 digits = 11 digits (mobile)
    // or 84 + 10 digits = 12 digits (some landlines)
    if normalized.len() == 11 || normalized.len() == 12 {
        Some(normalized)
    } else {
        None  // Invalid phone number
    }
}
```

### Edge Cases
- Empty/invalid input → return None (flagged as invalid)
- Short numbers (< 10 digits after stripping) → invalid
- Very long numbers (> 13 digits) → likely not a phone number
- Already normalized numbers → pass through unchanged
- Performance: < 1ms per number, trivial for <1K contacts

---

## 5. Project-Specific Architecture Integration

### File Parsing Flow
```
User clicks "Import" → File dialog (frontend plugin-dialog)
  → Returns file path
  → Frontend calls Rust command: preview_import(file_path)
  → Rust detects format by extension:
      .csv → csv crate reader
      .xlsx/.xls → calamine reader
  → Returns PreviewData { headers: Vec<String>, rows: Vec<PreviewRow>, stats: PreviewStats }
  → Frontend renders preview table
  → User confirms → Rust command: confirm_import(file_path, options)
  → Normalize phones, dedup, check blacklist, INSERT contacts
  → Returns ImportResult { imported, skipped, duplicates }
```

### Rust Module Structure
```
src-tauri/src/
  contacts/
    mod.rs        — Module declarations, re-exports
    import.rs     — CSV/Excel parsing, preview, confirm import
    normalize.rs  — Phone number normalization
    handler.rs    — Business logic (dedup, blacklist check, insert)
  commands/
    mod.rs        — Add contacts_commands module
    contacts_commands.rs — Tauri command handlers
```

### New Tauri Commands
- `preview_import(file_path: String)` → PreviewData
- `confirm_import(file_path: String, options: ImportOptions)` → ImportResult
- `get_contacts(filter: Option<String>, page: usize)` → ContactList
- `get_blacklist()` → BlacklistEntry[]
- `add_to_blacklist(phone: String, reason: Option<String>)` → ()
- `remove_from_blacklist(phone: String)` → ()
- `import_blacklist(file_path: String)` → ImportResult

### Frontend Pages/Components
- `src/pages/Contacts.tsx` — Main contacts page with All Contacts / Blacklist tabs
- `src/components/ImportWizard.tsx` — Step-by-step import wizard
- `src/components/ContactTable.tsx` — Searchable, sortable contact table
- `src/components/BlacklistPanel.tsx` — Blacklist management UI

---

## 6. Dependencies to Add

### Cargo.toml additions
```toml
csv = "1.4"
calamine = "0.35"
tauri-plugin-dialog = "2"
```

### npm additions
```json
"@tauri-apps/plugin-dialog": "^2"
```

---

## Validation Architecture

### Test Strategy
1. **Unit tests (Rust)**: Phone normalization, dedup logic, blacklist checks
2. **Integration tests (Rust)**: CSV parsing, Excel parsing, import pipeline
3. **E2E tests (manual)**: Full wizard flow, file dialog, preview, confirm

### Key Test Cases
- Normalize: "0912345678" → "84912345678"
- Normalize: "+84 91 234 5678" → "84912345678"
- Normalize: "12345" → None (too short)
- Dedup: Two identical phones in same file → second flagged
- Dedup: Phone matching existing DB contact → flagged
- Blacklist: Phone in blacklist → flagged in preview
- CSV: UTF-8 with BOM headers
- CSV: Flexible column order
- Excel: Sheet with multiple sheets → read first sheet
- Excel: Empty cells → treated as null/empty strings

---

**Research Confidence:** High  
**Risk Level:** Low — csv and calamine are mature, well-documented crates. Phone normalization is straightforward string manipulation.
