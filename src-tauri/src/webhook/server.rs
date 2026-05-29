use std::sync::Arc;
use std::thread;
use sqlx::SqlitePool;
use tiny_http::{Server, Response};
use tokio::runtime::Runtime;
use crate::webhook::handler;

/// Default port for the webhook server
/// Uses a different port than the OAuth callback (9199)
const DEFAULT_PORT: u16 = 9200;

/// Start the persistent webhook server in a background thread.
/// Reads env var ZALO_WEBHOOK_PORT (default 9200).
/// Reads env var ZALO_SECRET_KEY for MAC verification.
/// Runs until the process exits (thread abandoned on app close).
pub fn start_webhook_server(pool: SqlitePool) {
    let port = std::env::var("ZALO_WEBHOOK_PORT")
        .ok()
        .and_then(|p| p.parse::<u16>().ok())
        .unwrap_or(DEFAULT_PORT);

    let secret_key = std::env::var("ZALO_SECRET_KEY")
        .unwrap_or_default();

    if secret_key.is_empty() {
        log::warn!("ZALO_SECRET_KEY not set. Webhook MAC verification disabled - events will be accepted without signature check.");
    }

    let addr = format!("127.0.0.1:{}", port);
    let server = match Server::http(&addr) {
        Ok(s) => {
            log::info!("Webhook server listening on {} path /webhook", addr);
            s
        }
        Err(e) => {
            log::error!("Failed to start webhook server on {}: {}", addr, e);
            return;
        }
    };

    let server = Arc::new(server);
    let pool = Arc::new(pool);
    // Create a tokio runtime for async operations (sqlx queries) called from std threads
    let rt = Arc::new(Runtime::new().expect("Failed to create tokio runtime for webhook server"));

    thread::spawn(move || {
        loop {
            match server.recv() {
                Ok(request) => {
                    let secret = secret_key.clone();
                    let pool_ref = pool.clone();
                    let rt_handle = rt.handle().clone();

                    thread::spawn(move || {
                        // Handle each request in its own thread so the server
                        // can continue accepting new connections
                        handle_request(request, pool_ref, &secret, rt_handle);
                    });
                }
                Err(e) => {
                    log::error!("Webhook server error: {}", e);
                    // Brief sleep to avoid busy-loop on persistent errors
                    thread::sleep(std::time::Duration::from_millis(100));
                }
            }
        }
    });
}

fn handle_request(
    mut request: tiny_http::Request,
    pool: Arc<SqlitePool>,
    secret_key: &str,
    rt: tokio::runtime::Handle,
) {
    let url = request.url().to_string();
    let method = request.method().as_str().to_string();

    // Only accept POST /webhook
    if method != "POST" || url != "/webhook" {
        let response = Response::from_string("Not Found")
            .with_status_code(404);
        let _ = request.respond(response);
        return;
    }

    // Read the raw body for MAC verification
    let mut body = Vec::new();
    if let Err(e) = request.as_reader().read_to_end(&mut body) {
        log::error!("Failed to read webhook body: {}", e);
        // Always return 200 per Zalo requirement (5s timeout)
        let response = Response::from_string("OK").with_status_code(200);
        let _ = request.respond(response);
        return;
    }

    // MAC verification
    if !secret_key.is_empty() {
        let signature_header = request.headers().iter()
            .find(|h| h.field.as_str().to_string().to_lowercase() == "x-zevent-signature")
            .map(|h| h.value.as_str().to_string());

        match signature_header {
            Some(sig) => {
                if !verify_mac(&body, secret_key, &sig) {
                    log::warn!("Webhook MAC verification failed - rejecting event");
                    let response = Response::from_string("Unauthorized")
                        .with_status_code(401);
                    let _ = request.respond(response);
                    return;
                }
            }
            None => {
                log::warn!("Webhook missing x-zevent-signature header - rejecting");
                let response = Response::from_string("Unauthorized")
                    .with_status_code(401);
                let _ = request.respond(response);
                return;
            }
        }
    }

    // Process the event using block_on since this is a std thread (not tokio)
    let body_str = String::from_utf8_lossy(&body).to_string();
    let result = rt.block_on(handler::process_webhook_event(&pool, &body_str));

    if let Err(e) = result {
        // Log error but always return 200
        log::error!("Webhook processing error (event still accepted): {}", e);
    }

    // Always respond 200 within 5s per Zalo requirement
    let response = Response::from_string("OK").with_status_code(200);
    let _ = request.respond(response);
}

/// Verify HMAC-SHA256 signature of request body
fn verify_mac(body: &[u8], secret: &str, signature: &str) -> bool {
    use hmac::{Hmac, Mac};
    use sha2::Sha256;

    let mut mac = match Hmac::<Sha256>::new_from_slice(secret.as_bytes()) {
        Ok(m) => m,
        Err(_) => return false,
    };
    mac.update(body);

    // Decode the hex-encoded signature and verify
    match hex::decode(signature) {
        Ok(sig_bytes) => mac.verify_slice(&sig_bytes).is_ok(),
        Err(_) => false,
    }
}
