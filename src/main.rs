use std::collections::HashMap;
use std::time::Instant;

// 1. Proposal Parameter Changes
#[derive(Debug, Clone, PartialEq)]
enum ProtocolParameter {
    BaseFeeMicroUnits(u64),    // Change base network transaction toll
    StakingRatioPercent(u64),  // Change required collateral ratio for $AUSD
    ValidatorLimit(usize),     // Change active consensus validator cap
}

// 2. On-Chain Proposal Object
#[derive(Debug, Clone)]
struct GovernanceProposal {
    id: u64,
    title: String,
    proposed_change: ProtocolParameter,
    votes_yes: u64,
    votes_no: u64,
    is_executed: bool,
}

// 3. Aura Enshrined Governance Engine
struct AuraGovernanceEngine {
    proposals: HashMap<u64, GovernanceProposal>,
    total_voting_power: u64,
    
    // Active Chain Runtime Parameters
    active_base_fee: u64,
    active_staking_ratio: u64,
    active_validator_limit: usize,
}

impl AuraGovernanceEngine {
    fn new(total_voting_power: u64) -> Self {
        AuraGovernanceEngine {
            proposals: HashMap::new(),
            total_voting_power,
            active_base_fee: 1000,         // $0.001 Default
            active_staking_ratio: 150,      // 150% Default
            active_validator_limit: 100,    // 100 Default
        }
    }

    fn submit_proposal(&mut self, id: u64, title: &str, change: ProtocolParameter) {
        self.proposals.insert(
            id,
            GovernanceProposal {
                id,
                title: title.to_string(),
                proposed_change: change,
                votes_yes: 0,
                votes_no: 0,
                is_executed: false,
            },
        );
    }

    fn cast_vote(&mut self, proposal_id: u64, voting_power: u64, vote_yes: bool) -> Result<(), String> {
        let prop = self.proposals.get_mut(&proposal_id).ok_or("Proposal not found")?;

        if prop.is_executed {
            return Err("Proposal already executed".to_string());
        }

        if vote_yes {
            prop.votes_yes += voting_power;
        } else {
            prop.votes_no += voting_power;
        }

        Ok(())
    }

    // FORKLESS UPGRADE EXECUTION: Automatically update runtime state if > 66% super-majority achieved
    fn execute_forkless_upgrade(&mut self, proposal_id: u64) -> Result<String, String> {
        let prop = self.proposals.get_mut(&proposal_id).ok_or("Proposal not found")?;

        if prop.is_executed {
            return Err("Proposal already executed".to_string());
        }

        let super_majority_threshold = self.total_voting_power * 66 / 100;

        if prop.votes_yes >= super_majority_threshold {
            prop.is_executed = true;

            // Apply Forkless Upgrade to Active Protocol Runtime Parameters
            match prop.proposed_change {
                ProtocolParameter::BaseFeeMicroUnits(new_fee) => {
                    self.active_base_fee = new_fee;
                }
                ProtocolParameter::StakingRatioPercent(new_ratio) => {
                    self.active_staking_ratio = new_ratio;
                }
                ProtocolParameter::ValidatorLimit(new_limit) => {
                    self.active_validator_limit = new_limit;
                }
            }

            Ok(format!("Proposal #{} Executed! Protocol parameters updated forklessly.", proposal_id))
        } else {
            Err(format!(
                "Failed: Insufficient votes ({}/{} required for 66% super-majority)",
                prop.votes_yes, super_majority_threshold
            ))
        }
    }
}

fn main() {
    println!("====================================================");
    println!("   AURA NETWORK: DAY 18 - ON-CHAIN GOVERNANCE       ");
    println!("   Architecture: On-Chain Voting + Forkless Upgrades");
    println!("====================================================\n");

    let total_network_staked_aura = 10_000_000; // 10,000,000 $AURA Total Staked Power
    let mut gov = AuraGovernanceEngine::new(total_network_staked_aura);

    println!("-> Initialized Governance Engine with {} $AURA voting power.", total_network_staked_aura);

    // 1. Submit Proposal #1: Upgrade Active Base Fee from 1,000 to 1,500 Micro-Units
    println!("\n-> Submitting Governance Proposal #1: 'Increase Base Fee to $0.0015'...");
    gov.submit_proposal(
        1,
        "Increase Base Fee to $0.0015",
        ProtocolParameter::BaseFeeMicroUnits(1500),
    );

    // 2. Cast Votes across Community and Founder Allocation
    println!("-> Casting Votes on Proposal #1...");
    let _ = gov.cast_vote(1, 1_500_000, true);  // Founder stake votes YES (1.5M $AURA)
    let _ = gov.cast_vote(1, 5_200_000, true);  // Community validators vote YES (5.2M $AURA)
    let _ = gov.cast_vote(1, 1_000_000, false); // Opposing votes NO (1.0M $AURA)

    // Total YES Votes: 6.7M / 10M = 67% (Exceeds 66% Super-Majority Threshold)

    // 3. Execute Forkless Upgrade
    println!("\n-> Executing Forkless Upgrade for Proposal #1...");
    let start_upgrade = Instant::now();
    let result = gov.execute_forkless_upgrade(1).unwrap();
    let upgrade_duration = start_upgrade.elapsed();

    println!("   Upgrade Status                 : {}", result);
    println!("   Forkless Execution Time        : {:?}", upgrade_duration);

    // 4. Verify Active Chain Runtime Parameters
    println!("\n--- [ ACTIVE RUNTIME PARAMETERS POST-UPGRADE ] ---");
    println!(" Active Base Fee                  : {} micro-units", gov.active_base_fee);
    println!(" Active Collateral Safety Ratio   : {}%", gov.active_staking_ratio);
    println!(" Active Validator Cap             : {} nodes", gov.active_validator_limit);

    println!("\n====================================================");
    println!("   DAY 18 SUMMARY                                   ");
    println!("   Network Fork Required          : NO (0 hard forks)");
    println!("   Governance Quorum Verified     : YES (67% YES)   ");
    println!("   Status                         : FORKLESS GOVERNANCE ONLINE");
    println!("====================================================");
}