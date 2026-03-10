use crate::models::TaskStage;

#[derive(Debug, Clone)]
pub struct WorkflowColumn {
    pub id: TaskStage,
    pub title: &'static str,
    pub description: &'static str,
}

pub fn default_workflow() -> [WorkflowColumn; 7] {
    [
        WorkflowColumn {
            id: TaskStage::Backlog,
            title: "Backlog",
            description: "Captured work that still needs triage.",
        },
        WorkflowColumn {
            id: TaskStage::Planning,
            title: "Planning",
            description: "Requirements are being shaped into an actionable plan.",
        },
        WorkflowColumn {
            id: TaskStage::Design,
            title: "Design",
            description: "Technical approach, interfaces, and trade-offs are under discussion.",
        },
        WorkflowColumn {
            id: TaskStage::Review,
            title: "Review",
            description: "The proposed solution is waiting for review or approval.",
        },
        WorkflowColumn {
            id: TaskStage::Implementation,
            title: "Implementation",
            description: "Coding and automation work are in progress.",
        },
        WorkflowColumn {
            id: TaskStage::Testing,
            title: "Testing",
            description: "Verification, regression checks, and fixes.",
        },
        WorkflowColumn {
            id: TaskStage::Done,
            title: "Done",
            description: "Completed work ready for release notes or retrospective.",
        },
    ]
}
