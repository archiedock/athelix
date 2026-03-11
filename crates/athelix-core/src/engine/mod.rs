pub mod events;
pub mod state_machine;
pub mod workflow;

use crate::models::TaskStage;
use crate::Result;
use state_machine::WorkflowStateMachine;

pub struct Engine {
    workflow: WorkflowStateMachine,
}

impl Engine {
    pub fn new() -> Self {
        Self {
            workflow: WorkflowStateMachine::default(),
        }
    }

    pub fn transition_task(&self, from: TaskStage, to: TaskStage) -> Result<()> {
        self.workflow.assert_transition(from, to)
    }
}

impl Default for Engine {
    fn default() -> Self {
        Self::new()
    }
}
