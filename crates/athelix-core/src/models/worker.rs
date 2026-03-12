use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum WorkerKind {
    Agent,
    Service,
    Human,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum WorkerBackend {
    Codex,
    OpenAi,
    Claude,
    Local,
    Custom,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum WorkerStatus {
    Idle,
    Busy,
    Offline,
    Draining,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct Worker {
    pub id: String,
    pub name: String,
    pub kind: WorkerKind,
    pub backend: WorkerBackend,
    pub status: WorkerStatus,
    pub capabilities: Vec<String>,
    pub concurrency_limit: u32,
    pub current_load: u32,
    pub last_heartbeat_at: DateTime<Utc>,
}

impl Worker {
    pub fn new(
        name: impl Into<String>,
        kind: WorkerKind,
        backend: WorkerBackend,
        capabilities: Vec<String>,
        concurrency_limit: u32,
    ) -> Self {
        Self {
            id: Uuid::new_v4().to_string(),
            name: name.into(),
            kind,
            backend,
            status: WorkerStatus::Idle,
            capabilities,
            concurrency_limit,
            current_load: 0,
            last_heartbeat_at: Utc::now(),
        }
    }
}
