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
    receiver: String,
    amount_ausd: u64,
    status: String,
}

struct AppState {
    tx_channel: broadcast::Sender<BlockEvent>,
}

#[tokio::main]
async fn main() {
    println!("====================================================");
    println!("   AURA NETWORK: DAY 22 - LIVE WEBSOCKET SERVER     ");
    println!("   REST API: :3000/submit_tx | WS: :3000/ws        ");
    println!("====================================================\n");

    let (tx_sender, _) = broadcast::channel::<BlockEvent>(1000);
    let state = Arc::new(AppState {
        tx_channel: tx_sender,
    });

    let cors = CorsLayer::new()
        .allow_origin(Any)
        .allow_methods(Any)
        .allow_headers(Any);

    let app = Router::new()
        .route("/ws", get(websocket_handler))
        .route("/submit_tx", post(submit_tx_handler))
        .layer(cors)
        .with_state(state);

    let addr = SocketAddr::from(([127, 0, 0, 1], 3000));
    println!("-> [Aura Node] Running at http://{}", addr);
    println!("-> [Aura Node] WebSocket active at ws://{}/ws\n", addr);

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
    println!("🟢 [WebSocket] Explorer dashboard connected!");
    let mut rx = state.tx_channel.subscribe();

    while let Ok(event) = rx.recv().await {
        if let Ok(json_msg) = serde_json::to_string(&event) {
            if socket.send(Message::Text(json_msg)).await.is_err() {
                println!("🔴 [WebSocket] Explorer disconnected.");
                break;
            }
        }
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
        sender: payload.sender,
        receiver: payload.receiver,
        amount_ausd: payload.amount_ausd,
        status: "SETTLED_200MS".to_string(),
    };

    println!("⚡ [Aura Kernel] Processed Tx: {} | Sender: {}", &tx_hash[0..16], event.sender);

    let _ = state.tx_channel.send(event.clone());

    Json(event)
}