use crate::models::Worker;
use crate::storage::Repository;
use crate::{CoreError, Result};
use async_trait::async_trait;
use chrono::{DateTime, Utc};
use rusqlite::{params, Connection};
use std::path::Path;
use std::sync::{Arc, Mutex, MutexGuard};

const WORKERS_SCHEMA: &str = r#"
CREATE TABLE IF NOT EXISTS workers (
    id TEXT PRIMARY KEY,
    name TEXT NOT NULL,
    kind TEXT NOT NULL,
    backend TEXT NOT NULL,
    status TEXT NOT NULL,
    capabilities TEXT NOT NULL,
    concurrency_limit INTEGER NOT NULL,
    current_load INTEGER NOT NULL,
    last_heartbeat_at TEXT NOT NULL
);
"#;

#[derive(Clone)]
pub struct SqliteWorkerRepository {
    connection: Arc<Mutex<Connection>>,
}

impl SqliteWorkerRepository {
    pub fn new<P: AsRef<Path>>(path: P) -> Result<Self> {
        let connection = Connection::open(path)
            .map_err(|err| CoreError::Storage(format!("failed to open sqlite database: {err}")))?;
        Self::from_connection(connection)
    }

    pub fn new_in_memory() -> Result<Self> {
        let connection = Connection::open_in_memory().map_err(|err| {
            CoreError::Storage(format!("failed to open in-memory sqlite database: {err}"))
        })?;
        Self::from_connection(connection)
    }

    fn from_connection(connection: Connection) -> Result<Self> {
        let repository = Self {
            connection: Arc::new(Mutex::new(connection)),
        };
        repository.initialize()?;
        Ok(repository)
    }

    pub fn initialize(&self) -> Result<()> {
        self.connection()?
            .execute_batch(WORKERS_SCHEMA)
            .map_err(|err| {
                CoreError::Storage(format!("failed to initialize sqlite schema: {err}"))
            })?;
        Ok(())
    }

    fn connection(&self) -> Result<MutexGuard<'_, Connection>> {
        self.connection.lock().map_err(|err| {
            CoreError::Storage(format!("failed to acquire sqlite connection lock: {err}"))
        })
    }
}

#[async_trait]
impl Repository<Worker> for SqliteWorkerRepository {
    async fn find_all(&self) -> Result<Vec<Worker>> {
        let connection = self.connection()?;
        let mut statement = connection
            .prepare(
                "SELECT id, name, kind, backend, status, capabilities, concurrency_limit, current_load, last_heartbeat_at
                 FROM workers
                 ORDER BY name ASC",
            )
            .map_err(|err| CoreError::Storage(format!("failed to prepare worker list query: {err}")))?;

        let rows = statement
            .query_map([], |row| {
                let capabilities_json: String = row.get(5)?;
                let last_heartbeat_at: String = row.get(8)?;

                let capabilities =
                    serde_json::from_str(&capabilities_json).map_err(to_sql_error)?;
                let last_heartbeat_at = DateTime::parse_from_rfc3339(&last_heartbeat_at)
                    .map_err(to_sql_error)?
                    .with_timezone(&Utc);

                Ok(Worker {
                    id: row.get(0)?,
                    name: row.get(1)?,
                    kind: serde_json::from_str(&format!("\"{}\"", row.get::<_, String>(2)?))
                        .map_err(to_sql_error)?,
                    backend: serde_json::from_str(&format!("\"{}\"", row.get::<_, String>(3)?))
                        .map_err(to_sql_error)?,
                    status: serde_json::from_str(&format!("\"{}\"", row.get::<_, String>(4)?))
                        .map_err(to_sql_error)?,
                    capabilities,
                    concurrency_limit: row.get(6)?,
                    current_load: row.get(7)?,
                    last_heartbeat_at,
                })
            })
            .map_err(|err| {
                CoreError::Storage(format!("failed to execute worker list query: {err}"))
            })?;

        rows.collect::<std::result::Result<Vec<_>, _>>()
            .map_err(|err| CoreError::Storage(format!("failed to decode worker row: {err}")))
    }

