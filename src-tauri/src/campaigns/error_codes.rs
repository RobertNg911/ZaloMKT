use std::fmt;

/// Typed Zalo API error with human-readable Vietnamese messages
#[derive(Debug, Clone)]
pub enum ZaloError {
    Success,
    InvalidToken,
    InsufficientBalance,
    DailyQuotaExceeded,
    TemplateQuotaExceeded,
    InvalidPhone,
    NoZaloAccount,
    InvalidTemplate,
    KeywordMismatch(String),
    MissingKeywords(String),
    RateLimitExceeded,
    TimeWindowViolation,
    GeneralApiError(i64, String),
}

impl ZaloError {
    /// Map Zalo error codes and message text to typed errors
    pub fn from_code(code: i64, message: &str) -> Self {
        match code {
            -124 | -201 => ZaloError::InvalidToken,
            -115 | -126 => ZaloError::InsufficientBalance,
            -144 => ZaloError::DailyQuotaExceeded,
            -147 => ZaloError::TemplateQuotaExceeded,
            -32 => ZaloError::RateLimitExceeded,
            0 => ZaloError::Success,
            _ if message.contains("exceeded its daily sending quota") => ZaloError::DailyQuotaExceeded,
            _ if message.contains("invalid phone") || message.contains("SĐT") => ZaloError::InvalidPhone,
            _ if message.contains("no zalo account") || message.contains("chưa có tài khoản") => ZaloError::NoZaloAccount,
            _ if message.contains("rate limit") => ZaloError::RateLimitExceeded,
            _ if message.contains("time") && (message.contains("06-22") || message.contains("06:00")) => ZaloError::TimeWindowViolation,
            _ if message.contains("keyword") && message.contains("required") => ZaloError::MissingKeywords(message.to_string()),
            _ if message.contains("keyword") || message.contains("not match") => ZaloError::KeywordMismatch(message.to_string()),
            _ => ZaloError::GeneralApiError(code, message.to_string()),
        }
    }

    /// Human-readable Vietnamese error message for display in frontend
    pub fn user_message(&self) -> String {
        match self {
            ZaloError::Success => "Gửi tin thành công.".to_string(),
            ZaloError::InvalidToken => "Kết nối Zalo OA không hợp lệ. Vui lòng vào Cài đặt để kết nối lại.".to_string(),
            ZaloError::InsufficientBalance => "Tài khoản ZBS không đủ số dư để gửi tin. Vui lòng nạp thêm.".to_string(),
            ZaloError::DailyQuotaExceeded => "Đã vượt quá hạn mức gửi tin trong ngày. Vui lòng thử lại vào ngày mai.".to_string(),
            ZaloError::TemplateQuotaExceeded => "Đã vượt quá hạn mức gửi tin cho mẫu này trong ngày.".to_string(),
            ZaloError::InvalidPhone => "Số điện thoại không hợp lệ hoặc không đúng định dạng.".to_string(),
            ZaloError::NoZaloAccount => "Số điện thoại chưa có tài khoản Zalo.".to_string(),
            ZaloError::InvalidTemplate => "Mẫu tin không hợp lệ hoặc đã bị xóa.".to_string(),
            ZaloError::KeywordMismatch(detail) => format!("Thông số gửi tin không khớp với mẫu: {}", detail),
            ZaloError::MissingKeywords(detail) => format!("Thiếu thông số bắt buộc: {}", detail),
            ZaloError::RateLimitExceeded => "Đã vượt quá tốc độ gửi tin cho phép. Hệ thống sẽ tự động điều chỉnh.".to_string(),
            ZaloError::TimeWindowViolation => "Chỉ được gửi tin trong khoảng 06:00-22:00 (giờ Việt Nam).".to_string(),
            ZaloError::GeneralApiError(code, msg) => format!("Lỗi Zalo ({}) : {}", code, msg),
        }
    }
}

