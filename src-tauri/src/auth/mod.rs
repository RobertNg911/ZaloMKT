pub mod models;
pub mod handlers;

use std::collections::HashMap;
use std::sync::Mutex;
use chrono::{DateTime, Utc};

#[derive(Debug, Clone)]
pub struct Session {
    pub token: String,
    pub user_id: i64,
    pub username: String,
    pub role: String,
    pub created_at: DateTime<Utc>,
    pub last_activity: DateTime<Utc>,
}

pub struct SessionManager {
    sessions: Mutex<HashMap<String, Session>>,
}

impl SessionManager {
    pub fn new() -> Self {
        Self {
            sessions: Mutex::new(HashMap::new()),
        }
    }

    pub fn create_session(
        &self,
        user_id: i64,
        username: String,
        role: String,
    ) -> String {
        let token = uuid::Uuid::new_v4().to_string();
        let now = Utc::now();
        let session = Session {
            token: token.clone(),
            user_id,
            username,
            role,
            created_at: now,
            last_activity: now,
        };

        let mut sessions = self.sessions.lock().unwrap();
        sessions.insert(token.clone(), session);
        token
    }

    pub fn validate_session(&self, token: &str) -> Option<Session> {
        let mut sessions = self.sessions.lock().unwrap();
        let now = Utc::now();

        if let Some(session) = sessions.get(token) {
            // Check if session expired (24h inactivity)
            let duration = now - session.last_activity;
            if duration.num_hours() >= 24 {
                sessions.remove(token);
                return None;
            }
        }

        if let Some(session) = sessions.get_mut(token) {
            session.last_activity = now;
            Some(session.clone())
        } else {
            None
        }
    }

    pub fn invalidate_session(&self, token: &str) {
        let mut sessions = self.sessions.lock().unwrap();
        sessions.remove(token);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_session_create_and_validate() {
        let manager = SessionManager::new();
        let token = manager.create_session(1, "admin".to_string(), "admin".to_string());

        let session = manager.validate_session(&token);
        assert!(session.is_some());
        let session = session.unwrap();
        assert_eq!(session.user_id, 1);
        assert_eq!(session.username, "admin");
        assert_eq!(session.role, "admin");
    }

    #[test]
    fn test_session_invalidate() {
        let manager = SessionManager::new();
        let token = manager.create_session(1, "admin".to_string(), "admin".to_string());

        manager.invalidate_session(&token);
        let session = manager.validate_session(&token);
        assert!(session.is_none());
    }

    #[test]
    fn test_session_invalid_token() {
        let manager = SessionManager::new();
        let session = manager.validate_session("nonexistent-token");
        assert!(session.is_none());
    }

    #[test]
    fn test_multiple_sessions() {
        let manager = SessionManager::new();
        let token1 = manager.create_session(1, "admin".to_string(), "admin".to_string());
        let token2 = manager.create_session(2, "user2".to_string(), "user".to_string());

        let session1 = manager.validate_session(&token1).unwrap();
        let session2 = manager.validate_session(&token2).unwrap();
        assert_eq!(session1.user_id, 1);
        assert_eq!(session2.user_id, 2);
    }

    #[test]
    fn test_session_expiry() {
        let manager = SessionManager::new();
        let token = manager.create_session(1, "admin".to_string(), "admin".to_string());

        // Simulate old last_activity (25 hours ago)
        {
            let mut sessions = manager.sessions.lock().unwrap();
            if let Some(session) = sessions.get_mut(&token) {
                session.last_activity = Utc::now() - chrono::Duration::hours(25);
            }
        }

        // Should be expired now
        let session = manager.validate_session(&token);
        assert!(session.is_none());
    }

    #[test]
    fn test_session_updates_last_activity() {
        let manager = SessionManager::new();
        let token = manager.create_session(1, "admin".to_string(), "admin".to_string());

        // First access sets a last_activity
        let session1 = manager.validate_session(&token).unwrap();
        let first_activity = session1.last_activity;

        // Wait a tiny bit and access again
        std::thread::sleep(std::time::Duration::from_millis(10));
        let session2 = manager.validate_session(&token).unwrap();
        let second_activity = session2.last_activity;

        assert!(second_activity > first_activity);
    }
}
