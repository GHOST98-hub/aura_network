use serde::{Serialize, Deserialize};
use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
use std::thread;
use std::time::Duration;

#[derive(Serialize, Deserialize, Debug, Clone)]
struct NetworkTransaction {
    id: u64,
    sender: String,
    receiver: String,
    amount: u64,
}

// 1. The Aura Node Server (Listens for incoming network transactions)
fn run_node_server() {
    let listener = TcpListener::bind("127.0.0.1:7878").unwrap();
    println!("[Aura Node] Server listening on port 7878...");

    for stream in listener.incoming() {
        match stream {
            Ok(mut stream) => {
                thread::spawn(move || {
                    let mut buffer = Vec::new();
                    if stream.read_to_end(&mut buffer).is_ok() {
                        if let Ok(tx5) = bincode::deserialize::<NetworkTransaction>(&buffer) {
                            println!("\n[Aura Node] 📥 Received valid transaction over TCP!");
                            println!("   -> Tx ID: {}", tx5.id);
                            println!("   -> From: {} | To: {}", tx5.sender, tx5.receiver);
                            println!("   -> Amount: {} $AUSD", tx5.amount);
                            
                            // Acknowledge receipt back to sender
                            let _ = stream.write_all(b"ACK: Transaction received and queued!");
                        }
                    }
                });
            }
            Err(e) => {
                println!("[Aura Node] Connection failed: {}", e);
            }
        }
    }
}

// 2. The Aura Network Client (Broadcasts a transaction to the node)
fn send_network_transaction() {
    thread::sleep(Duration::from_secs(1)); // Wait for server to boot
    println!("\n[Network Client] 📤 Broadcasting transaction to node...");

    let tx = NetworkTransaction {
        id: 999,
        sender: "wallet_alice".to_string(),
        receiver: "wallet_bob".to_string(),
        amount: 500,
    };

    let encoded = bincode::serialize(&tx).unwrap();

    if let Ok(mut stream) = TcpStream::connect("127.0.0.1:7878") {
        stream.write_all(&encoded).unwrap();
        
        let mut response = String::new();
        let _ = stream.read_to_string(&mut response);
        println!("[Network Client] Server Response: {}", response);
    } else {
        println!("[Network Client] Error: Could not connect to Aura Node server.");
    }
}

fn main() {
    println!("=== AURA NETWORK: DAY 5 P2P NETWORKING ===");

    // Spawn the server node in a background thread
    thread::spawn(|| {
        run_node_server();
    });

    // Run the client simulator to send a network packet
    send_network_transaction();

    // Keep main thread alive briefly to observe server logs
    thread::sleep(Duration::from_secs(2));
    println!("=== DAY 5 NETWORKING TEST COMPLETE ===");
}