impl fmt::Display for ZaloError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.user_message())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_zalo_error_daily_quota_exceeded() {
        let err = ZaloError::from_code(-144, "exceeded daily sending quota");
        match err {
            ZaloError::DailyQuotaExceeded => {},
            _ => panic!("Expected DailyQuotaExceeded, got {:?}", err),
        }
        assert!(err.user_message().contains("hạn mức"));
    }

    #[test]
    fn test_zalo_error_invalid_token() {
        let err = ZaloError::from_code(-201, "Invalid access token");
        match err {
            ZaloError::InvalidToken => {},
            _ => panic!("Expected InvalidToken, got {:?}", err),
        }
        assert!(err.user_message().contains("kết nối lại"));
    }

    #[test]
    fn test_zalo_error_rate_limit() {
        let err = ZaloError::from_code(-32, "rate limit exceeded");
        match err {
            ZaloError::RateLimitExceeded => {},
            _ => panic!("Expected RateLimitExceeded, got {:?}", err),
        }
    }

    #[test]
    fn test_zalo_error_unknown_code() {
        let err = ZaloError::from_code(-999, "Some unknown error");
        match err {
            ZaloError::GeneralApiError(-999, _) => {},
            _ => panic!("Expected GeneralApiError(-999, _), got {:?}", err),
        }
    }

    #[test]
    fn test_zalo_error_success() {
        let err = ZaloError::from_code(0, "Success");
        match err {
            ZaloError::Success => {},
            _ => panic!("Expected Success, got {:?}", err),
        }
    }

    #[test]
    fn test_zalo_error_user_message_invalid_token() {
        let err = ZaloError::InvalidToken;
        let msg = err.user_message();
        assert!(msg.contains("kết nối lại"), "Message should contain 'kết nối lại': {}", msg);
    }

    #[test]
    fn test_zalo_error_user_message_insufficient_balance() {
        let err = ZaloError::InsufficientBalance;
        let msg = err.user_message();
        assert!(msg.contains("nạp thêm"), "Message should contain 'nạp thêm': {}", msg);
    }

    #[test]
    fn test_zalo_error_user_message_general_api() {
        let err = ZaloError::GeneralApiError(500, "Server error".to_string());
        let msg = err.user_message();
        assert!(msg.contains("500"), "Should contain error code: {}", msg);
        assert!(msg.contains("Server error"), "Should contain message: {}", msg);
    }

    #[test]
    fn test_zalo_error_display() {
        let err = ZaloError::DailyQuotaExceeded;
        let display = format!("{}", err);
        assert!(display.contains("hạn mức"), "Display should contain Vietnamese: {}", display);
    }

    #[test]
    fn test_zalo_error_message_based_daily_quota() {
        // Test message-based matching for daily quota
        let err = ZaloError::from_code(-1, "OA has exceeded its daily sending quota");
        match err {
            ZaloError::DailyQuotaExceeded => {},
            _ => panic!("Expected DailyQuotaExceeded from message, got {:?}", err),
        }
    }

    #[test]
    fn test_zalo_error_message_based_invalid_phone_sdt() {
        let err = ZaloError::from_code(-1, "SĐT không hợp lệ");
        match err {
            ZaloError::InvalidPhone => {},
            _ => panic!("Expected InvalidPhone from 'SĐT', got {:?}", err),
        }
    }

    #[test]
    fn test_zalo_error_message_based_no_zalo_account() {
        let err = ZaloError::from_code(-1, "chưa có tài khoản Zalo");
        match err {
            ZaloError::NoZaloAccount => {},
            _ => panic!("Expected NoZaloAccount, got {:?}", err),
        }
    }

    #[test]
    fn test_zalo_error_message_based_time_window() {
        let err = ZaloError::from_code(-1, "time 06-22");
        match err {
            ZaloError::TimeWindowViolation => {},
            _ => panic!("Expected TimeWindowViolation, got {:?}", err),
        }
    }

    #[test]
    fn test_zalo_error_message_based_missing_keywords() {
        let err = ZaloError::from_code(-1, "keyword is required");
        match err {
            ZaloError::MissingKeywords(_) => {},
            _ => panic!("Expected MissingKeywords, got {:?}", err),
        }
    }

    #[test]
    fn test_zalo_error_message_based_keyword_mismatch() {
        let err = ZaloError::from_code(-1, "keyword not match");
        match err {
            ZaloError::KeywordMismatch(_) => {},
            _ => panic!("Expected KeywordMismatch, got {:?}", err),
        }
    }

    #[test]
    fn test_zalo_error_invalid_phone() {
        let err = ZaloError::from_code(-1, "invalid phone number");
        match err {
            ZaloError::InvalidPhone => {},
            _ => panic!("Expected InvalidPhone, got {:?}", err),
        }
    }

    #[test]
    fn test_zalo_error_invalid_template() {
        let err = ZaloError::InvalidTemplate;
        let msg = err.user_message();
        assert!(msg.contains("Mẫu tin"), "Message should contain 'Mẫu tin': {}", msg);
    }
}
