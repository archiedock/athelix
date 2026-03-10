use serde::{Deserialize, Serialize};
use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;
use std::sync::{Arc, RwLock};

/// Task state enumeration
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum TaskState {
    Pending,
    InProgress,
    Blocked,
    Review,
    Done,
    Cancelled,
}

impl std::fmt::Display for TaskState {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            TaskState::Pending => write!(f, "Pending"),
            TaskState::InProgress => write!(f, "InProgress"),
            TaskState::Blocked => write!(f, "Blocked"),
            TaskState::Review => write!(f, "Review"),
            TaskState::Done => write!(f, "Done"),
            TaskState::Cancelled => write!(f, "Cancelled"),
        }
    }
}

/// Valid state transitions
const VALID_TRANSITIONS: &[(TaskState, &[TaskState])] = &[
    (TaskState::Pending, &[TaskState::InProgress, TaskState::Cancelled]),
    (TaskState::InProgress, &[TaskState::Blocked, TaskState::Review, TaskState::Done, TaskState::Cancelled]),
    (TaskState::Blocked, &[TaskState::InProgress, TaskState::Cancelled]),
    (TaskState::Review, &[TaskState::InProgress, TaskState::Done, TaskState::Cancelled]),
    (TaskState::Done, &[]),
    (TaskState::Cancelled, &[]),
];

impl TaskState {
    /// Check if transition to target state is valid
    pub fn can_transition_to(&self, target: &TaskState) -> bool {
        VALID_TRANSITIONS
            .iter()
            .find(|(from, _)| *from == *self)
            .map(|(_, targets)| targets.contains(target))
            .unwrap_or(false)
    }

    /// Get valid next states
    pub fn valid_next_states(&self) -> Vec<TaskState> {
        VALID_TRANSITIONS
            .iter()
            .find(|(from, _)| *from == *self)
            .map(|(_, targets)| targets.to_vec())
            .unwrap_or_default()
    }
}

/// Event types for the event bus
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum Event {
    TaskCreated { task_id: String },
    TaskStateChanged { task_id: String, from: TaskState, to: TaskState },
    TaskCompleted { task_id: String },
}

impl Event {
    pub fn event_type(&self) -> &str {
        match self {
            Event::TaskCreated { .. } => "TaskCreated",
            Event::TaskStateChanged { .. } => "TaskStateChanged",
            Event::TaskCompleted { .. } => "TaskCompleted",
        }
    }
}

/// Event subscriber callback type - wrapped in Rc<RefCell<>> for cloning and mutability
pub type EventCallback = Rc<RefCell<dyn FnMut(&Event) + Send + Sync>>;

/// Event emitter for pub/sub pattern
pub struct EventEmitter {
    subscribers: HashMap<String, Vec<EventCallback>>,
}

impl EventEmitter {
    pub fn new() -> Self {
        Self {
            subscribers: HashMap::new(),
        }
    }

    /// Subscribe to an event type
    pub fn subscribe<F>(&mut self, event_type: &str, callback: F)
    where
        F: FnMut(&Event) + Send + Sync + 'static,
    {
        self.subscribers
            .entry(event_type.to_string())
            .or_insert_with(Vec::new)
            .push(Rc::new(RefCell::new(callback)));
    }

    /// Subscribe to all events
    pub fn subscribe_all<F>(&mut self, callback: F)
    where
        F: FnMut(&Event) + Send + Sync + 'static,
    {
        self.subscribers
            .entry("*".to_string())
            .or_insert_with(Vec::new)
            .push(Rc::new(RefCell::new(callback)));
    }

    /// Emit an event to all subscribers
    pub fn emit(&self, event: &Event) {
        let event_type = event.event_type();
        
        // Notify specific subscribers
        if let Some(subscribers) = self.subscribers.get(event_type) {
            let callbacks: Vec<_> = subscribers.clone();
            for callback in callbacks {
                callback.borrow_mut()(event);
            }
        }

        // Notify wildcard subscribers
        if let Some(subscribers) = self.subscribers.get("*") {
            let callbacks: Vec<_> = subscribers.clone();
            for callback in callbacks {
                callback.borrow_mut()(event);
            }
        }
    }

    /// Unsubscribe all callbacks for an event type
    pub fn unsubscribe(&mut self, event_type: &str) {
        self.subscribers.remove(event_type);
    }
}

impl Default for EventEmitter {
    fn default() -> Self {
        Self::new()
    }
}

/// Task state storage
pub struct TaskStateStorage {
    states: Arc<RwLock<HashMap<String, TaskState>>>,
    emitter: Arc<RwLock<EventEmitter>>,
}

impl TaskStateStorage {
    pub fn new() -> Self {
        Self {
            states: Arc::new(RwLock::new(HashMap::new())),
            emitter: Arc::new(RwLock::new(EventEmitter::new())),
        }
    }

    pub fn with_emitter(emitter: EventEmitter) -> Self {
        Self {
            states: Arc::new(RwLock::new(HashMap::new())),
            emitter: Arc::new(RwLock::new(emitter)),
        }
    }

    /// Create a new task
    pub fn create_task(&self, task_id: String) {
        let state = TaskState::Pending;
        self.states.write().unwrap().insert(task_id.clone(), state);
        
        let event = Event::TaskCreated { task_id };
        self.emitter.read().unwrap().emit(&event);
    }

    /// Get task state
    pub fn get_state(&self, task_id: &str) -> Option<TaskState> {
        self.states.read().unwrap().get(task_id).copied()
    }

