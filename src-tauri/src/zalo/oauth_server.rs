use std::thread;
use std::time::Duration;

/// Start the embedded HTTP callback server on localhost:port
/// Listens for exactly 1 HTTP request (from Zalo OAuth redirect)
/// Returns the authorization code on success
/// Times out after 120 seconds
pub fn start_callback_server(port: u16) -> Result<String, String> {
    let addr = format!("127.0.0.1:{}", port);
    let server = tiny_http::Server::http(&addr)
        .map_err(|e| format!("Failed to start callback server on {}: {}", addr, e))?;

    log::info!("OAuth callback server listening on {}", addr);

    // Read exactly one request with timeout
    let deadline = Duration::from_secs(120);
    let start = std::time::Instant::now();

    loop {
        if start.elapsed() > deadline {
            return Err("OAuth authorization timed out".to_string());
        }

        // Try to receive a request with a 1-second timeout per poll
        let remaining = deadline
            .checked_sub(start.elapsed())
            .unwrap_or(Duration::from_secs(1));
        let recv_timeout = std::cmp::min(remaining, Duration::from_secs(1));

        match server.recv_timeout(recv_timeout) {
            Ok(Some(request)) => {
                // Parse the request URL to extract the authorization code
                let url = request.url().to_string();
                let response_text;

                // Check for error query params
                if url.contains("error=") {
                    let error_msg = extract_query_param(&url, "error")
                        .unwrap_or_else(|| "unknown_error".to_string());
                    let error_description = extract_query_param(&url, "error_description")
                        .unwrap_or_else(|| "No description provided".to_string());

                    response_text = format!(
                        "<html><body><h1>Authorization Failed</h1><p>Error: {}</p><p>{}</p></body></html>",
                        error_msg, error_description
                    );

                    // Send response before returning error
                    let response = tiny_http::Response::from_string(response_text)
                        .with_status_code(400);
                    let _ = request.respond(response);

                    return Err(format!("Authorization denied: {} - {}", error_msg, error_description));
                }

                // Extract authorization code
                match extract_query_param(&url, "code") {
                    Some(code) => {
                        response_text = format!(
                            "<html><body><h1>Authorization Complete!</h1><p>You can close this window and return to ZaloMKT.</p></body></html>"
                        );

                        let response = tiny_http::Response::from_string(response_text)
                            .with_status_code(200);
                        let _ = request.respond(response);

                        log::info!("OAuth authorization code captured successfully");
                        return Ok(code);
                    }
                    None => {
                        response_text = format!(
                            "<html><body><h1>Authorization Failed</h1><p>No authorization code received.</p><p>URL: {}</p></body></html>",
                            url
                        );

                        let response = tiny_http::Response::from_string(response_text)
                            .with_status_code(400);
                        let _ = request.respond(response);

                        return Err(format!("No authorization code in callback URL: {}", url));
                    }
                }
            }
            Ok(None) => {
                // Timeout expired, try again (loop will check deadline)
                continue;
            }
            Err(e) => {
                log::error!("Callback server error: {}", e);
                // Continue listening for the next attempt
                thread::sleep(Duration::from_millis(100));
                continue;
            }
        }
    }
}

/// Extract a query parameter value from a URL string
fn extract_query_param(url: &str, param: &str) -> Option<String> {
    // Split on '?' to get query string
    let query = url.split('?').nth(1)?;

    // Split query string on '&' and find the parameter
    for pair in query.split('&') {
        let mut parts = pair.splitn(2, '=');
        let key = parts.next()?;
        let value = parts.next().unwrap_or("");

        if key == param {
            // URL-decode the value
            let decoded = urlencoding::decode(value).ok()?;
            return Some(decoded.to_string());
        }
    }

    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_extract_query_param_simple() {
        let url = "/callback?code=abc123&state=xyz";
        assert_eq!(extract_query_param(url, "code"), Some("abc123".to_string()));
        assert_eq!(extract_query_param(url, "state"), Some("xyz".to_string()));
    }

    #[test]
    fn test_extract_query_param_no_match() {
        let url = "/callback?code=abc123";
        assert_eq!(extract_query_param(url, "nonexistent"), None);
    }

    #[test]
    fn test_extract_query_param_no_query() {
        let url = "/callback";
        assert_eq!(extract_query_param(url, "code"), None);
    }

    #[test]
    fn test_extract_query_param_encoded_value() {
        let url = "/callback?code=abc%20123%26special";
        assert_eq!(
            extract_query_param(url, "code"),
            Some("abc 123&special".to_string())
        );
    }

    #[test]
    fn test_extract_query_param_error() {
        let url = "/callback?error=access_denied&error_description=User%20cancelled";
        assert_eq!(extract_query_param(url, "error"), Some("access_denied".to_string()));
        assert_eq!(
            extract_query_param(url, "error_description"),
            Some("User cancelled".to_string())
        );
    }

    #[test]
    fn test_extract_query_param_multiple_params() {
        let url = "/callback?a=1&code=thecode&b=2";
        assert_eq!(extract_query_param(url, "code"), Some("thecode".to_string()));
    }
}
