#[cfg(test)]
mod tests {
    use crate::handlers;
    use crate::models::{CreateTaskRequest, TaskPriority, UpdateTaskRequest, TaskStatus};
    use crate::state::AppState;
    use axum::extract::State;
    use axum::Json;
    use std::sync::Arc;

    fn test_state() -> Arc<AppState> {
        Arc::new(AppState::new())
    }

    #[tokio::test]
    async fn test_health_check() {
        let response = handlers::health_check().await;
        assert_eq!(response.status, "ok");
    }

    #[tokio::test]
    async fn test_create_and_get_task() {
        let state = test_state();
        
        // Create a task
        let create_request = Json(CreateTaskRequest {
            title: "Test Task".to_string(),
            description: Some("Test description".to_string()),
            board_id: "test-board".to_string(),
            priority: Some(TaskPriority::High),
        });
        
        let response = handlers::create_task(State(state.clone()), create_request).await.unwrap();
        let task = response.0;
        
        assert_eq!(task.title, "Test Task");
        assert_eq!(task.priority, TaskPriority::High);
        
        // Get the task
        let get_response = handlers::get_task(State(state.clone()), axum::extract::Path(task.id.clone())).await.unwrap();
        let retrieved_task = get_response.0;
        
        assert_eq!(retrieved_task.id, task.id);
        assert_eq!(retrieved_task.title, "Test Task");
    }

    #[tokio::test]
    async fn test_get_all_tasks() {
        let state = test_state();
        
        // Create a few tasks
        for i in 0..3 {
            let request = Json(CreateTaskRequest {
                title: format!("Task {}", i),
                description: None,
                board_id: "test-board".to_string(),
                priority: None,
            });
            handlers::create_task(State(state.clone()), request).await.unwrap();
        }
        
        // Get all tasks
        let response = handlers::get_tasks(State(state.clone())).await.unwrap();
        let tasks = response.0;
        
        assert_eq!(tasks.len(), 3);
    }

    #[tokio::test]
    async fn test_update_task() {
        let state = test_state();
        
        // Create a task
        let create_request = Json(CreateTaskRequest {
            title: "Original Title".to_string(),
            description: None,
            board_id: "test-board".to_string(),
            priority: None,
        });
        
        let response = handlers::create_task(State(state.clone()), create_request).await.unwrap();
        let task = response.0;
        let task_id = task.id.clone();
        
        // Update the task
        let update_request = Json(UpdateTaskRequest {
            title: Some("Updated Title".to_string()),
            status: Some(TaskStatus::InProgress),
            description: Some("Updated description".to_string()),
            priority: Some(TaskPriority::Low),
        });
        
        let updated = handlers::update_task(
            State(state.clone()), 
            axum::extract::Path(task_id.clone()), 
            update_request
        ).await.unwrap();
        
        assert_eq!(updated.0.title, "Updated Title");
        assert_eq!(updated.0.status, TaskStatus::InProgress);
    }

    #[tokio::test]
    async fn test_delete_task() {
        let state = test_state();
        
        // Create a task
        let create_request = Json(CreateTaskRequest {
            title: "To Delete".to_string(),
            description: None,
            board_id: "test-board".to_string(),
            priority: None,
        });
        
        let response = handlers::create_task(State(state.clone()), create_request).await.unwrap();
        let task = response.0;
        
        // Delete the task
        let delete_result = handlers::delete_task(
            State(state.clone()), 
            axum::extract::Path(task.id.clone())
        ).await;
        
        assert!(delete_result.is_ok());
        
        // Verify it's gone
        let get_result = handlers::get_task(
            State(state.clone()), 
            axum::extract::Path(task.id.clone())
        ).await;
        
        assert!(get_result.is_err());
    }

    #[tokio::test]
    async fn test_board_status() {
        let state = test_state();
        
        // Create tasks with different statuses
        let tasks_data: Vec<(&str, TaskStatus)> = vec![
            ("Task 1", TaskStatus::Todo),
            ("Task 2", TaskStatus::Todo),
            ("Task 3", TaskStatus::InProgress),
            ("Task 4", TaskStatus::Done),
            ("Task 5", TaskStatus::Done),
        ];
        
        for (title, status) in tasks_data {
            let request = Json(CreateTaskRequest {
                title: title.to_string(),
                description: None,
                board_id: "test-board".to_string(),
                priority: None,
            });
            
            let response = handlers::create_task(State(state.clone()), request).await.unwrap();
            
            if status != TaskStatus::Todo {
                let update_request = Json(UpdateTaskRequest {
                    title: None,
                    description: None,
                    status: Some(status),
                    priority: None,
                });
                handlers::update_task(
                    State(state.clone()),
                    axum::extract::Path(response.0.id),
                    update_request
                ).await.unwrap();
            }
        }
        
        // Get board status
        let response = handlers::get_board_status(State(state.clone())).await.unwrap();
        let status = response.0;
        
        assert_eq!(status.total_tasks, 5);
        assert_eq!(status.tasks.todo, 2);
        assert_eq!(status.tasks.in_progress, 1);
        assert_eq!(status.tasks.done, 2);
    }

    #[tokio::test]
    async fn test_not_found_task() {
        let state = test_state();
        
        let result = handlers::get_task(
            State(state.clone()), 
            axum::extract::Path("non-existent-id".to_string())
        ).await;
        
        assert!(result.is_err());
    }

    #[tokio::test]
    async fn test_validation_error() {
        let state = test_state();
        
        // Create a task with empty title (should fail validation)
        let create_request = Json(CreateTaskRequest {
            title: "".to_string(), // Invalid: empty title
            description: None,
            board_id: "test-board".to_string(),
            priority: None,
        });
        
        let result = handlers::create_task(State(state.clone()), create_request).await;
        
        assert!(result.is_err());
    }
}
