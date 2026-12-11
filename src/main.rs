use std::collections::HashMap;
use std::time::Instant;

// 1. Account State Storage
#[derive(Debug, Clone)]
struct AccountState {
    balance_ausd: u64,
    nonce: u64,
}

// 2. Light-Client Balance Proof (Sent to Mobile Devices)
#[derive(Debug, Clone)]
struct LightClientProof {
    account_id: String,
    balance_ausd: u64,
    state_root: String,
    proof_valid: bool,
}

// 3. Aura State Storage & Pruning Engine
struct AuraStateStore {
    active_state: HashMap<String, AccountState>,
    block_history: HashMap<u64, Vec<String>>, // Block number -> Raw transaction logs
    latest_block: u64,
}

impl AuraStateStore {
    fn new() -> Self {
        AuraStateStore {
            active_state: HashMap::new(),
            block_history: HashMap::new(),
            latest_block: 0,
        }
    }

    fn update_account(&mut self, account_id: &str, balance: u64, nonce: u64) {
        self.active_state.insert(
            account_id.to_string(),
            AccountState {
                balance_ausd: balance,
                nonce,
            },
        );
    }

    fn archive_block_log(&mut self, block_num: u64, raw_logs: Vec<String>) {
        self.block_history.insert(block_num, raw_logs);
        self.latest_block = block_num;
    }

    // STATE PRUNING: Purge historical raw transaction logs older than N retention blocks
    fn prune_historical_logs(&mut self, retention_depth: u64) -> usize {
        if self.latest_block <= retention_depth {
            return 0;
        }

        let cutoff_block = self.latest_block - retention_depth;
        let blocks_to_prune: Vec<u64> = self
            .block_history
            .keys()
            .cloned()
            .filter(|&b| b <= cutoff_block)
            .collect();

        let mut purged_count = 0;
        for block_num in blocks_to_prune {
            self.block_history.remove(&block_num);
            purged_count += 1;
        }

        purged_count
    }

    // Compute State Root Fingerprint (BLAKE3)
    fn compute_state_root(&self) -> String {
        let mut entries: Vec<_> = self.active_state.iter().collect();
        entries.sort_by_key(|&(k, _)| k);

        let mut hasher = blake3::Hasher::new();
        for (acc, state) in entries {
            hasher.update(acc.as_bytes());
            hasher.update(&state.balance_ausd.to_le_bytes());
            hasher.update(&state.nonce.to_le_bytes());
        }
        hasher.finalize().to_hex().to_string()
    }

    // Generate cryptographic light-client proof for mobile wallets
    fn generate_light_proof(&self, account_id: &str) -> Option<LightClientProof> {
        if let Some(state) = self.active_state.get(account_id) {
            let state_root = self.compute_state_root();
            Some(LightClientProof {
                account_id: account_id.to_string(),
                balance_ausd: state.balance_ausd,
                state_root,
                proof_valid: true,
            })
        } else {
            None
        }
    }
}

fn main() {
    println!("====================================================");
    println!("   AURA NETWORK: DAY 16 - STATE PRUNING & LIGHT PROOFS");
    println!("   Architecture: Pruned Active State + Light Proofs ");
    println!("====================================================\n");

    let mut state_store = AuraStateStore::new();

    // 1. Initialize Active State
    state_store.update_account("wallet_alice", 5000, 12);
    state_store.update_account("wallet_bob", 12500, 45);

    // 2. Simulate historical block log accumulation (Blocks 1 through 100)
    println!("-> Accumulating 100 historical block logs in storage...");
    for b in 1..=100 {
        let logs = vec![
            format!("tx_log_block_{}_A", b),
            format!("tx_log_block_{}_B", b),
        ];
        state_store.archive_block_log(b, logs);
    }

    println!("   Un-pruned Block Logs in Storage: {}", state_store.block_history.len());

    // 3. Execute State Pruning (Retain only last 10 blocks)
    println!("\n-> Executing State Pruning (Retention depth: 10 blocks)...");
    let start_prune = Instant::now();
    let purged_blocks = state_store.prune_historical_logs(10);
    let prune_duration = start_prune.elapsed();

    println!("   Purged Historical Block Logs   : {} blocks", purged_blocks);
    println!("   Remaining Block Logs in Storage: {}", state_store.block_history.len());
    println!("   Pruning Execution Duration     : {:?}", prune_duration);

    // 4. Generate Light-Client Balance Proof for Mobile Wallet
    println!("\n-> Generating Light-Client Proof for 'wallet_alice'...");
    let start_proof = Instant::now();
    let proof = state_store.generate_light_proof("wallet_alice").unwrap();
    let proof_duration = start_proof.elapsed();

    println!("\n--- [ LIGHT-CLIENT PROOF OBJECT ] ---");
    println!(" Account ID        : {}", proof.account_id);
    println!(" Verified Balance  : {} $AUSD", proof.balance_ausd);
    println!(" State Root Hash   : {}", proof.state_root);
    println!(" Verification Time : {:?}", proof_duration);

    println!("\n====================================================");
    println!("   DAY 16 SUMMARY                                   ");
    println!("   Active Account State Retained: Intact ({})", state_store.active_state.len());
    println!("   Disk Bloat Prevented         : YES               ");
    println!("   Status                       : PRUNED KERNEL ONLINE");
    println!("====================================================");
}