    async fn find_by_id(&self, id: &str) -> Result<Option<Worker>> {
        let connection = self.connection()?;
        let mut statement = connection
            .prepare(
                "SELECT id, name, kind, backend, status, capabilities, concurrency_limit, current_load, last_heartbeat_at
                 FROM workers
                 WHERE id = ?1",
            )
            .map_err(|err| CoreError::Storage(format!("failed to prepare worker lookup query: {err}")))?;

        let mut rows = statement.query(params![id]).map_err(|err| {
            CoreError::Storage(format!("failed to execute worker lookup query: {err}"))
        })?;

        match rows
            .next()
            .map_err(|err| CoreError::Storage(format!("failed to read worker lookup row: {err}")))?
        {
            Some(row) => {
                let capabilities_json: String = row.get(5).map_err(|err| {
                    CoreError::Storage(format!("failed to read worker capabilities: {err}"))
                })?;
                let last_heartbeat_at: String = row.get(8).map_err(|err| {
                    CoreError::Storage(format!("failed to read worker heartbeat: {err}"))
                })?;

                let worker = Worker {
                    id: row.get(0).map_err(map_storage_err("id"))?,
                    name: row.get(1).map_err(map_storage_err("name"))?,
                    kind: serde_json::from_str(&format!(
                        "\"{}\"",
                        row.get::<_, String>(2).map_err(map_storage_err("kind"))?
                    ))
                    .map_err(|err| {
                        CoreError::Storage(format!("failed to parse worker kind: {err}"))
                    })?,
                    backend: serde_json::from_str(&format!(
                        "\"{}\"",
                        row.get::<_, String>(3)
                            .map_err(map_storage_err("backend"))?
                    ))
                    .map_err(|err| {
                        CoreError::Storage(format!("failed to parse worker backend: {err}"))
                    })?,
                    status: serde_json::from_str(&format!(
                        "\"{}\"",
                        row.get::<_, String>(4).map_err(map_storage_err("status"))?
                    ))
                    .map_err(|err| {
                        CoreError::Storage(format!("failed to parse worker status: {err}"))
                    })?,
                    capabilities: serde_json::from_str(&capabilities_json).map_err(|err| {
                        CoreError::Storage(format!("failed to parse worker capabilities: {err}"))
                    })?,
                    concurrency_limit: row.get(6).map_err(map_storage_err("concurrency_limit"))?,
                    current_load: row.get(7).map_err(map_storage_err("current_load"))?,
                    last_heartbeat_at: DateTime::parse_from_rfc3339(&last_heartbeat_at)
                        .map_err(|err| {
                            CoreError::Storage(format!("failed to parse worker heartbeat: {err}"))
                        })?
                        .with_timezone(&Utc),
                };

                Ok(Some(worker))
            }
            None => Ok(None),
        }
    }

    async fn save(&self, entity: &Worker) -> Result<()> {
        let connection = self.connection()?;
        let capabilities = serde_json::to_string(&entity.capabilities).map_err(|err| {
            CoreError::Storage(format!("failed to serialize worker capabilities: {err}"))
        })?;
        let kind = serde_json::to_value(&entity.kind)
            .map_err(|err| CoreError::Storage(format!("failed to serialize worker kind: {err}")))?
            .as_str()
            .ok_or_else(|| {
                CoreError::Storage("worker kind must serialize to a string".to_string())
            })?
            .to_owned();
        let backend = serde_json::to_value(&entity.backend)
            .map_err(|err| {
                CoreError::Storage(format!("failed to serialize worker backend: {err}"))
            })?
            .as_str()
            .ok_or_else(|| {
                CoreError::Storage("worker backend must serialize to a string".to_string())
            })?
            .to_owned();
        let status = serde_json::to_value(&entity.status)
            .map_err(|err| CoreError::Storage(format!("failed to serialize worker status: {err}")))?
            .as_str()
            .ok_or_else(|| {
                CoreError::Storage("worker status must serialize to a string".to_string())
            })?
            .to_owned();

        connection
            .execute(
                "INSERT INTO workers (id, name, kind, backend, status, capabilities, concurrency_limit, current_load, last_heartbeat_at)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9)
                 ON CONFLICT(id) DO UPDATE SET
                    name = excluded.name,
                    kind = excluded.kind,
                    backend = excluded.backend,
                    status = excluded.status,
                    capabilities = excluded.capabilities,
                    concurrency_limit = excluded.concurrency_limit,
                    current_load = excluded.current_load,
                    last_heartbeat_at = excluded.last_heartbeat_at",
                params![
                    entity.id,
                    entity.name,
                    kind,
                    backend,
                    status,
                    capabilities,
                    entity.concurrency_limit,
                    entity.current_load,
                    entity.last_heartbeat_at.to_rfc3339(),
                ],
            )
            .map_err(|err| CoreError::Storage(format!("failed to save worker: {err}")))?;
        Ok(())
    }

