use athelix_api::{
    CreateWorkerRequest, UpdateWorkerRequest, WorkerBackend, WorkerKind, WorkerResponse,
    WorkerStatus,
};
use clap::{Parser, Subcommand};
use std::process::ExitCode;
use thiserror::Error;

const DEFAULT_API_BASE_URL: &str = "http://127.0.0.1:3000";

#[derive(Debug, Parser)]
#[command(name = "athelix", version, about = "Athelix CLI")]
struct Cli {
    #[arg(long, global = true, default_value = DEFAULT_API_BASE_URL)]
    api_base_url: String,
    #[command(subcommand)]
    command: Commands,
}

#[derive(Debug, Subcommand)]
enum Commands {
    Worker {
        #[command(subcommand)]
        command: WorkerCommands,
    },
}

#[derive(Debug, Subcommand)]
enum WorkerCommands {
    Add {
        name: String,
        #[arg(long)]
        kind: String,
        #[arg(long)]
        backend: String,
        #[arg(long)]
        status: Option<String>,
    },
    List,
    Status {
        id: String,
    },
    Update {
        id: String,
        #[arg(long)]
        name: Option<String>,
        #[arg(long)]
        status: Option<String>,
    },
    Remove {
        id: String,
    },
}

#[derive(Debug, Error)]
pub enum CliError {
    #[error("{0}")]
    InvalidArgument(String),
    #[error("request failed: {0}")]
    Request(#[from] reqwest::Error),
    #[error("serialization failed: {0}")]
    Json(#[from] serde_json::Error),
}

pub async fn run() -> Result<(), CliError> {
    let cli = Cli::parse();
    let client = reqwest::Client::new();
    let api = ApiClient::new(client, cli.api_base_url);

    match cli.command {
        Commands::Worker { command } => handle_worker_command(&api, command).await?,
    }

    Ok(())
}

pub async fn run_and_exit() -> ExitCode {
    match run().await {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("{error}");
            ExitCode::FAILURE
        }
    }
}

async fn handle_worker_command(api: &ApiClient, command: WorkerCommands) -> Result<(), CliError> {
    match command {
        WorkerCommands::Add {
            name,
            kind,
            backend,
            status,
        } => {
            let worker = api
                .create_worker(CreateWorkerRequest {
                    name,
                    kind: parse_kind(&kind)?,
                    backend: parse_backend(&backend)?,
                    status: status.as_deref().map(parse_status).transpose()?,
                })
                .await?;
            print_json(&worker)?;
        }
        WorkerCommands::List => {
            let workers = api.list_workers().await?;
            print_json(&workers)?;
        }
        WorkerCommands::Status { id } => {
            let worker = api.get_worker(&id).await?;
            print_json(&worker)?;
        }
        WorkerCommands::Update { id, name, status } => {
            let worker = api
                .update_worker(
                    &id,
                    UpdateWorkerRequest {
                        name,
                        status: status.as_deref().map(parse_status).transpose()?,
                        last_heartbeat_at: None,
                    },
                )
                .await?;
            print_json(&worker)?;
        }
        WorkerCommands::Remove { id } => {
            api.delete_worker(&id).await?;
            println!("deleted worker {id}");
        }
    }

    Ok(())
}

fn parse_kind(value: &str) -> Result<WorkerKind, CliError> {
    value
        .parse()
        .map_err(|err| CliError::InvalidArgument(format!("--kind: {err}")))
}

fn parse_backend(value: &str) -> Result<WorkerBackend, CliError> {
    value
        .parse()
        .map_err(|err| CliError::InvalidArgument(format!("--backend: {err}")))
}

fn parse_status(value: &str) -> Result<WorkerStatus, CliError> {
    value
        .parse()
        .map_err(|err| CliError::InvalidArgument(format!("--status: {err}")))
}

fn print_json<T: serde::Serialize>(value: &T) -> Result<(), CliError> {
    println!("{}", serde_json::to_string_pretty(value)?);
    Ok(())
}

struct ApiClient {
    client: reqwest::Client,
    base_url: String,
}

impl ApiClient {
    fn new(client: reqwest::Client, base_url: String) -> Self {
        Self {
            client,
            base_url: base_url.trim_end_matches('/').to_string(),
        }
    }

    async fn create_worker(
        &self,
        payload: CreateWorkerRequest,
    ) -> Result<WorkerResponse, reqwest::Error> {
        self.client
            .post(format!("{}/api/workers", self.base_url))
            .json(&payload)
            .send()
            .await?
            .error_for_status()?
            .json()
            .await
    }

    async fn list_workers(&self) -> Result<Vec<WorkerResponse>, reqwest::Error> {
        self.client
            .get(format!("{}/api/workers", self.base_url))
            .send()
            .await?
            .error_for_status()?
            .json()
            .await
    }

    async fn get_worker(&self, id: &str) -> Result<WorkerResponse, reqwest::Error> {
        self.client
            .get(format!("{}/api/workers/{id}", self.base_url))
            .send()
            .await?
            .error_for_status()?
            .json()
            .await
    }

    async fn update_worker(
        &self,
        id: &str,
        payload: UpdateWorkerRequest,
    ) -> Result<WorkerResponse, reqwest::Error> {
        self.client
            .patch(format!("{}/api/workers/{id}", self.base_url))
            .json(&payload)
            .send()
            .await?
            .error_for_status()?
            .json()
            .await
    }

    async fn delete_worker(&self, id: &str) -> Result<(), reqwest::Error> {
        self.client
            .delete(format!("{}/api/workers/{id}", self.base_url))
            .send()
            .await?
            .error_for_status()?;
        Ok(())
    }
}
