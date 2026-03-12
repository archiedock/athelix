use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use std::fmt;
use std::str::FromStr;
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum WorkerKind {
    Codex,
    Claude,
    Openai,
    Local,
}

impl fmt::Display for WorkerKind {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            WorkerKind::Codex => write!(f, "codex"),
            WorkerKind::Claude => write!(f, "claude"),
            WorkerKind::Openai => write!(f, "openai"),
            WorkerKind::Local => write!(f, "local"),
        }
    }
}

impl FromStr for WorkerKind {
    type Err = String;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        match value.trim().to_ascii_lowercase().as_str() {
            "codex" => Ok(Self::Codex),
            "claude" => Ok(Self::Claude),
            "openai" => Ok(Self::Openai),
            "local" => Ok(Self::Local),
            other => Err(format!("unsupported worker kind '{other}'")),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum WorkerBackend {
    Tmux,
    Api,
    Local,
}

impl fmt::Display for WorkerBackend {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            WorkerBackend::Tmux => write!(f, "tmux"),
            WorkerBackend::Api => write!(f, "api"),
            WorkerBackend::Local => write!(f, "local"),
        }
    }
}

impl FromStr for WorkerBackend {
    type Err = String;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        match value.trim().to_ascii_lowercase().as_str() {
            "tmux" => Ok(Self::Tmux),
            "api" => Ok(Self::Api),
            "local" => Ok(Self::Local),
            other => Err(format!("unsupported worker backend '{other}'")),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum WorkerStatus {
    Idle,
    Busy,
    Offline,
    Error,
}

impl fmt::Display for WorkerStatus {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            WorkerStatus::Idle => write!(f, "idle"),
            WorkerStatus::Busy => write!(f, "busy"),
            WorkerStatus::Offline => write!(f, "offline"),
            WorkerStatus::Error => write!(f, "error"),
        }
    }
}

impl FromStr for WorkerStatus {
    type Err = String;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        match value.trim().to_ascii_lowercase().as_str() {
            "idle" => Ok(Self::Idle),
            "busy" => Ok(Self::Busy),
            "offline" => Ok(Self::Offline),
            "error" => Ok(Self::Error),
            other => Err(format!("unsupported worker status '{other}'")),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Worker {
    pub id: String,
    pub name: String,
    pub kind: WorkerKind,
    pub backend: WorkerBackend,
    pub status: WorkerStatus,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
    pub last_heartbeat_at: Option<DateTime<Utc>>,
}

impl Worker {
    pub fn new(name: impl Into<String>, kind: WorkerKind, backend: WorkerBackend) -> Self {
        let now = Utc::now();
        Self {
            id: Uuid::new_v4().to_string(),
            name: name.into(),
            kind,
            backend,
            status: WorkerStatus::Idle,
            created_at: now,
            updated_at: now,
            last_heartbeat_at: None,
        }
    }
}
