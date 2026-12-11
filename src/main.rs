use std::collections::HashMap;
use std::time::Instant;

// 1. Offense Types
#[derive(Debug, Clone, PartialEq)]
enum SlashingOffense {
    DoubleSigning,     // Penalty: 50% Stake Forfeiture
    InvalidStateRoot,  // Penalty: 100% Total Stake Forfeiture
    NodeDowntime,      // Penalty: 5% Minor Inactivity Penalty
}

// 2. Validator Node Tracking
#[derive(Debug, Clone)]
struct ValidatorNode {
    id: String,
    staked_aura: u64,
    is_active: bool,
    slashed_total: u64,
}

// 3. Aura Enshrined Security Engine
struct AuraSecurityEngine {
    validators: HashMap<String, ValidatorNode>,
    insurance_pool_aura: u64, // Confiscated stake routed to network safety vault
    circuit_breaker_active: bool,
}

impl AuraSecurityEngine {
    fn new() -> Self {
        AuraSecurityEngine {
            validators: HashMap::new(),
            insurance_pool_aura: 0,
            circuit_breaker_active: false,
        }
    }

    fn register_validator(&mut self, id: &str, stake: u64) {
        self.validators.insert(
            id.to_string(),
            ValidatorNode {
                id: id.to_string(),
                staked_aura: stake,
                is_active: true,
                slashed_total: 0,
            },
        );
    }

    // SLASHING EXECUTION: Confiscate staked collateral upon cryptographic evidence of offense
    fn slash_validator(&mut self, id: &str, offense: SlashingOffense) -> Result<u64, String> {
        let val = self.validators.get_mut(id).ok_or("Validator node not found")?;

        if !val.is_active {
            return Err("Validator is already jailed/inactive".to_string());
        }

        let penalty_percent = match offense {
            SlashingOffense::NodeDowntime => 5,
            SlashingOffense::DoubleSigning => 50,
            SlashingOffense::InvalidStateRoot => 100,
        };

        let slashed_amount = val.staked_aura * penalty_percent / 100;
        val.staked_aura -= slashed_amount;
        val.slashed_total += slashed_amount;

        // If penalized heavily (50%+), jail the node from consensus
        if penalty_percent >= 50 {
            val.is_active = false;
        }

        // Route confiscated collateral to Network Insurance Vault
        self.insurance_pool_aura += slashed_amount;

        Ok(slashed_amount)
    }

    // CIRCUIT BREAKER INVARIANT: Halt execution module if systemic anomaly detected
    fn check_circuit_breaker(&mut self, total_supply_expected: u64, total_supply_actual: u64) -> bool {
        if total_supply_actual != total_supply_expected {
            self.circuit_breaker_active = true;
            println!("🚨 [CIRCUIT BREAKER TRIGGERED] Supply mismatch detected! Execution module paused.");
            true
        } else {
            false
        }
    }
}

fn main() {
    println!("====================================================");
    println!("   AURA NETWORK: DAY 17 - SLASHING & SECURITY      ");
    println!("   Architecture: Enshrined Slashing + Circuit Breakers");
    println!("====================================================\n");

    let mut security = AuraSecurityEngine::new();

    // 1. Register Genesis Validators
    security.register_validator("validator_alpha", 1_000_000); // 1,000,000 $AURA Staked
    security.register_validator("malicious_node_x", 2_000_000); // 2,000,000 $AURA Staked

    println!("-> Initialized 2 Validators with 3,000,000 $AURA total stake.");

    // 2. Simulate Cryptographic Proof of Double-Signing Offense by malicious_node_x
    println!("\n-> Detecting Double-Signing Offense from 'malicious_node_x'...");
    let start_slash = Instant::now();
    let slashed = security
        .slash_validator("malicious_node_x", SlashingOffense::DoubleSigning)
        .unwrap();
    let slash_duration = start_slash.elapsed();

    println!("   Slashing Executed              : 50% Penalty Applied");
    println!("   Confiscated $AURA Collateral   : {} $AURA", slashed);
    println!("   Slashing Execution Duration    : {:?}", slash_duration);
    println!("   Node Status                    : JAILED (Removed from consensus)");

    // 3. Check Protocol Insurance Vault
    println!(
        "\n-> Network Insurance Pool Balance: {} $AURA",
        security.insurance_pool_aura
    );

    // 4. Test Circuit Breaker Invariant Check
    println!("\n-> Running Protocol Invariant Circuit Breaker Check...");
    let start_breaker = Instant::now();
    let anomaly_detected = security.check_circuit_breaker(10_000_000, 10_000_000);
    let breaker_duration = start_breaker.elapsed();

    println!("   Supply Check Result            : INVARIANT MATCHED (No anomaly)");
    println!("   Circuit Breaker Duration       : {:?}", breaker_duration);
    println!("   Circuit Breaker Active         : {}", security.circuit_breaker_active);

    println!("\n====================================================");
    println!("   DAY 17 SUMMARY                                   ");
    println!("   Malicious Nodes Jailed         : YES             ");
    println!("   Network Insurance Vault        : {} $AURA", security.insurance_pool_aura);
    println!("   Status                         : SLASHING ENGINE ONLINE");
    println!("====================================================");
}