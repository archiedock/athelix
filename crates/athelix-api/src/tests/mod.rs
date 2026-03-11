#[cfg(test)]
mod tests {
    use crate::models::{CreateTaskRequest, TaskPriority, UpdateTaskRequest};
    use crate::routes;
    use crate::state::AppState;
    use athelix_core::models::TaskStage;
    use axum::extract::State;
    use axum::Json;
    use std::sync::Arc;

    fn test_state() -> Arc<AppState> {
        Arc::new(AppState::new())
    }

    #[tokio::test]
    async fn test_health_check() {
        let response = routes::health_check().await;
        assert_eq!(response.0.status, "ok");
    }

    #[tokio::test]
    async fn test_create_and_get_task() {
        let state = test_state();
        let create_request = Json(CreateTaskRequest {
            title: "Test Task".to_string(),
            description: Some("Test description".to_string()),
            board_id: "test-board".to_string(),
            priority: Some(TaskPriority::High),
            status: Some(TaskStage::Planning),
            tags: Some(vec!["api".to_string()]),
            assignee: Some("atlas".to_string()),
        });

        let response = routes::tasks::create_task(State(state.clone()), create_request)
            .await
            .unwrap();
        let task = response.0;

        assert_eq!(task.title, "Test Task");
        assert_eq!(task.priority, TaskPriority::High);
        assert_eq!(task.status, TaskStage::Planning);
        assert_eq!(task.tags, vec!["api".to_string()]);
        assert_eq!(task.assignee.as_deref(), Some("atlas"));

        let get_response = routes::tasks::get_task(
            State(state.clone()),
            axum::extract::Path(task.id.clone()),
        )
        .await
        .unwrap();

        assert_eq!(get_response.0.id, task.id);
    }

    #[tokio::test]
    async fn test_get_all_tasks() {
        let state = test_state();
        let response = routes::tasks::get_tasks(State(state)).await.unwrap();
        assert!(!response.0.is_empty());
    }

    #[tokio::test]
    async fn test_update_task() {
        let state = test_state();
        let create_request = Json(CreateTaskRequest {
            title: "Original Title".to_string(),
            description: None,
            board_id: "test-board".to_string(),
            priority: None,
            status: None,
            tags: None,
            assignee: None,
        });

        let response = routes::tasks::create_task(State(state.clone()), create_request)
            .await
            .unwrap();
        let task_id = response.0.id;

        let update_request = Json(UpdateTaskRequest {
            title: Some("Updated Title".to_string()),
            description: Some("Updated description".to_string()),
            status: Some(TaskStage::Implementation),
            priority: Some(TaskPriority::Low),
            tags: Some(vec!["refactor".to_string()]),
            assignee: Some("codex".to_string()),
        });

        let updated = routes::tasks::update_task(
            State(state),
            axum::extract::Path(task_id),
            update_request,
        )
        .await
        .unwrap();

        assert_eq!(updated.0.title, "Updated Title");
        assert_eq!(updated.0.status, TaskStage::Implementation);
        assert_eq!(updated.0.tags, vec!["refactor".to_string()]);
    }

    #[tokio::test]
    async fn test_delete_task() {
        let state = test_state();
        let create_request = Json(CreateTaskRequest {
            title: "To Delete".to_string(),
            description: None,
            board_id: "test-board".to_string(),
            priority: None,
            status: None,
            tags: None,
            assignee: None,
        });

        let response = routes::tasks::create_task(State(state.clone()), create_request)
            .await
            .unwrap();

        let delete_result = routes::tasks::delete_task(
            State(state.clone()),
            axum::extract::Path(response.0.id.clone()),
        )
        .await;

        assert!(delete_result.is_ok());

        let get_result = routes::tasks::get_task(
            State(state),
            axum::extract::Path(response.0.id),
        )
        .await;

        assert!(get_result.is_err());
    }

    #[tokio::test]
    async fn test_board_status() {
        let state = test_state();
        let response = routes::board::get_board(State(state)).await.unwrap();
        assert!(response.0.total_tasks >= 4);
        assert_eq!(response.0.columns.len(), 7);
    }

    #[tokio::test]
    async fn test_not_found_task() {
        let state = test_state();
        let result = routes::tasks::get_task(
            State(state),
            axum::extract::Path("non-existent-id".to_string()),
        )
        .await;
        assert!(result.is_err());
    }

    #[tokio::test]
    async fn test_validation_error() {
        let state = test_state();
        let create_request = Json(CreateTaskRequest {
            title: "".to_string(),
            description: None,
            board_id: "test-board".to_string(),
            priority: None,
            status: None,
            tags: None,
            assignee: None,
        });

        let result = routes::tasks::create_task(State(state), create_request).await;
        assert!(result.is_err());
    }
}
