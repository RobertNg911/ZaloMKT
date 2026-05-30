use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum RowStatus {
    New,
    DuplicateDb,
    DuplicateFile,
    Blacklisted,
    Invalid,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PreviewRow {
    pub row_number: usize,
    pub values: Vec<String>,
    pub phone: Option<String>,
    pub name: Option<String>,
    pub original_phone: Option<String>,
    pub status: RowStatus,
    pub invalid_reason: Option<String>,
}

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

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ImportOptions {
    pub skip_duplicates: bool,
    pub skip_blacklisted: bool,
    pub phone_column: Option<String>,
    pub name_column: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ImportResult {
    pub imported: usize,
    pub skipped_duplicates: usize,
    pub skipped_blacklisted: usize,
    pub invalid: usize,
    pub errors: Vec<String>,
}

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

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BlacklistEntry {
    pub id: i64,
    pub phone: String,
    pub name: Option<String>,
    pub reason: Option<String>,
    pub created_at: String,
}
