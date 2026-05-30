use sqlx::SqlitePool;
use crate::contacts::models::*;
use crate::contacts::import::{self, parse_import_file};
use crate::contacts::normalize::normalize_phone;

pub async fn preview_import(
    pool: &SqlitePool,
    file_path: &str,
    file_name: &str,
) -> Result<PreviewData, String> {
    let parsed = parse_import_file(file_path)?;

    let existing_phones: Vec<String> = sqlx::query_scalar(
        "SELECT phone FROM contacts WHERE is_blacklisted = 0"
    )
    .fetch_all(pool)
    .await
    .map_err(|e| format!("DB error: {}", e))?;

    let blacklisted_phones: Vec<String> = sqlx::query_scalar(
        "SELECT phone FROM contacts WHERE is_blacklisted = 1"
    )
    .fetch_all(pool)
    .await
    .map_err(|e| format!("DB error: {}", e))?;

    Ok(import::build_preview(parsed, file_name.to_string(), &existing_phones, &blacklisted_phones))
}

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
                perform_insert(pool, row).await?;
                result.imported += 1;
            }
            RowStatus::Blacklisted => {
                if options.skip_blacklisted {
                    result.skipped_blacklisted += 1;
                    continue;
                }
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
    let _ = row;
    None
}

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

pub async fn add_to_blacklist(pool: &SqlitePool, phone: &str, reason: Option<&str>) -> Result<(), String> {
    let normalized = normalize_phone(phone)
        .ok_or_else(|| format!("Invalid phone number: {}", phone))?;

    let existing: Option<ContactRow> = sqlx::query_as(
        "SELECT id, phone, name, custom_fields, is_blacklisted, blacklist_reason, created_at, updated_at FROM contacts WHERE phone = ?"
    )
    .bind(&normalized)
    .fetch_optional(pool)
    .await
    .map_err(|e| format!("DB error: {}", e))?;

    if let Some(contact) = existing {
        sqlx::query("UPDATE contacts SET is_blacklisted = 1, blacklist_reason = ?, updated_at = datetime('now') WHERE id = ?")
            .bind(reason)
            .bind(contact.id)
            .execute(pool)
            .await
            .map_err(|e| format!("DB error: {}", e))?;
    } else {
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

pub async fn import_blacklist_csv(
    pool: &SqlitePool,
    file_path: &str,
) -> Result<ImportResult, String> {
    let parsed = parse_import_file(file_path)?;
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
