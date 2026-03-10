use crate::models::TaskStage;
use crate::{CoreError, Result};

#[derive(Debug, Default)]
pub struct WorkflowStateMachine;

impl WorkflowStateMachine {
    pub fn assert_transition(&self, from: TaskStage, to: TaskStage) -> Result<()> {
        if from == to {
            return Ok(());
        }

        let from_debug = from.clone();
        let to_debug = to.clone();
        let valid = matches!(
            (from, to),
            (TaskStage::Backlog, TaskStage::Planning)
                | (TaskStage::Planning, TaskStage::Design)
                | (TaskStage::Design, TaskStage::Review)
                | (TaskStage::Review, TaskStage::Implementation)
                | (TaskStage::Implementation, TaskStage::Testing)
                | (TaskStage::Testing, TaskStage::Done)
                | (TaskStage::Review, TaskStage::Design)
                | (TaskStage::Testing, TaskStage::Implementation)
        );

        if valid {
            Ok(())
        } else {
            Err(CoreError::Engine(format!(
                "invalid workflow transition: {:?} -> {:?}",
                from_debug, to_debug
            )))
        }
    }
}
