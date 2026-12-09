use std::collections::HashMap;

#[derive(Debug)]
struct Validator {
    id: String,
    staked_amount: u64,
    commission: f64, // The cut you take as the operator (e.g., 0.10 for 10%)
}

fn main() {
    println!("=== AURA NETWORK: DAY 12 - VALIDATOR STAKING ===");

    // 1. Setup your Validator (The Genesis Node)
    let mut my_node = Validator {
        id: "Aura_Genesis_Node".to_string(),
        staked_amount: 1_500_000_000, // Your 15% Founder Stake
        commission: 0.10,             // 10% cut on all rewards
    };

    // 2. Add community delegations (Users staking to you)
    let community_stake = 500_000_000;
    let total_stake = my_node.staked_amount + community_stake;

    // 3. Simulate Reward Pool from Network Fees
    let reward_pool = 1_000_000; // 1 Million $AURA generated this block cycle

    // 4. Calculate Rewards
    let total_rewards_for_node = (my_node.staked_amount as f64 / total_stake as f64) * reward_pool as f64;
    let my_cut = total_rewards_for_node * my_node.commission;
    let delegator_share = total_rewards_for_node - my_cut;

    println!("-> Network Total Stake: {} $AURA", total_stake);
    println!("-> Block Rewards Distributed: {} $AURA", reward_pool);
    println!("--------------------------------------------------");
    println!("-> Total Node Earnings: {:.2} $AURA", total_rewards_for_node);
    println!("-> YOUR FOUNDER COMMISSION (10%): {:.2} $AURA", my_cut);
    println!("-> Payout to Delegators: {:.2} $AURA", delegator_share);
    println!("==================================================");
    println!("STATUS: STAKING ECONOMY ONLINE - REVENUE FLOWING");
}