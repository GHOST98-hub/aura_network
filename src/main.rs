use axum::{
    extract::ws::{Message, WebSocket, WebSocketUpgrade},
    routing::{get, post},
    Json, Router,
};
use serde::{Deserialize, Serialize};
use std::net::SocketAddr;
use std::sync::Arc;
use tokio::sync::broadcast;

// 1. Transaction Request from Super-App
#[derive(Deserialize, Serialize, Debug, Clone)]
struct TxPayload {
    sender: String,
    receiver: String,
    amount_ausd: u64,
}

// 2. Real-Time Network Event Pushed to Connected App Clients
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
    println!("   AURA NETWORK: DAY 14 - REAL-TIME WS GATEWAY       ");
    println!("   Architecture: Axum WebSockets + Tokio Broadcast  ");
    println!("====================================================\n");

    // Create a broadcast channel for real-time transaction streaming
    let (tx_sender, _) = broadcast::channel::<BlockEvent>(1000);
    let state = Arc::new(AppState {
        tx_channel: tx_sender,
    });

    // Build API routes: WebSocket stream on /ws, REST endpoint on /submit_tx
    let app = Router::new()
        .route("/ws", get(websocket_handler))
        .route("/submit_tx", post(submit_tx_handler))
        .with_state(state);

    let addr = SocketAddr::from(([127, 0, 0, 1], 3000));
    println!("-> [Aura Gateway] Listening on http://{}", addr);
    println!("-> [WebSocket Stream] Live at ws://{}/ws", addr);
    println!("====================================================\n");

    let listener = tokio::net::TcpListener::bind(addr).await.unwrap();
    axum::serve(listener, app).await.unwrap();
}

// Handler for incoming WebSocket connections (Super-Apps, Block Explorers)
async fn websocket_handler(
    ws: WebSocketUpgrade,
    axum::extract::State(state): axum::extract::State<Arc<AppState>>,
) -> impl axum::response::IntoResponse {
    ws.on_upgrade(|socket| handle_socket(socket, state))
}

async fn handle_socket(mut socket: WebSocket, state: Arc<AppState>) {
    println!(" [WebSocket] 🟢 New client connected (Super-App / Explorer)");
    let mut rx = state.tx_channel.subscribe();

    // Listen for new block/tx events and stream them instantly down the socket
    while let Ok(event) = rx.recv().await {
        let json_msg = serde_json::to_string(&event).unwrap();
        if socket.send(Message::Text(json_msg)).await.is_err() {
            println!(" [WebSocket] 🔴 Client disconnected");
            break;
        }
    }
}

// REST Handler for receiving FaceID transactions from external apps
async fn submit_tx_handler(
    axum::extract::State(state): axum::extract::State<Arc<AppState>>,
    Json(payload): Json<TxPayload>,
) -> Json<BlockEvent> {
    // Generate a cryptographic hash for the transaction
    let raw_payload = format!("{}{}{}", payload.sender, payload.receiver, payload.amount_ausd);
    let tx_hash = blake3::hash(raw_payload.as_bytes()).to_hex().to_string();

    let event = BlockEvent {
        block_number: 101, // Simulated live block height
        tx_hash: tx_hash.clone(),
        sender: payload.sender,
        receiver: payload.receiver,
        amount_ausd: payload.amount_ausd,
        status: "SETTLED_200MS".to_string(),
    };

    println!("⚡ [Aura Kernel] Processed Tx Hash: {}...", &tx_hash[0..16]);

    // Push the event out to ALL connected WebSockets simultaneously!
    let _ = state.tx_channel.send(event.clone());

    Json(event)
}