use std::collections::HashSet;
use std::fs::File;
use std::path::Path;
use csv::ReaderBuilder;
use calamine::{open_workbook, Reader, Xlsx, Data};
use crate::contacts::models::*;
use crate::contacts::normalize::normalize_phone;

const PHONE_HEADERS: &[&str] = &["phone", "số điện thoại", "sdt", "điện thoại", "mobile", "tel", "phone number", "di động"];
const NAME_HEADERS: &[&str] = &["name", "tên", "họ tên", "full name", "fullname", "hoten", "họ và tên"];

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

fn cell_to_string(cell: &Data) -> String {
    match cell {
        Data::String(s) => s.clone(),
        Data::Float(f) => f.to_string(),
        Data::Int(i) => i.to_string(),
        Data::DateTime(dt) => dt.to_string(),
        Data::DateTimeIso(s) => s.clone(),
        Data::DurationIso(s) => s.clone(),
        Data::Bool(b) => b.to_string(),
        Data::Empty => String::new(),
        Data::Error(e) => format!("error:{}", e),
    }
}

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

pub fn build_preview(
    parsed: ParsedData,
    file_name: String,
    existing_phones: &[String],
    blacklisted_phones: &[String],
) -> PreviewData {
    let detected_phone_column = parsed.phone_column_index.map(|i| parsed.headers[i].clone());
    let detected_name_column = parsed.name_column_index.map(|i| parsed.headers[i].clone());
    let headers = parsed.headers;
    let mut rows = Vec::new();
    let mut seen_in_file = HashSet::new();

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
        headers,
        rows,
        stats,
        file_name,
        detected_phone_column,
        detected_name_column,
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
                ParsedRow { row_number: 2, values: vec!["0987654321".to_string(), "User B".to_string()] },
                ParsedRow { row_number: 3, values: vec!["0912345678".to_string(), "User A dup".to_string()] },
            ],
            phone_column_index: Some(0),
            name_column_index: Some(1),
            custom_field_indices: vec![],
        };

        let preview = build_preview(parsed, "test.csv".to_string(), &[], &[]);
        assert_eq!(preview.stats.total, 3);
        assert_eq!(preview.stats.new, 2);
        assert_eq!(preview.stats.duplicate_file, 1);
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
