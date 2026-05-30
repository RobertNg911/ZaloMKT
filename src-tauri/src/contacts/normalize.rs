pub fn normalize_phone(input: &str) -> Option<String> {
    let digits: String = input.chars().filter(|c| c.is_ascii_digit()).collect();

    if digits.is_empty() {
        return None;
    }

    let normalized = if digits.starts_with('0') && digits.len() >= 10 {
        format!("84{}", &digits[1..])
    } else if digits.starts_with("84") && digits.len() >= 11 {
        digits
    } else {
        digits
    };

    if normalized.len() == 11 || normalized.len() == 12 {
        Some(normalized)
    } else {
        None
    }
}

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
