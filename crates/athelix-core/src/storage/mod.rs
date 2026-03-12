pub mod sqlite;

use crate::models::{DesignDocument, ReviewRecord, Sprint, Task, Worker};
use crate::Result;
use async_trait::async_trait;

/// Generic repository trait for domain entities.
///
/// Phase 2 will provide a SQLite implementation.  The current in-memory
/// `AppState` in `athelix-api` can be migrated to this trait once the
/// concrete implementation is ready.
#[async_trait]
pub trait Repository<T: Send + Sync>: Send + Sync {
    async fn find_all(&self) -> Result<Vec<T>>;
    async fn find_by_id(&self, id: &str) -> Result<Option<T>>;
    async fn save(&self, entity: &T) -> Result<()>;
    async fn delete(&self, id: &str) -> Result<bool>;
}

/// Convenience aliases for domain repositories.
pub type TaskRepository = dyn Repository<Task>;
pub type DesignRepository = dyn Repository<DesignDocument>;
pub type ReviewRepository = dyn Repository<ReviewRecord>;
pub type SprintRepository = dyn Repository<Sprint>;
pub type WorkerRepository = dyn Repository<Worker>;