    /// Transition task to new state
    pub fn transition(&self, task_id: &str, new_state: TaskState) -> bool {
        let mut states = self.states.write().unwrap();
        
        let old_state = match states.get(task_id) {
            Some(s) => *s,
            None => return false,
        };

        if !old_state.can_transition_to(&new_state) {
            return false;
        }

        states.insert(task_id.to_string(), new_state);
        
        let event = Event::TaskStateChanged {
            task_id: task_id.to_string(),
            from: old_state,
            to: new_state,
        };
        
        drop(states);
        self.emitter.read().unwrap().emit(&event);

        // Emit TaskCompleted if done
        if new_state == TaskState::Done {
            let event = Event::TaskCompleted { task_id: task_id.to_string() };
            self.emitter.read().unwrap().emit(&event);
        }

        true
    }

    /// Subscribe to events
    pub fn subscribe<F>(&self, event_type: &str, callback: F)
    where
        F: FnMut(&Event) + Send + Sync + 'static,
    {
        self.emitter.write().unwrap().subscribe(event_type, callback);
    }

    /// Subscribe to all events
    pub fn subscribe_all<F>(&self, callback: F)
    where
        F: FnMut(&Event) + Send + Sync + 'static,
    {
        self.emitter.write().unwrap().subscribe_all(callback);
    }

    /// Get all tasks
    pub fn get_all_tasks(&self) -> Vec<(String, TaskState)> {
        self.states
            .read()
            .unwrap()
            .iter()
            .map(|(k, v)| (k.clone(), *v))
            .collect()
    }
}

impl Default for TaskStateStorage {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_task_state_display() {
        assert_eq!(TaskState::Pending.to_string(), "Pending");
        assert_eq!(TaskState::Done.to_string(), "Done");
    }

    #[test]
    fn test_valid_transitions() {
        // Pending can go to InProgress or Cancelled
        assert!(TaskState::Pending.can_transition_to(&TaskState::InProgress));
        assert!(TaskState::Pending.can_transition_to(&TaskState::Cancelled));
        assert!(!TaskState::Pending.can_transition_to(&TaskState::Done));

        // Done is terminal
        assert!(!TaskState::Done.can_transition_to(&TaskState::Pending));
        assert!(!TaskState::Done.can_transition_to(&TaskState::Cancelled));

        // Cancelled is terminal
        assert!(!TaskState::Cancelled.can_transition_to(&TaskState::Pending));
    }

    #[test]
    fn test_valid_next_states() {
        let next = TaskState::InProgress.valid_next_states();
        assert!(next.contains(&TaskState::Blocked));
        assert!(next.contains(&TaskState::Review));
        assert!(next.contains(&TaskState::Done));
        assert!(next.contains(&TaskState::Cancelled));
    }

    #[test]
    fn test_event_emitter_subscribe_emit() {
        let mut emitter = EventEmitter::new();
        use std::sync::atomic::{AtomicBool, Ordering};
        use std::sync::Arc;
        let received = Arc::new(AtomicBool::new(false));
        let received_clone = received.clone();

        emitter.subscribe("TaskCreated", Box::new(move |_: &Event| {
            received_clone.store(true, Ordering::SeqCst);
        }));

        emitter.emit(&Event::TaskCreated { task_id: "test-1".to_string() });
        assert!(received.load(Ordering::SeqCst));
    }

    #[test]
    fn test_event_emitter_wildcard() {
        let mut emitter = EventEmitter::new();
        use std::sync::atomic::{AtomicUsize, Ordering};
        use std::sync::Arc;
        let count = Arc::new(AtomicUsize::new(0));
        let count_clone = count.clone();

        emitter.subscribe_all(Box::new(move |_: &Event| {
            count_clone.fetch_add(1, Ordering::SeqCst);
        }));

        emitter.emit(&Event::TaskCreated { task_id: "t1".to_string() });
        emitter.emit(&Event::TaskStateChanged { 
            task_id: "t1".to_string(), 
            from: TaskState::Pending, 
            to: TaskState::InProgress 
        });

        assert_eq!(count.load(Ordering::SeqCst), 2);
    }

    #[test]
    fn test_task_state_storage() {
        let storage = TaskStateStorage::new();
        
        storage.create_task("task-1".to_string());
        assert_eq!(storage.get_state("task-1"), Some(TaskState::Pending));

        // Valid transition: Pending -> InProgress
        assert!(storage.transition("task-1", TaskState::InProgress));
        assert_eq!(storage.get_state("task-1"), Some(TaskState::InProgress));

        // Invalid transition: InProgress -> Pending (can't go back)
        assert!(!storage.transition("task-1", TaskState::Pending));
    }

    #[test]
    fn test_task_state_storage_events() {
        let storage = TaskStateStorage::new();
        let events = Arc::new(RwLock::new(Vec::new()));

        let events_clone = events.clone();
        storage.subscribe_all(Box::new(move |e: &Event| {
            events_clone.write().unwrap().push(e.event_type().to_string());
        }));

        storage.create_task("task-1".to_string());
        storage.transition("task-1", TaskState::InProgress);
        storage.transition("task-1", TaskState::Done);

        assert_eq!(*events.read().unwrap(), vec![
            "TaskCreated",
            "TaskStateChanged",
            "TaskStateChanged",
            "TaskCompleted"
        ]);
    }

    #[test]
    fn test_task_complete_event() {
        let storage = TaskStateStorage::new();
        use std::sync::atomic::{AtomicBool, Ordering};
        use std::sync::Arc;
        let completed = Arc::new(AtomicBool::new(false));
        let completed_clone = completed.clone();

        storage.subscribe("TaskCompleted", Box::new(move |_: &Event| {
            completed_clone.store(true, Ordering::SeqCst);
        }));

        storage.create_task("task-1".to_string());
        storage.transition("task-1", TaskState::InProgress);
        storage.transition("task-1", TaskState::Done);

        assert!(completed.load(Ordering::SeqCst));
    }
}
