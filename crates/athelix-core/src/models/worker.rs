use chrono::{DateTime, Duration, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

pub const DEFAULT_HEARTBEAT_TIMEOUT_SECS: i64 = 30;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum WorkerStatus {
    Idle,
    Busy,
    Offline,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Worker {
    pub id: String,
    pub name: String,
    pub status: WorkerStatus,
    pub current_task_id: Option<String>,
    pub last_heartbeat_at: Option<DateTime<Utc>>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

impl Worker {
    pub fn new(name: impl Into<String>) -> Self {
        let now = Utc::now();
        Self {
            id: Uuid::new_v4().to_string(),
            name: name.into(),
            status: WorkerStatus::Offline,
            current_task_id: None,
            last_heartbeat_at: None,
            created_at: now,
            updated_at: now,
        }
    }

    pub fn refresh_status(&mut self, now: DateTime<Utc>, heartbeat_timeout_secs: i64) {
        self.status = self.derived_status_at(now, heartbeat_timeout_secs);
        self.updated_at = now;
    }

    pub fn record_heartbeat(
        &mut self,
        now: DateTime<Utc>,
        heartbeat_timeout_secs: i64,
        current_task_id: Option<String>,
    ) {
        self.last_heartbeat_at = Some(now);
        self.current_task_id = current_task_id.and_then(|task_id| {
            let task_id = task_id.trim().to_string();
            (!task_id.is_empty()).then_some(task_id)
        });
        self.status = self.derived_status_at(now, heartbeat_timeout_secs);
        self.updated_at = now;
    }

    pub fn derived_status_at(
        &self,
        now: DateTime<Utc>,
        heartbeat_timeout_secs: i64,
    ) -> WorkerStatus {
        match self.last_heartbeat_at {
            Some(last_heartbeat_at)
                if now.signed_duration_since(last_heartbeat_at)
                    <= Duration::seconds(heartbeat_timeout_secs) =>
            {
                if self.current_task_id.is_some() {
                    WorkerStatus::Busy
                } else {
                    WorkerStatus::Idle
                }
            }
            _ => WorkerStatus::Offline,
        }
    }
}
