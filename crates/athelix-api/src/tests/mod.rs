#[cfg(test)]
mod api_tests {
    use crate::api_error::ApiError;
    use crate::models::{
        CreateTaskRequest, CreateWorkerRequest, TaskPriority, UpdateTaskRequest,
        UpdateWorkerRequest,
    };
    use crate::routes;
    use crate::state::AppState;
    use athelix_core::models::{TaskStage, WorkerBackend, WorkerKind, WorkerStatus};
    use axum::body::Body;
    use axum::extract::State;
    use axum::http::{Method, Request, StatusCode};
    use axum::Json;
    use chrono::Utc;
    use std::sync::Arc;
    use tower::util::ServiceExt;

    fn test_state() -> Arc<AppState> {
        Arc::new(AppState::new())
    }

    async fn board_id(state: &Arc<AppState>) -> String {
        state.get_board().await.unwrap().board.id
    }

    #[tokio::test]
    async fn test_health_check() {
        let response = routes::health_check().await;
        assert_eq!(response.0.status, "ok");
    }

    #[tokio::test]
    async fn test_create_and_get_task() {
        let state = test_state();
        let board_id = board_id(&state).await;
        let create_request = Json(CreateTaskRequest {
            title: "Test Task".to_string(),
            description: Some("Test description".to_string()),
            board_id,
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

        let get_response =
            routes::tasks::get_task(State(state.clone()), axum::extract::Path(task.id.clone()))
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
        let board_id = board_id(&state).await;
        let create_request = Json(CreateTaskRequest {
            title: "Original Title".to_string(),
            description: None,
            board_id,
            priority: None,
            status: None, // defaults to Backlog
            tags: None,
            assignee: None,
        });

        let response = routes::tasks::create_task(State(state.clone()), create_request)
            .await
            .unwrap();
        let task_id = response.0.id;

        // Valid transition: Backlog -> Planning
        let update_request = Json(UpdateTaskRequest {
            title: Some("Updated Title".to_string()),
            description: Some("Updated description".to_string()),
            status: Some(TaskStage::Planning),
            priority: Some(TaskPriority::Low),
            tags: Some(vec!["refactor".to_string()]),
            assignee: Some(Some("codex".to_string())),
        });

        let updated =
            routes::tasks::update_task(State(state), axum::extract::Path(task_id), update_request)
                .await
                .unwrap();

        assert_eq!(updated.0.title, "Updated Title");
        assert_eq!(updated.0.status, TaskStage::Planning);
        assert_eq!(updated.0.tags, vec!["refactor".to_string()]);
    }

    #[tokio::test]
    async fn test_invalid_state_transition_rejected() {
        let state = test_state();
        let board_id = board_id(&state).await;
        let create_request = Json(CreateTaskRequest {
            title: "Test Task".to_string(),
            description: None,
            board_id,
            priority: None,
            status: None, // defaults to Backlog
            tags: None,
            assignee: None,
        });

        let response = routes::tasks::create_task(State(state.clone()), create_request)
            .await
            .unwrap();
        let task_id = response.0.id;

        // Invalid transition: Backlog -> Implementation (skips Planning, Design, Review)
        let update_request = Json(UpdateTaskRequest {
            title: None,
            description: None,
            status: Some(TaskStage::Implementation),
            priority: None,
            tags: None,
            assignee: None,
        });

        let result =
            routes::tasks::update_task(State(state), axum::extract::Path(task_id), update_request)
                .await;

        assert!(result.is_err());
    }

    #[tokio::test]
    async fn test_delete_task() {
        let state = test_state();
        let board_id = board_id(&state).await;
        let create_request = Json(CreateTaskRequest {
            title: "To Delete".to_string(),
            description: None,
            board_id,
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

        let get_result =
            routes::tasks::get_task(State(state), axum::extract::Path(response.0.id)).await;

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
        let board_id = board_id(&state).await;
        let create_request = Json(CreateTaskRequest {
            title: "".to_string(),
            description: None,
            board_id,
            priority: None,
            status: None,
            tags: None,
            assignee: None,
        });

        let result = routes::tasks::create_task(State(state), create_request).await;
        assert!(result.is_err());
    }

    #[tokio::test]
    async fn test_create_task_rejects_unknown_board_id() {
        let state = test_state();
        let create_request = Json(CreateTaskRequest {
            title: "Test Task".to_string(),
            description: None,
            board_id: "missing-board".to_string(),
            priority: None,
            status: None,
            tags: None,
            assignee: None,
        });

        let result = routes::tasks::create_task(State(state), create_request).await;

        match result {
            Err(ApiError::BoardNotFound(board_id)) => assert_eq!(board_id, "missing-board"),
            other => panic!("expected BoardNotFound error, got {other:?}"),
        }
    }

    #[tokio::test]
    async fn test_create_task_rejects_blank_board_id() {
        let state = test_state();
        let create_request = Json(CreateTaskRequest {
            title: "Test Task".to_string(),
            description: None,
            board_id: "".to_string(),
            priority: None,
            status: None,
            tags: None,
            assignee: None,
        });

        let result = routes::tasks::create_task(State(state), create_request).await;

        assert!(matches!(result, Err(ApiError::ValidationError(_))));
    }

    #[tokio::test]
    async fn test_partial_update_keeps_existing_fields() {
        let state = test_state();
        let board_id = board_id(&state).await;
        let create_request = Json(CreateTaskRequest {
            title: "Original Title".to_string(),
            description: Some("Original description".to_string()),
            board_id,
            priority: Some(TaskPriority::High),
            status: None,
            tags: Some(vec!["existing".to_string()]),
            assignee: Some("atlas".to_string()),
        });

        let created = routes::tasks::create_task(State(state.clone()), create_request)
            .await
            .unwrap()
            .0;

        let update_request = Json(UpdateTaskRequest {
            title: Some("Patched Title".to_string()),
            description: None,
            status: None,
            priority: None,
            tags: None,
            assignee: None,
        });

        let updated = routes::tasks::update_task(
            State(state),
            axum::extract::Path(created.id),
            update_request,
        )
        .await
        .unwrap()
        .0;

        assert_eq!(updated.title, "Patched Title");
        assert_eq!(updated.description, "Original description");
        assert_eq!(updated.priority, TaskPriority::High);
        assert_eq!(updated.tags, vec!["existing".to_string()]);
        assert_eq!(updated.assignee.as_deref(), Some("atlas"));
    }

    #[tokio::test]
    async fn test_empty_patch_payload_is_noop() {
        let state = test_state();
        let board_id = board_id(&state).await;
        let create_request = Json(CreateTaskRequest {
            title: "Original Title".to_string(),
            description: Some("Original description".to_string()),
            board_id,
            priority: Some(TaskPriority::Medium),
            status: None,
            tags: Some(vec!["existing".to_string()]),
            assignee: Some("atlas".to_string()),
        });

        let created = routes::tasks::create_task(State(state.clone()), create_request)
            .await
            .unwrap()
            .0;

        let task_id = created.id.clone();
        let update_request = Json(UpdateTaskRequest {
            title: None,
            description: None,
            status: None,
            priority: None,
            tags: None,
            assignee: None,
        });

        let updated = routes::tasks::update_task(
            State(state.clone()),
            axum::extract::Path(task_id.clone()),
            update_request,
        )
        .await
        .unwrap()
        .0;
        let fetched = routes::tasks::get_task(State(state), axum::extract::Path(task_id))
            .await
            .unwrap()
            .0;

        assert_eq!(updated.title, created.title);
        assert_eq!(updated.description, created.description);
        assert_eq!(updated.priority, created.priority);
        assert_eq!(updated.status, created.status);
        assert_eq!(fetched.tags, created.tags);
        assert_eq!(fetched.assignee, created.assignee);
    }

    #[tokio::test]
    async fn test_update_missing_task_returns_not_found() {
        let state = test_state();
        let update_request = Json(UpdateTaskRequest {
            title: Some("Updated Title".to_string()),
            description: None,
            status: None,
            priority: None,
            tags: None,
            assignee: None,
        });

        let result = routes::tasks::update_task(
            State(state),
            axum::extract::Path("missing-task".to_string()),
            update_request,
        )
        .await;

        assert!(matches!(result, Err(ApiError::NotFound(_))));
    }

    #[tokio::test]
    async fn test_update_task_can_clear_assignee_with_null() {
        let state = test_state();
        let board_id = board_id(&state).await;
        let created = routes::tasks::create_task(
            State(state.clone()),
            Json(CreateTaskRequest {
                title: "Task With Assignee".to_string(),
                description: None,
                board_id,
                priority: None,
                status: None,
                tags: None,
                assignee: Some("atlas".to_string()),
            }),
        )
        .await
        .unwrap()
        .0;

        let updated = routes::tasks::update_task(
            State(state),
            axum::extract::Path(created.id),
            Json(UpdateTaskRequest {
                title: None,
                description: None,
                status: None,
                priority: None,
                tags: None,
                assignee: Some(None),
            }),
        )
        .await
        .unwrap()
        .0;

        assert_eq!(updated.assignee, None);
    }

    #[tokio::test]
    async fn test_create_task_rejects_blank_title_after_trimming() {
        let state = test_state();
        let board_id = board_id(&state).await;
        let result = routes::tasks::create_task(
            State(state),
            Json(CreateTaskRequest {
                title: "   ".to_string(),
                description: None,
                board_id,
                priority: None,
                status: None,
                tags: None,
                assignee: None,
            }),
        )
        .await;

        assert!(matches!(result, Err(ApiError::ValidationError(_))));
    }

    #[tokio::test]
    async fn test_update_task_rejects_blank_assignee_after_trimming() {
        let state = test_state();
        let result = routes::tasks::update_task(
            State(state),
            axum::extract::Path("missing-task".to_string()),
            Json(UpdateTaskRequest {
                title: None,
                description: None,
                status: None,
                priority: None,
                tags: None,
                assignee: Some(Some("   ".to_string())),
            }),
        )
        .await;

        assert!(matches!(result, Err(ApiError::ValidationError(_))));
    }

    #[tokio::test]
    async fn test_delete_missing_task_returns_not_found() {
        let state = test_state();
        let result = routes::tasks::delete_task(
            State(state),
            axum::extract::Path("missing-task".to_string()),
        )
        .await;

        assert!(matches!(result, Err(ApiError::NotFound(_))));
    }

    #[tokio::test]
    async fn test_patch_route_accepts_patch_and_rejects_put() {
        let state = test_state();
        let board_id = board_id(&state).await;
        let created = routes::tasks::create_task(
            State(state.clone()),
            Json(CreateTaskRequest {
                title: "Original Title".to_string(),
                description: None,
                board_id,
                priority: None,
                status: None,
                tags: None,
                assignee: None,
            }),
        )
        .await
        .unwrap()
        .0;

        let app = routes::create_router(state);
        let patch_request = Request::builder()
            .method(Method::PATCH)
            .uri(format!("/api/tasks/{}", created.id))
            .header("content-type", "application/json")
            .body(Body::from(r#"{"title":"Patched Title"}"#))
            .unwrap();
        let patch_response = app.clone().oneshot(patch_request).await.unwrap();
        assert_eq!(patch_response.status(), StatusCode::OK);

        let put_request = Request::builder()
            .method(Method::PUT)
            .uri(format!("/api/tasks/{}", created.id))
            .header("content-type", "application/json")
            .body(Body::from(r#"{"title":"Should Fail"}"#))
            .unwrap();
        let put_response = app.oneshot(put_request).await.unwrap();
        assert_eq!(put_response.status(), StatusCode::METHOD_NOT_ALLOWED);
    }

    #[tokio::test]
    async fn test_get_all_workers() {
        let state = test_state();
        let response = routes::workers::get_workers(State(state)).await.unwrap();
        assert!(!response.0.is_empty());
    }

    #[tokio::test]
    async fn test_create_and_get_worker() {
        let state = test_state();
        let response = routes::workers::create_worker(
            State(state.clone()),
            Json(CreateWorkerRequest {
                name: "codex-main".to_string(),
                kind: WorkerKind::Codex,
                backend: WorkerBackend::Tmux,
                status: Some(WorkerStatus::Idle),
            }),
        )
        .await
        .unwrap()
        .0;

        assert_eq!(response.name, "codex-main");
        assert_eq!(response.kind, WorkerKind::Codex);
        assert_eq!(response.backend, WorkerBackend::Tmux);
        assert_eq!(response.status, WorkerStatus::Idle);

        let fetched =
            routes::workers::get_worker(State(state), axum::extract::Path(response.id.clone()))
                .await
                .unwrap()
                .0;

        assert_eq!(fetched.id, response.id);
        assert_eq!(fetched.kind, WorkerKind::Codex);
    }

    #[tokio::test]
    async fn test_get_worker_status() {
        let state = test_state();
        let worker = routes::workers::create_worker(
            State(state.clone()),
            Json(CreateWorkerRequest {
                name: "claude-main".to_string(),
                kind: WorkerKind::Claude,
                backend: WorkerBackend::Tmux,
                status: Some(WorkerStatus::Busy),
            }),
        )
        .await
        .unwrap()
        .0;

        let fetched =
            routes::workers::get_worker_status(State(state), axum::extract::Path(worker.id))
                .await
                .unwrap()
                .0;

        assert_eq!(fetched.status, WorkerStatus::Busy);
    }

    #[tokio::test]
    async fn test_update_worker() {
        let state = test_state();
        let created = routes::workers::create_worker(
            State(state.clone()),
            Json(CreateWorkerRequest {
                name: "codex-main".to_string(),
                kind: WorkerKind::Codex,
                backend: WorkerBackend::Tmux,
                status: Some(WorkerStatus::Idle),
            }),
        )
        .await
        .unwrap()
        .0;

        let heartbeat = Utc::now();

        let updated = routes::workers::update_worker(
            State(state),
            axum::extract::Path(created.id),
            Json(UpdateWorkerRequest {
                name: Some("codex-fallback".to_string()),
                status: Some(WorkerStatus::Busy),
                last_heartbeat_at: Some(heartbeat),
            }),
        )
        .await
        .unwrap()
        .0;

        assert_eq!(updated.name, "codex-fallback");
        assert_eq!(updated.kind, WorkerKind::Codex);
        assert_eq!(updated.backend, WorkerBackend::Tmux);
        assert_eq!(updated.status, WorkerStatus::Busy);
        assert_eq!(updated.last_heartbeat_at, Some(heartbeat));
    }

    #[tokio::test]
    async fn test_delete_worker() {
        let state = test_state();
        let created = routes::workers::create_worker(
            State(state.clone()),
            Json(CreateWorkerRequest {
                name: "agent-delete".to_string(),
                kind: WorkerKind::Local,
                backend: WorkerBackend::Local,
                status: None,
            }),
        )
        .await
        .unwrap()
        .0;

        let delete_result = routes::workers::delete_worker(
            State(state.clone()),
            axum::extract::Path(created.id.clone()),
        )
        .await;
        assert!(delete_result.is_ok());

        let fetch_result =
            routes::workers::get_worker(State(state), axum::extract::Path(created.id)).await;
        assert!(matches!(fetch_result, Err(ApiError::NotFound(_))));
    }

    #[tokio::test]
    async fn test_create_worker_rejects_blank_fields_after_trimming() {
        let state = test_state();
        let result = routes::workers::create_worker(
            State(state),
            Json(CreateWorkerRequest {
                name: "   ".to_string(),
                kind: WorkerKind::Codex,
                backend: WorkerBackend::Tmux,
                status: None,
            }),
        )
        .await;

        assert!(matches!(result, Err(ApiError::ValidationError(_))));
    }

    #[tokio::test]
    async fn test_update_missing_worker_returns_not_found() {
        let state = test_state();
        let result = routes::workers::update_worker(
            State(state),
            axum::extract::Path("missing-worker".to_string()),
            Json(UpdateWorkerRequest {
                name: Some("agent".to_string()),
                status: None,
                last_heartbeat_at: None,
            }),
        )
        .await;

        assert!(matches!(result, Err(ApiError::NotFound(_))));
    }

    #[tokio::test]
    async fn test_worker_patch_route_accepts_patch_and_rejects_put() {
        let state = test_state();
        let created = routes::workers::create_worker(
            State(state.clone()),
            Json(CreateWorkerRequest {
                name: "agent-route".to_string(),
                kind: WorkerKind::Codex,
                backend: WorkerBackend::Tmux,
                status: None,
            }),
        )
        .await
        .unwrap()
        .0;

        let app = routes::create_router(state);
        let patch_request = Request::builder()
            .method(Method::PATCH)
            .uri(format!("/api/workers/{}", created.id))
            .header("content-type", "application/json")
            .body(Body::from(r#"{"status":"offline"}"#))
            .unwrap();
        let patch_response = app.clone().oneshot(patch_request).await.unwrap();
        assert_eq!(patch_response.status(), StatusCode::OK);

        let put_request = Request::builder()
            .method(Method::PUT)
            .uri(format!("/api/workers/{}", created.id))
            .header("content-type", "application/json")
            .body(Body::from(r#"{"status":"busy"}"#))
            .unwrap();
        let put_response = app.oneshot(put_request).await.unwrap();
        assert_eq!(put_response.status(), StatusCode::METHOD_NOT_ALLOWED);
    }

    #[tokio::test]
    async fn test_create_worker_rejects_duplicate_name() {
        let state = test_state();
        let first = routes::workers::create_worker(
            State(state.clone()),
            Json(CreateWorkerRequest {
                name: "codex-main".to_string(),
                kind: WorkerKind::Codex,
                backend: WorkerBackend::Tmux,
                status: None,
            }),
        )
        .await;
        assert!(first.is_ok());

        let second = routes::workers::create_worker(
            State(state),
            Json(CreateWorkerRequest {
                name: "codex-main".to_string(),
                kind: WorkerKind::Codex,
                backend: WorkerBackend::Tmux,
                status: None,
            }),
        )
        .await;

        assert!(matches!(second, Err(ApiError::Conflict(_))));
    }
}
