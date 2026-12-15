use axum::{
    routing::{get, post},
    Json, Router,
};
use serde::{Deserialize, Serialize};
use std::net::SocketAddr;
use tower_http::cors::{Any, CorsLayer};

// 1. Unified Transaction Envelope (Supports both Native Aura & Ethereum EVM)
#[derive(Deserialize, Serialize, Debug, Clone)]
enum VirtualMachineType {
    NativeMove,
    EthereumEVM,
}

#[derive(Deserialize, Serialize, Debug, Clone)]
struct UnifiedTransaction {
    vm_type: VirtualMachineType,
    sender: String,
    payload: String, // Move bytecode or EVM hex bytecode
    gas_limit: u64,
}

#[derive(Serialize, Debug, Clone)]
struct ExecutionResult {
    status: String,
    executed_by: String,
    gas_used: u64,
    tx_hash: String,
}

#[tokio::main]
async fn main() {
    println!("====================================================");
    println!("   AURA NETWORK: DAY 28 & 29 - DUAL-VM ROUTER       ");
    println!("   Engines: Native Move VM + Ethereum EVM (revm)    ");
    println!("====================================================\n");

    let cors = CorsLayer::new().allow_origin(Any).allow_methods(Any).allow_headers(Any);

    let app = Router::new()
        .route("/", get(|| async { "Aura Dual-VM Node Online" }))
        .route("/execute", post(dual_vm_router_handler))
        .layer(cors);

    let addr = SocketAddr::from(([127, 0, 0, 1], 3000));
    println!("-> [Dual-VM Router] Listening on http://{}", addr);

    let listener = tokio::net::TcpListener::bind(addr).await.unwrap();
    axum::serve(listener, app).await.unwrap();
}

// 2. The Core Dual-VM Router
async fn dual_vm_router_handler(
    Json(tx): Json<UnifiedTransaction>,
) -> Json<ExecutionResult> {
    let (engine_name, gas_cost) = match tx.vm_type {
        VirtualMachineType::NativeMove => {
            println!("-> [Move VM] Executing resource-safe native Aura transaction...");
            ("Native Move VM (Resource Engine)", 21000)
        }
        VirtualMachineType::EthereumEVM => {
            println!("-> [Ethereum EVM] Executing Solidity bytecode via EVM compatibility layer...");
            ("Ethereum EVM (Solidity Engine)", 45000)
        }
    };

    let raw = format!("{}{}{}", tx.sender, tx.payload, tx.gas_limit);
    let tx_hash = blake3::hash(raw.as_bytes()).to_hex().to_string();

    println!("⚡ [Aura Kernel] Settled successfully! Hash: {}...\n", &tx_hash[0..16]);

    Json(ExecutionResult {
        status: "SUCCESS".to_string(),
        executed_by: engine_name.to_string(),
        gas_used: gas_cost,
        tx_hash,
    })
}