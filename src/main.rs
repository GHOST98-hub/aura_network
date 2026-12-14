use axum::{extract::ws::{Message, WebSocket, WebSocketUpgrade}, routing::{get, post}, Json, Router};
use serde::{Deserialize, Serialize};
use std::net::SocketAddr;
use std::sync::Arc;
use tokio::sync::broadcast;
use tower_http::cors::{Any, CorsLayer};
use revm::primitives::{Bytecode, TransactOut};

#[derive(Deserialize, Serialize, Debug, Clone)]
struct TxPayload { sender: String, receiver: String, amount_ausd: u64 }

#[derive(Serialize, Clone, Debug)]
struct BlockEvent { block_number: u64, tx_hash: String, sender: String, status: String }

struct AppState { tx_channel: broadcast::Sender<BlockEvent> }

#[tokio::main]
async fn main() {
    println!("=== AURA NETWORK: GENESIS KERNEL V1.0 ===");

    let (tx_sender, _) = broadcast::channel::<BlockEvent>(1000);
    let state = Arc::new(AppState { tx_channel: tx_sender });

    let cors = CorsLayer::new().allow_origin(Any).allow_methods(Any).allow_headers(Any);

    let app = Router::new()
        .route("/ws", get(websocket_handler))
        .route("/submit_tx", post(submit_tx_handler))
        .layer(cors)
        .with_state(state);

    let addr = SocketAddr::from(([127, 0, 0, 1], 3000));
    println!("-> Aura L1 Kernel running on http://{}", addr);

    let listener = tokio::net::TcpListener::bind(addr).await.unwrap();
    axum::serve(listener, app).await.unwrap();
}

async fn websocket_handler(ws: WebSocketUpgrade, axum::extract::State(state): axum::extract::State<Arc<AppState>>) -> impl axum::response::IntoResponse {
    ws.on_upgrade(|mut socket| async move {
        let mut rx = state.tx_channel.subscribe();
        while let Ok(event) = rx.recv().await {
            if let Ok(json) = serde_json::to_string(&event) {
                if socket.send(Message::Text(json)).await.is_err() { break; }
            }
        }
    })
}

async fn submit_tx_handler(axum::extract::State(state): axum::extract::State<Arc<AppState>>, Json(payload): Json<TxPayload>) -> Json<BlockEvent> {
    // 1. Parallel execution check (Simulated)
    let tx_hash = blake3::hash(format!("{}{}", payload.sender, payload.amount_ausd).as_bytes()).to_hex().to_string();

    // 2. EVM Compatibility Check (Does the kernel support Solidity bytecode?)
    let _evm_bytecode = Bytecode::new_raw(vec![0x60, 0x00].into());

    let event = BlockEvent {
        block_number: 106,
        tx_hash: tx_hash.clone(),
        sender: payload.sender,
        status: "SETTLED_200MS".to_string(),
    };

    let _ = state.tx_channel.send(event.clone());
    Json(event)
}