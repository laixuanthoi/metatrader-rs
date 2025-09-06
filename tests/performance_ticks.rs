use std::time::Instant;
use chrono::{DateTime, Utc, Duration};
use metatrader5_rs::*;

fn main() -> MT5Result<()> {
    println!("=== MT5 Tick Performance Test ===\n");
    
    let mut mt5 = MT5::new();
    
    // Initialize MT5 connection
    if !mt5.initialize(None, None, None, None, None)? {
        println!("Failed to initialize MT5 connection");
        return Ok(());
    }
    
    println!("MT5 connected successfully!");
    
    // Get account info
    if let Some(account) = mt5.account_info()? {
        println!("Account: {}, Balance: {}", account.login, account.balance);
    }
    
    let now = Utc::now();
    let symbol = "EURUSD";
    
    println!("\n=== Testing Tick Retrieval Performance ===");
    
    // Test different tick counts to find bottlenecks
    let test_sizes = vec![100, 500, 1000, 2000, 5000, 10000, 20000, 50000];
    
    for &count in &test_sizes {
        println!("\n--- Testing {} ticks for {} ---", count, symbol);
        
        let start_time = Instant::now();
        
        match mt5.copy_ticks_from(symbol, now, count, COPY_TICKS_ALL) {
            Ok(ticks) => {
                let duration = start_time.elapsed();
                let ticks_per_sec = if duration.as_secs_f64() > 0.0 {
                    ticks.len() as f64 / duration.as_secs_f64()
                } else {
                    0.0
                };
                
                println!("✅ Retrieved {} ticks in {:?}", ticks.len(), duration);
                println!("   Performance: {:.2} ticks/second", ticks_per_sec);
                println!("   Memory usage: ~{:.2} MB", estimate_tick_memory_mb(&ticks));
                
                // Show sample data
                if !ticks.is_empty() {
                    let latest = &ticks[ticks.len() - 1];
                    println!("   Latest tick: Time={}, Bid={}, Ask={}", 
                             latest.time, latest.bid, latest.ask);
                }
                
                // Performance threshold check
                if duration.as_millis() > 5000 {
                    println!("⚠️  WARNING: Slow performance (>5s)");
                }
                if duration.as_millis() > 15000 {
                    println!("❌ CRITICAL: Very slow performance (>15s) - potential bottleneck");
                    break;
                }
            },
            Err(e) => {
                let duration = start_time.elapsed();
                println!("❌ Failed to retrieve {} ticks in {:?}: {}", count, duration, e);
                if count > 10000 {
                    println!("   Skipping larger tests due to failure");
                    break;
                }
            }
        }
        
        // Small delay between tests
        std::thread::sleep(std::time::Duration::from_millis(500));
    }
    
    println!("\n=== Testing Time Range Tick Retrieval ===");
    
    // Test different time ranges
    let time_ranges = vec![
        (Duration::minutes(15), "15 minutes"),
        (Duration::hours(1), "1 hour"),
        (Duration::hours(4), "4 hours"),
        (Duration::hours(12), "12 hours"),
        (Duration::days(1), "1 day"),
        (Duration::days(3), "3 days"),
        (Duration::weeks(1), "1 week"),
    ];
    
    for (duration, desc) in time_ranges {
        println!("\n--- Testing {} range for {} ---", desc, symbol);
        
        let start_time = Instant::now();
        let range_start = now - duration;
        
        match mt5.copy_ticks_range(symbol, range_start, now, COPY_TICKS_ALL) {
            Ok(ticks) => {
                let elapsed = start_time.elapsed();
                let ticks_per_sec = if elapsed.as_secs_f64() > 0.0 {
                    ticks.len() as f64 / elapsed.as_secs_f64()
                } else {
                    0.0
                };
                
                println!("✅ Retrieved {} ticks in {:?}", ticks.len(), elapsed);
                println!("   Performance: {:.2} ticks/second", ticks_per_sec);
                println!("   Time range: {} to {}", range_start.format("%Y-%m-%d %H:%M:%S"), 
                         now.format("%Y-%m-%d %H:%M:%S"));
                
                if elapsed.as_millis() > 10000 {
                    println!("⚠️  WARNING: Slow time range query (>10s)");
                }
            },
            Err(e) => {
                let elapsed = start_time.elapsed();
                println!("❌ Failed to retrieve {} range in {:?}: {}", desc, elapsed, e);
            }
        }
        
        std::thread::sleep(std::time::Duration::from_millis(300));
    }
    
    println!("\n=== Multi-Symbol Tick Performance Test ===");
    
    let symbols = vec!["EURUSD", "GBPUSD", "USDJPY", "AUDUSD", "USDCAD", "NZDUSD", "USDCHF", "EURJPY"];
    let test_count = 1000;
    
    println!("Testing {} ticks for {} symbols simultaneously...", test_count, symbols.len());
    
    let total_start = Instant::now();
    let mut total_ticks = 0;
    let mut successful_symbols = 0;
    
    for symbol in &symbols {
        let start_time = Instant::now();
        
        match mt5.copy_ticks_from(symbol, now, test_count, COPY_TICKS_ALL) {
            Ok(ticks) => {
                let duration = start_time.elapsed();
                total_ticks += ticks.len();
                successful_symbols += 1;
                
                println!("  {} => {} ticks in {:?}", symbol, ticks.len(), duration);
            },
            Err(e) => {
                println!("  {} => Error: {}", symbol, e);
            }
        }
    }
    
    let total_duration = total_start.elapsed();
    println!("\nMulti-symbol summary:");
    println!("  Total ticks: {}", total_ticks);
    println!("  Successful symbols: {}/{}", successful_symbols, symbols.len());
    println!("  Total time: {:?}", total_duration);
    println!("  Overall performance: {:.2} ticks/second", 
             total_ticks as f64 / total_duration.as_secs_f64());
    
    println!("\n=== Performance Test Complete ===");
    
    Ok(())
}

fn estimate_tick_memory_mb(ticks: &[Tick]) -> f64 {
    // Rough estimate: each Tick struct is about 64 bytes
    (ticks.len() * 64) as f64 / (1024.0 * 1024.0)
}