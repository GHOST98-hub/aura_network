use serde::{Serialize, Deserialize};
use std::collections::HashMap;

// 1. Stablecoin Position Structure
#[derive(Serialize, Deserialize, Debug, Clone)]
struct StablecoinVault {
    owner: String,
    collateral_amount: u64, // Deposited native token units
    minted_ausd: u64,       // $AUSD minted against collateral
}

// 2. The $AUSD Sovereign Economy Engine
struct AuraEconomy {
    vaults: HashMap<String, StablecoinVault>,
    total_ausd_supply: u64,
}

impl AuraEconomy {
    fn new() -> Self {
        AuraEconomy {
            vaults: HashMap::new(),
            total_ausd_supply: 0,
        }
    }

    // MINT: Deposit collateral, mint un-freezable $AUSD (150% overcollateralization ratio required)
    fn mint_ausd(&mut self, owner: &str, collateral: u64, amount_to_mint: u64) -> Result<(), String> {
        // Required collateral calculation (150% backing ratio: $1.50 collateral for $1.00 $AUSD)
        let required_collateral = amount_to_mint * 15 / 10; 

        if collateral < required_collateral {
            return Err("Failed: Insufficient collateral for 150% safety ratio.".to_string());
        }

        let vault = self.vaults.entry(owner.to_string()).or_insert(StablecoinVault {
            owner: owner.to_string(),
            collateral_amount: 0,
            minted_ausd: 0,
        });

        vault.collateral_amount += collateral;
        vault.minted_ausd += amount_to_mint;
        self.total_ausd_supply += amount_to_mint;

        println!(" [Economy] 🟢 Minted {} $AUSD for '{}' (Collateral locked: {})", amount_to_mint, owner, collateral);
        Ok(())
    }

    // BURN: Return $AUSD to unlock collateral. NOTICE: NO FREEZE OR BLACKLIST CODE EXISTS HERE.
    fn burn_ausd(&mut self, owner: &str, amount_to_burn: u64) -> Result<(), String> {
        let vault = self.vaults.get_mut(owner).ok_or("Vault not found.")?;

        if vault.minted_ausd < amount_to_burn {
            return Err("Cannot burn more $AUSD than minted in this vault.".to_string());
        }

        vault.minted_ausd -= amount_to_burn;
        // Release proportional collateral back to user
        let collateral_released = (amount_to_burn * 15 / 10);
        if vault.collateral_amount >= collateral_released {
            vault.collateral_amount -= collateral_released;
        } else {
            vault.collateral_amount = 0;
        }

        self.total_ausd_supply -= amount_to_burn;

        println!(" [Economy] 🔴 Burned {} $AUSD for '{}' (Collateral released: {})", amount_to_burn, owner, collateral_released);
        Ok(())
    }
}

fn main() {
    println!("==========================================");
    println!("   AURA NETWORK: DAY 7 - $AUSD MONEY      ");
    println!("   Asset: Aura USD | Censorship Risk: ZERO ");
    println!("==========================================");

    // Initialize the Sovereign Economy
    let mut economy = AuraEconomy::new();

    // 1. User Alice deposits native tokens and mints $AUSD
    println!("-> Alice attempts to mint 1,000 $AUSD...");
    match economy.mint_ausd("wallet_alice", 2_000, 1_000) {
        Ok(_) => println!("-> Alice Mint Success!"),
        Err(e) => println!("-> Error: {}", e),
    }

    // 2. User Bob tries to mint without enough collateral
    println!("\n-> Bob attempts to mint 5,000 $AUSD with low collateral...");
    match economy.mint_ausd("wallet_bob", 1_000, 5_000) {
        Ok(_) => println!("-> Bob Mint Success!"),
        Err(e) => println!("-> Rejected correctly: {}", e),
    }

    // 3. Alice burns $AUSD to retrieve her collateral
    println!("\n-> Alice burns 400 $AUSD to unlock collateral...");
    let _ = economy.burn_ausd("wallet_alice", 400);

    println!("\n==========================================");
    println!("   DAY 7 ECONOMY SUMMARY                  ");
    println!("   Total $AUSD Circulating Supply: {}     ", economy.total_ausd_supply);
    println!("   Freeze/Blacklist Functions Present: 0  ");
    println!("   Status: SOVEREIGN MONEY ONLINE         ");
    println!("==========================================");
}