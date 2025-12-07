use anyhow::Result;
use async_trait::async_trait;
use axum::{Json, Router, extract::State, response::IntoResponse, routing::post};
use dyn_clone::DynClone;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::collections::HashMap;

const _HOST: &str = "127.0.0.1:9000";

#[tokio::main]
async fn main() -> Result<()> {
    let app = Router::new()
        .route("/", post(AppState::handler))
        .with_state(AppState::new());

    let listener = tokio::net::TcpListener::bind(_HOST).await?;
    axum::serve(listener, app).await?;
    Ok(())
}

#[derive(Clone)]
struct AppState {
    pub handler: HashMap<&'static str, Box<dyn Handler + Send + Sync>>,
}

#[derive(Deserialize)]
struct Request {
    command: String,
    params: Value,
}

impl AppState {
    fn new() -> Self {
        let mut map: HashMap<&'static str, Box<dyn Handler + Send + Sync>> = HashMap::new();
        map.insert("alice", Box::new(CommandAlice::new()));
        map.insert("bob", Box::new(CommandBob::new()));
        Self { handler: map }
    }

    async fn handler(State(state): State<Self>, Json(value): Json<Value>) -> impl IntoResponse {
        let req: Request = match serde_json::from_value(value) {
            Ok(v) => v,
            Err(e) => return Json(json!({"error": format!("{e}")})),
        };
        let resp = match state.handler[&req.command.as_str()]
            .execute(req.params)
            .await
        {
            Ok(v) => json!({"response": v}),
            Err(e) => json!({"error": format!("{e}")}),
        };
        Json(resp)
    }
}

#[async_trait]
pub trait Handler: DynClone + Send + Sync {
    async fn execute(&self, params: Value) -> Result<Value>;
}

dyn_clone::clone_trait_object!(Handler);

#[derive(Serialize, Deserialize, Clone)]
struct CommandAlice {
    value: i32,
    host: String,
}

impl CommandAlice {
    fn new() -> Self {
        Self {
            value: 0,
            host: "".to_string(),
        }
    }
}

#[async_trait]
impl Handler for CommandAlice {
    async fn execute(&self, params: Value) -> Result<Value> {
        let req: Self = match serde_json::from_value(params) {
            Ok(v) => v,
            Err(e) => {
                anyhow::bail!(format!("{e}"))
            }
        };
        Ok(json!({
            "value": req.value,
            "name": req.host,
        }))
    }
}

#[derive(Serialize, Deserialize, Clone)]
struct CommandBob {
    rate: f64,
    place: String,
    game: String,
}

impl CommandBob {
    fn new() -> Self {
        Self {
            rate: f64::default(),
            place: String::default(),
            game: String::default(),
        }
    }
}

#[async_trait]
impl Handler for CommandBob {
    async fn execute(&self, params: Value) -> Result<Value> {
        let req: Self = match serde_json::from_value(params) {
            Ok(v) => v,
            Err(e) => {
                anyhow::bail!(format!("{e}"))
            }
        };
        Ok(json!({
            "rate": req.rate,
            "game_place": format!("{}-{}", req.place, req.game),
        }))
    }
}
