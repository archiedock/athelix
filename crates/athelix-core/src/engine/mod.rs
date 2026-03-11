pub mod events;
pub mod state_machine;
pub mod workflow;

pub use events::{EventBus, EventEmitter, WorkflowEvent};
pub use state_machine::WorkflowStateMachine;

use crate::models::TaskStage;
use crate::Result;

pub struct Engine {
    workflow: WorkflowStateMachine,
    event_bus: EventBus,
}

impl Engine {
    pub fn new() -> Self {
        Self {
            workflow: WorkflowStateMachine::default(),
            event_bus: EventBus::new(),
        }
    }

    pub fn transition_task(
        &self,
        task_id: &str,
        from: TaskStage,
        to: TaskStage,
    ) -> Result<()> {
        self.workflow.assert_transition(from.clone(), to.clone())?;

        self.event_bus.emit(&WorkflowEvent::TaskMoved {
            task_id: task_id.to_string(),
            from,
            to: to.clone(),
        });

        if to == TaskStage::Done {
            self.event_bus.emit(&WorkflowEvent::TaskCompleted {
                task_id: task_id.to_string(),
            });
        }

        Ok(())
    }

    pub fn event_bus(&self) -> &EventBus {
        &self.event_bus
    }
}

impl Default for Engine {
    fn default() -> Self {
        Self::new()
    }
}
