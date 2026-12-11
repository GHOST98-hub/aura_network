use std::cmp::Ordering;
use std::collections::BinaryHeap;
use std::time::Instant;

// 1. Transaction with Enshrined Fee Structure
#[derive(Debug, Clone, Eq, PartialEq)]
struct MempoolTransaction {
    id: u64,
    sender: String,
    receiver: String,
    amount_ausd: u64,
    base_fee: u64,     // $0.001 base fee (represented in micro-units: 1,000)
    priority_tip: u64, // MEV priority tip offered by user/bot
}

impl MempoolTransaction {
    fn total_fee(&self) -> u64 {
        self.base_fee + self.priority_tip
    }
}

// 2. Custom Ordering for BinaryHeap (Max-Heap by Total Fee)
impl Ord for MempoolTransaction {
    fn cmp(&self, other: &Self) -> Ordering {
        self.total_fee().cmp(&other.total_fee())
    }
}

impl PartialOrd for MempoolTransaction {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

// 3. Aura Mempool V2 Priority Engine
struct AuraMempool {
    queue: BinaryHeap<MempoolTransaction>,
    founder_vault_balance: u64,
}

impl AuraMempool {
    fn new() -> Self {
        AuraMempool {
            queue: BinaryHeap::new(),
            founder_vault_balance: 0,
        }
    }

    fn push(&mut self, tx: MempoolTransaction) {
        self.queue.push(tx);
    }

    // Drain top N transactions for the next block proposal
    fn pop_block_batch(&mut self, batch_size: usize) -> Vec<MempoolTransaction> {
        let mut batch = Vec::new();
        while batch.len() < batch_size {
            if let Some(tx) = self.queue.pop() {
                // Collect 20% Founder Share of total fee
                let founder_cut = tx.total_fee() * 20 / 100;
                self.founder_vault_balance += founder_cut;
                batch.push(tx);
            } else {
                break; // Mempool empty
            }
        }
        batch
    }
}

fn main() {
    println!("====================================================");
    println!("   AURA NETWORK: DAY 15 - MEMPOOL V2 PRIORITY QUEUE ");
    println!("   Engine: Max-Heap | Enshrined MEV + $0.001 Micro-Toll");
    println!("====================================================\n");

    let mut mempool = AuraMempool::new();

    // Simulate incoming transactions with varying MEV priority tips
    println!("-> Submitting 5 incoming transactions to Mempool V2...");

    // Standard user payment ($0.001 base fee, 0 tip)
    mempool.push(MempoolTransaction {
        id: 1,
        sender: "wallet_alice".to_string(),
        receiver: "wallet_bob".to_string(),
        amount_ausd: 100,
        base_fee: 1000,
        priority_tip: 0,
    });

    // High-priority AI-Agent transaction ($0.001 base fee + 5,000 micro-unit tip)
    mempool.push(MempoolTransaction {
        id: 2,
        sender: "ai_bot_alpha".to_string(),
        receiver: "data_provider".to_string(),
        amount_ausd: 50,
        base_fee: 1000,
        priority_tip: 5000,
    });

    // Standard user payment ($0.001 base fee, 0 tip)
    mempool.push(MempoolTransaction {
        id: 3,
        sender: "wallet_charlie".to_string(),
        receiver: "wallet_dave".to_string(),
        amount_ausd: 250,
        base_fee: 1000,
        priority_tip: 0,
    });

    // Institutional Arbitrage Bot ($0.001 base fee + 25,000 micro-unit MEV tip)
    mempool.push(MempoolTransaction {
        id: 4,
        sender: "mev_bot_titan".to_string(),
        receiver: "aura_dex_vault".to_string(),
        amount_ausd: 10000,
        base_fee: 1000,
        priority_tip: 25000,
    });

    // Medium priority user ($0.001 base fee + 500 tip)
    mempool.push(MempoolTransaction {
        id: 5,
        sender: "wallet_eve".to_string(),
        receiver: "wallet_frank".to_string(),
        amount_ausd: 300,
        base_fee: 1000,
        priority_tip: 500,
    });

    println!("-> Mempool populated. Assembling Block #102...\n");

    let start_time = Instant::now();
    let block_batch = mempool.pop_block_batch(5);
    let duration = start_time.elapsed();

    println!("--- [ BLOCK #102 EXECUTION ORDER ] ---");
    for (position, tx) in block_batch.iter().enumerate() {
        println!(
            " Position #{}: Tx ID {} | Sender: {:<15} | Fee: {} micro-units (Tip: {})",
            position + 1,
            tx.id,
            tx.sender,
            tx.total_fee(),
            tx.priority_tip
        );
    }

    println!("\n====================================================");
    println!("   DAY 15 MEMPOOL SUMMARY                           ");
    println!("   Prioritization Duration  : {:?}                 ", duration);
    println!("   Founder Vault Captured   : {} micro-units       ", mempool.founder_vault_balance);
    println!("   Status                   : MEV AUCTIONS ACTIVE   ");
    println!("====================================================");
}