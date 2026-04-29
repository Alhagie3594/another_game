use std::io;
use std::thread;
use std::time::Duration;

fn main() {
    println!("\n╔══════════════════════════════════════════════════════════════╗");
    println!("║     INVENTORY MANAGEMENT SIMULATION                          ║");
    println!("║     Two Warehouses Competing for Market Share               ║");
    println!("╚══════════════════════════════════════════════════════════════╝\n");
    
    println!("📦 BUSINESS SCENARIO:");
    println!("   Two warehouse companies (RED and BLUE) compete.");
    println!("   Each has multiple storage locations with inventory units.");
    println!("   On each turn, a company removes 1 unit from chosen locations.");
    println!("   The company that removes the LAST unit WINS the contract!\n");
    
    println!("Press Enter to start simulation...");
    let mut temp = String::new();
    io::stdin().read_line(&mut temp).unwrap();
    
    let mut input = String::new();
    println!("📊 Enter number of test scenarios: ");
    io::stdin().read_line(&mut input).unwrap();
    let t: usize = input.trim().parse().unwrap();
    
    for test_num in 1..=t {
        println!("\n═══════════════════════════════════════════════════════════════");
        println!("🏭 SCENARIO {}: Warehouse Competition", test_num);
        println!("═══════════════════════════════════════════════════════════════\n");
        
        input.clear();
        println!("   Number of storage locations: ");
        io::stdin().read_line(&mut input).unwrap();
        let n: usize = input.trim().parse().unwrap();
        
        input.clear();
        println!("   Inventory at each location (space-separated): ");
        io::stdin().read_line(&mut input).unwrap();
        let heaps: Vec<u64> = input
            .split_whitespace()
            .map(|x| x.parse().unwrap())
            .collect();
        
        println!("\n📊 Analyzing market competition...\n");
        thread::sleep(Duration::from_millis(500));
        
        // Show current inventory
        println!("📦 Current Inventory Distribution:");
        for (i, &inv) in heaps.iter().enumerate() {
            let bar = "█".repeat(inv as usize);
            println!("   Location {}: {} units {}", i+1, inv, bar);
        }
        
        // Calculate winner using game theory
        let ones = heaps.iter().filter(|&&x| x == 1).count();
        let has_larger = heaps.iter().any(|&x| x > 1);
        let total_moves: u64 = heaps.iter().map(|&x| x - 1).sum();
        
        println!("\n🤔 Strategic Analysis:");
        thread::sleep(Duration::from_millis(300));
        
        if has_larger {
            println!("   ✓ Found high-demand locations (inventory > 1)");
            println!("   • Total moves to reduce to 1: {}", total_moves);
            if total_moves % 2 == 1 {
                println!("   • Advantage: FIRST mover can control the game");
            } else {
                println!("   • Advantage: SECOND mover can mirror strategies");
            }
        } else {
            println!("   • All locations have exactly 1 unit");
            println!("   • Simple game with {} locations", n);
        }
        
        // Determine winner
        let winner = if ones == n {
            if n % 2 == 0 { "SECOND (BLUE)" } else { "FIRST (RED)" }
        } else {
            if total_moves % 2 == 1 { "FIRST (RED)" } else { "SECOND (BLUE)" }
        };
        
        println!("\n🎯 SIMULATION RESULT:");
        println!("   🏆 WINNER: {} Company", winner);
        
        println!("\n💡 BUSINESS INSIGHT:");
        if winner.contains("FIRST") {
            println!("   • Aggressive early-mover advantage");
            println!("   • Launch marketing campaign immediately");
            println!("   • Target high-demand locations first");
        } else {
            println!("   • Defensive strategy wins");
            println!("   • Wait for competitor to make first move");
            println!("   • Focus on protecting key locations");
        }
        
        println!("\n═══════════════════════════════════════════════════════════════");
    }
    
    println!("\n📚 REAL-WORLD APPLICATIONS OF THIS GAME:");
    println!("   1. Supply Chain Management - Inventory optimization");
    println!("   2. Competitive Business Strategy - First-mover advantage");
    println!("   3. Resource Allocation - Fair distribution algorithms");
    println!("   4. Portfolio Management - Strategic rebalancing");
    println!("   5. Military Tactics - Resource deployment");
    println!("\n✅ Simulation Complete!\n");
}
