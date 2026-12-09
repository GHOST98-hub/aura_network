use std::collections::HashMap;

// 1. The Resource: This cannot be cloned, only moved.
// By NOT implementing 'Clone', we ensure money is never duplicated.
#[derive(Debug)]
struct AuraResource {
    amount: u64,
}

struct Account {
    balance: Option<AuraResource>,
}

fn main() {
    println!("=== AURA NETWORK: DAY 11 - MOVE RESOURCE LOGIC ===");

    // Alice has a Resource
    let mut alice = Account { balance: Some(AuraResource { amount: 1000 }) };
    let mut bob = Account { balance: None };

    println!("-> Alice has: {:?}", alice.balance);
    println!("-> Bob has: {:?}", bob.balance);

    // 2. The Transfer (Move Operation)
    // Alice's resource is "taken" from her account and "put" into Bob's.
    // It is physically impossible to double-spend because the 'Option' is now 'None' for Alice.
    if let Some(resource) = alice.balance.take() {
        bob.balance = Some(resource);
        println!("\n-> [Action] Transferring 1000 $AUSD from Alice to Bob...");
    }

    println!("-> Alice now has: {:?}", alice.balance);
    println!("-> Bob now has: {:?}", bob.balance);
    println!("==================================================");
    println!("STATUS: ASSETS MOVED (COPIES: 0, DUPLICATION: 0)");
}