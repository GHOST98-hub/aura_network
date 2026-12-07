use serde::{Serialize, Deserialize};
use std::collections::HashMap;
use std::time::Instant;

// 1. Transaction Structure
#[derive(Serialize, Deserialize, Debug, Clone)]
struct Transaction {
    id: u64,
    sender: String,
    receiver: String,
    amount: u64,
}

// 2. Block Structure (The building blocks of the chain)
#[derive(Serialize, Deserialize, Debug, Clone)]
struct Block {
    header: BlockHeader,
    transactions: Vec<Transaction>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
struct BlockHeader {
    block_number: u64,
    prev_hash: String,
    state_root: String,
    timestamp: u64,
}

impl Block {
    // Constructor to mint a new block from pending transactions
    fn new(block_number: u64, prev_hash: String, transactions: Vec<Transaction>, state_ledger: &HashMap<String, u64>) -> Self {
        let state_root = compute_state_root(state_ledger);
        let timestamp = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_secs();

        Block {
            header: BlockHeader {
                block_number,
                prev_hash,
                state_root,
                timestamp,
            },
            transactions,
        }
    }

    // Compute hash of the block header (Links the chain)
    fn hash(&self) -> String {
        let payload = format!(
            "{}{}{}{}",
            self.header.block_number,
            self.header.prev_hash,
            self.header.state_root,
            self.header.timestamp
        );
        blake3::hash(payload.as_bytes()).to_hex().to_string()
    }
}

// 3. State Root Fingerprinter (From Day 4)
fn compute_state_root(ledger: &HashMap<String, u64>) -> String {
    let mut entries: Vec<_> = ledger.iter().collect();
    entries.sort_by_key(|&(k, _)| k);

    let mut hasher = blake3::Hasher::new();
    for (account, balance) in entries {
        hasher.update(account.as_bytes());
        hasher.update(&balance.to_le_bytes());
    }
    hasher.finalize().to_hex().to_string()
}

fn main() {
    println!("==========================================");
    println!("   AURA NETWORK: DAY 6 - BLOCK PRODUCTION ");
    println!("==========================================");

    // 1. Initialize State Ledger (Account Balances)
    let mut state_ledger: HashMap<String, u64> = HashMap::new();
    state_ledger.insert("wallet_alice".to_string(), 10_000);
    state_ledger.insert("wallet_bob".to_string(), 5_000);

    // 2. Simulate Mempool (Incoming pending transactions)
    println!("-> Collecting pending transactions into Mempool...");
    let mut mempool = vec![
        Transaction { id: 1, sender: "wallet_alice".to_string(), receiver: "wallet_bob".to_string(), amount: 100 },
        Transaction { id: 2, sender: "wallet_bob".to_string(), receiver: "wallet_alice".to_string(), amount: 50 },
    ];

    // 3. Process Mempool and Apply State Changes
    println!("-> Executing transactions and updating state...");
    let start_time = Instant::now();

    for tx in &mempool {
        let sender_bal = state_ledger.get(&tx.sender).cloned().unwrap_or(0);
        if sender_bal >= tx.amount {
            state_ledger.insert(tx.sender.clone(), sender_bal - tx.amount);
            let receiver_bal = state_ledger.get(&tx.receiver).cloned().unwrap_or(0);
            state_ledger.insert(tx.receiver.clone(), receiver_bal + tx.amount);
        }
    }

    // 4. Produce Block #1 (Genesis Block had no transactions, Block #1 is live!)
    let prev_hash = "0000000000000000000000000000000000000000000000000000000000000000".to_string();
    let block_1 = Block::new(1, prev_hash, mempool.drain(..).collect(), &state_ledger);
    let block_hash = block_1.hash();

    let duration = start_time.elapsed();

    // 5. Output Block Metrics
    println!("\n==========================================");
    println!("   BLOCK #{} MINED SUCCESSFULLY!          ", block_1.header.block_number);
    println!("   Block Hash: {}                         ", block_hash);
    println!("   Previous Hash: {}                      ", block_1.header.prev_hash);
    println!("   State Root Fingerprint: {}             ", block_1.header.state_root);
    println!("   Transactions in Block: {}              ", block_1.transactions.len());
    println!("   Mining Time: {:?}                      ", duration);
    println!("==========================================");
}