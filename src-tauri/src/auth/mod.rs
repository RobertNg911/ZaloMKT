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
