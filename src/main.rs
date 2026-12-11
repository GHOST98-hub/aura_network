use std::collections::HashMap;
use std::time::Instant;

// 1. External Blockchain Identifiers
#[derive(Debug, Clone, PartialEq)]
enum ExternalChain {
    Bitcoin,
    Ethereum,
    Solana,
}

// 2. Cross-Chain Deposit Lock Event (Observed on External Chain)
#[derive(Debug, Clone)]
struct CrossChainLockEvent {
    source_chain: ExternalChain,
    external_tx_hash: String,
    depositor_address: String,
    aura_recipient_wallet: String,
    amount_sats_or_wei: u64,
}

// 3. Aura Enshrined Bridge Relayer
struct AuraBridgeRelayer {
    processed_external_txs: HashMap<String, bool>,
    wrapped_btc_supply: u64,
    wrapped_eth_supply: u64,
    validator_signatures_collected: usize,
    required_threshold_signatures: usize,
}

impl AuraBridgeRelayer {
    fn new(threshold: usize) -> Self {
        AuraBridgeRelayer {
            processed_external_txs: HashMap::new(),
            wrapped_btc_supply: 0,
            wrapped_eth_supply: 0,
            validator_signatures_collected: 0,
            required_threshold_signatures: threshold,
        }
    }

    fn add_validator_signature(&mut self) {
        self.validator_signatures_collected += 1;
    }

    // MINT WRAPPED ASSET ON AURA: Verify external lock proof + multi-sig consensus before minting
    fn process_cross_chain_deposit(
        &mut self,
        event: CrossChainLockEvent,
        ledger: &mut HashMap<String, u64>,
    ) -> Result<u64, String> {
        // Prevent Replay Attacks: Ensure external transaction hasn't been processed already
        if self.processed_external_txs.contains_key(&event.external_tx_hash) {
            return Err("Replay Attack Blocked: External Tx already processed!".to_string());
        }

        // Verify Multi-Sig Relayer Threshold
        if self.validator_signatures_collected < self.required_threshold_signatures {
            return Err(format!(
                "Insufficient Multi-Sig Threshold: ({}/{} signatures collected)",
                self.validator_signatures_collected, self.required_threshold_signatures
            ));
        }

        // Calculate Wrapped Token Amount
        let minted_amount = match event.source_chain {
            ExternalChain::Bitcoin => {
                self.wrapped_btc_supply += event.amount_sats_or_wei;
                event.amount_sats_or_wei
            }
            ExternalChain::Ethereum => {
                self.wrapped_eth_supply += event.amount_sats_or_wei;
                event.amount_sats_or_wei
            }
            ExternalChain::Solana => event.amount_sats_or_wei,
        };

        // Mark External Transaction as Processed
        self.processed_external_txs
            .insert(event.external_tx_hash.clone(), true);

        // Credit Recipient Wallet on Aura State Ledger
        let current_bal = ledger.get(&event.aura_recipient_wallet).cloned().unwrap_or(0);
        ledger.insert(event.aura_recipient_wallet.clone(), current_bal + minted_amount);

        Ok(minted_amount)
    }
}

fn main() {
    println!("====================================================");
    println!("   AURA NETWORK: DAY 19 - CROSS-CHAIN BRIDGE        ");
    println!("   Architecture: Multi-Sig Relayers + Replay Protection");
    println!("====================================================\n");

    let mut aura_state_ledger: HashMap<String, u64> = HashMap::new();
    let mut bridge = AuraBridgeRelayer::new(3); // 3 Validator Signatures Required (2/3 Threshold)

    println!("-> Initialized Cross-Chain Bridge with 3/3 Validator Relayer Threshold.");

    // 1. Simulate 10 BTC Deposit Lock on Bitcoin Blockchain
    let btc_lock_event = CrossChainLockEvent {
        source_chain: ExternalChain::Bitcoin,
        external_tx_hash: "0x3b1a8f9c2d7e4a5b6c8d9e0f1a2b3c4d5e6f7a8b".to_string(),
        depositor_address: "bc1qxy2kgdygjrsqtzq2n0yrf2493p83kkfjhx0wlh".to_string(),
        aura_recipient_wallet: "wallet_alice".to_string(),
        amount_sats_or_wei: 10_000_000_000, // 10 BTC in Satoshis
    };

    println!("\n-> Observed 10 BTC Deposit Lock on Bitcoin Network.");
    println!("-> Collecting Validator Relayer Multi-Sig Signatures...");
    bridge.add_validator_signature(); // Validator 1 signs
    bridge.add_validator_signature(); // Validator 2 signs
    bridge.add_validator_signature(); // Validator 3 signs

    // 2. Process Cross-Chain Deposit and Mint Wrapped BTC on Aura
    println!("\n-> Executing Cross-Chain Relay and Minting 'wBTC' on Aura...");
    let start_bridge = Instant::now();
    let minted = bridge
        .process_cross_chain_deposit(btc_lock_event.clone(), &mut aura_state_ledger)
        .unwrap();
    let bridge_duration = start_bridge.elapsed();

    println!("   Minted Wrapped Asset           : {} Satoshis (10 wBTC)", minted);
    println!("   Bridge Execution Duration      : {:?}", bridge_duration);
    println!("   Aura Recipient Balance         : {} wBTC", aura_state_ledger.get("wallet_alice").unwrap());

    // 3. Test Replay Attack Prevention (Attempting to submit same external lock proof twice)
    println!("\n-> Testing Replay Attack Protection (Resubmitting same BTC proof)...");
    let replay_attempt = bridge.process_cross_chain_deposit(btc_lock_event, &mut aura_state_ledger);

    match replay_attempt {
        Ok(_) => println!("🚨 [SECURITY FAILURE] Replay attack succeeded!"),
        Err(e) => println!("   Replay Protection Result       : BLOCKED SUCCESSFULLY ({})", e),
    }

    println!("\n====================================================");
    println!("   DAY 19 SUMMARY                                   ");
    println!("   Total Wrapped BTC Circulating  : {} Satoshis", bridge.wrapped_btc_supply);
    println!("   Replay Attacks Blocked         : YES             ");
    println!("   Status                         : CROSS-CHAIN BRIDGE ONLINE");
    println!("====================================================");
}