    async fn delete(&self, id: &str) -> Result<bool> {
        let connection = self.connection()?;
        let affected = connection
            .execute("DELETE FROM workers WHERE id = ?1", params![id])
            .map_err(|err| CoreError::Storage(format!("failed to delete worker: {err}")))?;
        Ok(affected > 0)
    }
}

fn to_sql_error(err: impl std::error::Error + Send + Sync + 'static) -> rusqlite::Error {
    rusqlite::Error::FromSqlConversionFailure(0, rusqlite::types::Type::Text, Box::new(err))
}

fn map_storage_err(field: &'static str) -> impl FnOnce(rusqlite::Error) -> CoreError {
    move |err| CoreError::Storage(format!("failed to read worker {field}: {err}"))
}

#[cfg(test)]
mod tests {
    use super::SqliteWorkerRepository;
    use crate::models::{Worker, WorkerBackend, WorkerKind, WorkerStatus};
    use crate::storage::Repository;
    use chrono::Utc;

    #[tokio::test]
    async fn persists_and_loads_worker() {
        let repository = SqliteWorkerRepository::new_in_memory().expect("repository");
        let mut worker = Worker::new(
            "planner-1",
            WorkerKind::Agent,
            WorkerBackend::Codex,
            vec!["planning".to_string(), "review".to_string()],
            4,
        );
        worker.status = WorkerStatus::Busy;
        worker.current_load = 2;
        worker.last_heartbeat_at = Utc::now();

        repository.save(&worker).await.expect("save worker");

        let loaded = repository
            .find_by_id(&worker.id)
            .await
            .expect("lookup worker")
            .expect("worker exists");

        assert_eq!(loaded, worker);
    }

    #[tokio::test]
    async fn lists_and_deletes_workers() {
        let repository = SqliteWorkerRepository::new_in_memory().expect("repository");
        let worker_a = Worker::new(
            "alpha",
            WorkerKind::Agent,
            WorkerBackend::Local,
            vec!["implement".to_string()],
            2,
        );
        let worker_b = Worker::new(
            "beta",
            WorkerKind::Service,
            WorkerBackend::Custom,
            vec!["test".to_string()],
            1,
        );

        repository.save(&worker_a).await.expect("save alpha");
        repository.save(&worker_b).await.expect("save beta");

        let workers = repository.find_all().await.expect("list workers");
        assert_eq!(workers.len(), 2);
        assert_eq!(workers[0].name, "alpha");
        assert_eq!(workers[1].name, "beta");

        assert!(repository.delete(&worker_a.id).await.expect("delete alpha"));
        assert!(repository
            .find_by_id(&worker_a.id)
            .await
            .expect("lookup alpha")
            .is_none());
    }

    #[tokio::test]
    async fn updates_existing_worker() {
        let repository = SqliteWorkerRepository::new_in_memory().expect("repository");
        let mut worker = Worker::new(
            "executor",
            WorkerKind::Agent,
            WorkerBackend::OpenAi,
            vec!["code".to_string()],
            8,
        );

        repository.save(&worker).await.expect("initial save");

        worker.status = WorkerStatus::Draining;
        worker.current_load = 3;
        worker.capabilities.push("deploy".to_string());

        repository.save(&worker).await.expect("updated save");

        let loaded = repository
            .find_by_id(&worker.id)
            .await
            .expect("lookup worker")
            .expect("worker exists");

        assert_eq!(loaded.status, WorkerStatus::Draining);
        assert_eq!(loaded.current_load, 3);
        assert_eq!(
            loaded.capabilities,
            vec!["code".to_string(), "deploy".to_string()]
        );
    }
}
