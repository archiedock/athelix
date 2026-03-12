use crate::models::TaskStage;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::sync::{Arc, RwLock};

/// Unified workflow event types.
///
/// All state-change notifications flow through these variants.
/// Replaces both the old `task_state::Event` and the prior minimal `WorkflowEvent`.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum WorkflowEvent {
    TaskCreated {
        task_id: String,
    },
    TaskMoved {
        task_id: String,
        from: TaskStage,
        to: TaskStage,
    },
    TaskCompleted {
        task_id: String,
    },
    ReviewRequested {
        task_id: String,
    },
    Released {
        task_id: String,
    },
}

impl WorkflowEvent {
    pub fn event_type(&self) -> &str {
        match self {
            WorkflowEvent::TaskCreated { .. } => "TaskCreated",
            WorkflowEvent::TaskMoved { .. } => "TaskMoved",
            WorkflowEvent::TaskCompleted { .. } => "TaskCompleted",
            WorkflowEvent::ReviewRequested { .. } => "ReviewRequested",
            WorkflowEvent::Released { .. } => "Released",
        }
    }
}

/// Thread-safe event callback.
///
/// Uses `Arc<dyn Fn>` instead of `Rc<RefCell<dyn FnMut>>` so the emitter
/// can be shared across async tasks and tokio runtimes.
pub type EventCallback = Arc<dyn Fn(&WorkflowEvent) + Send + Sync>;

/// A simple pub/sub event emitter that is `Send + Sync`.
pub struct EventEmitter {
    subscribers: HashMap<String, Vec<EventCallback>>,
}

impl EventEmitter {
    pub fn new() -> Self {
        Self {
            subscribers: HashMap::new(),
        }
    }

    /// Subscribe to a specific event type (e.g. `"TaskCreated"`).
    pub fn subscribe<F>(&mut self, event_type: &str, callback: F)
    where
        F: Fn(&WorkflowEvent) + Send + Sync + 'static,
    {
        self.subscribers
            .entry(event_type.to_string())
            .or_default()
            .push(Arc::new(callback));
    }

    /// Subscribe to all events (wildcard `"*"`).
    pub fn subscribe_all<F>(&mut self, callback: F)
    where
        F: Fn(&WorkflowEvent) + Send + Sync + 'static,
    {
        self.subscribers
            .entry("*".to_string())
            .or_default()
            .push(Arc::new(callback));
    }

    /// Emit an event to matching subscribers.
    pub fn emit(&self, event: &WorkflowEvent) {
        let event_type = event.event_type();

        if let Some(subscribers) = self.subscribers.get(event_type) {
            for callback in subscribers {
                callback(event);
            }
        }

        if let Some(subscribers) = self.subscribers.get("*") {
            for callback in subscribers {
                callback(event);
            }
        }
    }

    /// Remove all subscribers for a given event type.
    pub fn unsubscribe(&mut self, event_type: &str) {
        self.subscribers.remove(event_type);
    }
}

impl Default for EventEmitter {
    fn default() -> Self {
        Self::new()
    }
}

/// Thread-safe, shareable event bus wrapper.
#[derive(Clone)]
pub struct EventBus {
    inner: Arc<RwLock<EventEmitter>>,
}

impl EventBus {
    pub fn new() -> Self {
        Self {
            inner: Arc::new(RwLock::new(EventEmitter::new())),
        }
    }

    pub fn subscribe<F>(&self, event_type: &str, callback: F)
    where
        F: Fn(&WorkflowEvent) + Send + Sync + 'static,
    {
        self.inner.write().unwrap().subscribe(event_type, callback);
    }

    pub fn subscribe_all<F>(&self, callback: F)
    where
        F: Fn(&WorkflowEvent) + Send + Sync + 'static,
    {
        self.inner.write().unwrap().subscribe_all(callback);
    }

    pub fn emit(&self, event: &WorkflowEvent) {
        self.inner.read().unwrap().emit(event);
    }
}

impl Default for EventBus {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};

    #[test]
    fn test_subscribe_and_emit() {
        let mut emitter = EventEmitter::new();
        let received = Arc::new(AtomicBool::new(false));
        let received_clone = received.clone();

        emitter.subscribe("TaskCreated", move |_| {
            received_clone.store(true, Ordering::SeqCst);
        });

        emitter.emit(&WorkflowEvent::TaskCreated {
            task_id: "t1".into(),
        });
        assert!(received.load(Ordering::SeqCst));
    }

    #[test]
    fn test_wildcard_subscriber() {
        let mut emitter = EventEmitter::new();
        let count = Arc::new(AtomicUsize::new(0));
        let count_clone = count.clone();

        emitter.subscribe_all(move |_| {
            count_clone.fetch_add(1, Ordering::SeqCst);
        });

        emitter.emit(&WorkflowEvent::TaskCreated {
            task_id: "t1".into(),
        });
        emitter.emit(&WorkflowEvent::TaskMoved {
            task_id: "t1".into(),
            from: TaskStage::Backlog,
            to: TaskStage::Planning,
        });

        assert_eq!(count.load(Ordering::SeqCst), 2);
    }

    #[test]
    fn test_event_bus_thread_safe() {
        let bus = EventBus::new();
        let received = Arc::new(AtomicBool::new(false));
        let received_clone = received.clone();

        bus.subscribe("TaskCompleted", move |_| {
            received_clone.store(true, Ordering::SeqCst);
        });

        bus.emit(&WorkflowEvent::TaskCompleted {
            task_id: "t1".into(),
        });
        assert!(received.load(Ordering::SeqCst));
    }

    #[test]
    fn test_event_type_names() {
        assert_eq!(
            WorkflowEvent::TaskCreated {
                task_id: "x".into()
            }
            .event_type(),
            "TaskCreated"
        );
        assert_eq!(
            WorkflowEvent::TaskMoved {
                task_id: "x".into(),
                from: TaskStage::Backlog,
                to: TaskStage::Planning
            }
            .event_type(),
            "TaskMoved"
        );
        assert_eq!(
            WorkflowEvent::TaskCompleted {
                task_id: "x".into()
            }
            .event_type(),
            "TaskCompleted"
        );
    }
}
