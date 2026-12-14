use axum::{
    extract::ws::{Message, WebSocket, WebSocketUpgrade},
    routing::{get, post},
    Json, Router,
};
use serde::{Deserialize, Serialize};
use std::net::SocketAddr;
use std::sync::Arc;
use tokio::sync::broadcast;
use tower_http::cors::{Any, CorsLayer};

#[derive(Deserialize, Serialize, Debug, Clone)]
struct TxPayload {
    sender: String,
    receiver: String,
    amount_ausd: u64,
}

#[derive(Serialize, Clone, Debug)]
struct BlockEvent {
    block_number: u64,
    tx_hash: String,
    sender: String,
    receiver: String, // <--- ADD THIS FIELD
    amount_ausd: u64,
    status: String,
}

struct AppState {
    tx_channel: broadcast::Sender<BlockEvent>,
}

#[tokio::main]
async fn main() {
    println!("=== AURA NETWORK: DAY 27 - GAS PAYMASTER ===");

    let (tx_sender, _) = broadcast::channel::<BlockEvent>(1000);
    let state = Arc::new(AppState { tx_channel: tx_sender });

    let cors = CorsLayer::new().allow_origin(Any).allow_methods(Any).allow_headers(Any);

    let app = Router::new()
        .route("/ws", get(websocket_handler))
        .route("/submit_tx", post(submit_tx_handler))
        .layer(cors)
        .with_state(state);

    let addr = SocketAddr::from(([127, 0, 0, 1], 3000));
    let listener = tokio::net::TcpListener::bind(addr).await.unwrap();
    axum::serve(listener, app).await.unwrap();
}

async fn websocket_handler(
    ws: WebSocketUpgrade,
    axum::extract::State(state): axum::extract::State<Arc<AppState>>,
) -> impl axum::response::IntoResponse {
    ws.on_upgrade(|socket| handle_socket(socket, state))
}

async fn handle_socket(mut socket: WebSocket, state: Arc<AppState>) {
    let mut rx = state.tx_channel.subscribe();
    while let Ok(event) = rx.recv().await {
        let json_msg = serde_json::to_string(&event).unwrap();
        let _ = socket.send(Message::Text(json_msg)).await;
    }
}

async fn submit_tx_handler(
    axum::extract::State(state): axum::extract::State<Arc<AppState>>,
    Json(payload): Json<TxPayload>,
) -> Json<BlockEvent> {
    let raw = format!("{}{}{}", payload.sender, payload.receiver, payload.amount_ausd);
    let tx_hash = blake3::hash(raw.as_bytes()).to_hex().to_string();

    let event = BlockEvent {
        block_number: 105,
        tx_hash: tx_hash.clone(),
        sender: payload.sender.clone(),
        receiver: payload.receiver.clone(), // <--- Now matches struct
        amount_ausd: payload.amount_ausd,
        status: "SETTLED_200MS".to_string(),
    };

    let _ = state.tx_channel.send(event.clone());
    Json(event)
}
