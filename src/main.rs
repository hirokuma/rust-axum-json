use anyhow::Result;
use axum::{Json, Router, extract::State, response::IntoResponse, routing::post};
use serde::Deserialize;
use serde_json::{Value, json};

const _HOST: &str = "127.0.0.1:9000";

#[tokio::main]
async fn main() -> Result<()> {
    let app = Router::new()
        .route("/alice", post(CommandAlice::handler))
        .route("/bob", post(CommandBob::handler))
        .with_state(AppState {});

    let listener = tokio::net::TcpListener::bind(_HOST).await?;
    axum::serve(listener, app).await?;
    Ok(())
}

#[derive(Clone)]
struct AppState;

#[derive(Deserialize)]
struct Request {
    params: Value,
}

#[derive(Deserialize)]
struct CommandAlice {
    value: i32,
    host: String,
}

impl CommandAlice {
    async fn handler(
        State(_state): State<AppState>,
        Json(value): Json<Value>,
    ) -> impl IntoResponse {
        let resp = match Self::execute(value).await {
            Ok(v) => json!({"response": v}),
            Err(e) => json!({"error": format!("{e}")}),
        };
        Json(resp)
    }

    async fn execute(value: Value) -> Result<Value> {
        let req: Request = serde_json::from_value(value)?;
        let req: Self = serde_json::from_value(req.params)?;
        Ok(json!({
            "value": req.value,
            "name": req.host,
        }))
    }
}

#[derive(Deserialize)]
struct CommandBob {
    rate: f64,
    place: String,
    game: String,
}

impl CommandBob {
    async fn handler(
        State(_state): State<AppState>,
        Json(value): Json<Value>,
    ) -> impl IntoResponse {
        let resp = match Self::execute(value).await {
            Ok(v) => json!({"response": v}),
            Err(e) => json!({"error": format!("{e}")}),
        };
        Json(resp)
    }

    async fn execute(value: Value) -> Result<Value> {
        let req: Request = serde_json::from_value(value)?;
        let req: Self = serde_json::from_value(req.params)?;
        Ok(json!({
            "rate": req.rate,
            "game_place": format!("{}-{}", req.place, req.game),
        }))
    }
}
