use std::time::Instant;
use chrono::{DateTime, Utc, Duration};
use metatrader5_rs::*;

fn main() -> MT5Result<()> {
    println!("=== MT5 Rate Performance Test ===\n");
    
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
    
    println!("\n=== Testing Rate Retrieval Performance ===");
    
    // Test different rate counts with M1 timeframe
    let test_sizes = vec![100, 500, 1000, 2000, 5000, 10000, 20000, 50000, 100000];
    
    println!("Testing M1 rates retrieval:");
    for &count in &test_sizes {
        println!("\n--- Testing {} M1 rates for {} ---", count, symbol);
        
        let start_time = Instant::now();
        
        match mt5.copy_rates_from(symbol, TIMEFRAME_M1, now, count) {
            Ok(rates) => {
                let duration = start_time.elapsed();
                let rates_per_sec = if duration.as_secs_f64() > 0.0 {
                    rates.len() as f64 / duration.as_secs_f64()
                } else {
                    0.0
                };
                
                println!("✅ Retrieved {} rates in {:?}", rates.len(), duration);
                println!("   Performance: {:.2} rates/second", rates_per_sec);
                println!("   Memory usage: ~{:.2} MB", estimate_rate_memory_mb(&rates));
                
                // Show sample data
                if !rates.is_empty() {
                    let latest = &rates[rates.len() - 1];
                    println!("   Latest rate: Time={}, OHLC=({}, {}, {}, {})", 
                             latest.time, latest.open, latest.high, latest.low, latest.close);
                }
                
                // Performance analysis
                if duration.as_millis() > 10000 {
                    println!("⚠️  WARNING: Slow performance (>10s)");
                }
                if duration.as_millis() > 30000 {
                    println!("❌ CRITICAL: Very slow performance (>30s) - potential bottleneck");
                    break;
                }
            },
            Err(e) => {
                let duration = start_time.elapsed();
                println!("❌ Failed to retrieve {} rates in {:?}: {}", count, duration, e);
                if count > 5000 {
                    println!("   Skipping larger tests due to failure");
                    break;
                }
            }
        }
        
        std::thread::sleep(std::time::Duration::from_millis(500));
    }
    
    println!("\n=== Testing Different Timeframes ===");
    
    let timeframes = vec![
        (TIMEFRAME_M1, "M1", 10000),
        (TIMEFRAME_M5, "M5", 5000),
        (TIMEFRAME_M15, "M15", 2000),
        (TIMEFRAME_M30, "M30", 1000),
        (TIMEFRAME_H1, "H1", 1000),
        (TIMEFRAME_H4, "H4", 500),
        (TIMEFRAME_D1, "D1", 365),
    ];
    
    for (timeframe, name, count) in timeframes {
        println!("\n--- Testing {} {} rates for {} ---", count, name, symbol);
        
        let start_time = Instant::now();
        
        match mt5.copy_rates_from(symbol, timeframe, now, count) {
            Ok(rates) => {
                let duration = start_time.elapsed();
                let rates_per_sec = if duration.as_secs_f64() > 0.0 {
                    rates.len() as f64 / duration.as_secs_f64()
                } else {
                    0.0
                };
                
                println!("✅ {} => {} rates in {:?}", name, rates.len(), duration);
                println!("   Performance: {:.2} rates/second", rates_per_sec);
                
                if !rates.is_empty() {
                    let time_span_hours = (rates.len() as f64) * get_timeframe_minutes(timeframe) / 60.0;
                    println!("   Data span: ~{:.1} hours of market data", time_span_hours);
                }
            },
            Err(e) => {
                println!("❌ {} => Error: {}", name, e);
            }
        }
        
        std::thread::sleep(std::time::Duration::from_millis(300));
    }
    
    println!("\n=== Testing Time Range Rate Retrieval ===");
    
    let time_ranges = vec![
        (Duration::days(1), "1 day", TIMEFRAME_M15),
        (Duration::days(7), "1 week", TIMEFRAME_H1),
        (Duration::days(30), "1 month", TIMEFRAME_H4),
        (Duration::days(90), "3 months", TIMEFRAME_D1),
        (Duration::days(365), "1 year", TIMEFRAME_D1),
    ];
    
    for (duration, desc, timeframe) in time_ranges {
        println!("\n--- Testing {} range with {:?} ---", desc, timeframe);
        
        let start_time = Instant::now();
        let range_start = now - duration;
        
        match mt5.copy_rates_range(symbol, timeframe, range_start, now) {
            Ok(rates) => {
                let elapsed = start_time.elapsed();
                let rates_per_sec = if elapsed.as_secs_f64() > 0.0 {
                    rates.len() as f64 / elapsed.as_secs_f64()
                } else {
                    0.0
                };
                
                println!("✅ Retrieved {} rates in {:?}", rates.len(), elapsed);
                println!("   Performance: {:.2} rates/second", rates_per_sec);
                println!("   Time range: {} to {}", 
                         range_start.format("%Y-%m-%d %H:%M:%S"), 
                         now.format("%Y-%m-%d %H:%M:%S"));
                
                if elapsed.as_millis() > 15000 {
                    println!("⚠️  WARNING: Slow time range query (>15s)");
                }
            },
            Err(e) => {
                let elapsed = start_time.elapsed();
                println!("❌ Failed to retrieve {} range in {:?}: {}", desc, elapsed, e);
            }
        }
        
        std::thread::sleep(std::time::Duration::from_millis(500));
    }
    
    println!("\n=== Multi-Symbol Rate Performance Test ===");
    
    let symbols = vec!["EURUSD", "GBPUSD", "USDJPY", "AUDUSD", "USDCAD", "NZDUSD", "USDCHF", "EURJPY"];
    let test_count = 1000;
    let timeframe = TIMEFRAME_H1;
    
    println!("Testing {} H1 rates for {} symbols simultaneously...", test_count, symbols.len());
    
    let total_start = Instant::now();
    let mut total_rates = 0;
    let mut successful_symbols = 0;
    
    for symbol in &symbols {
        let start_time = Instant::now();
        
        match mt5.copy_rates_from(symbol, timeframe, now, test_count) {
            Ok(rates) => {
                
                let duration = start_time.elapsed();
                total_rates += rates.len();
                successful_symbols += 1;
                
                println!("  {} => {} rates in {:?}", symbol, rates.len(), duration);
                
                if !rates.is_empty() {
                    let latest = &rates[rates.len() - 1];
                    println!("    Latest: O={:.5} H={:.5} L={:.5} C={:.5}", 
                             latest.open, latest.high, latest.low, latest.close);
                }
            },
            Err(e) => {
                println!("  {} => Error: {}", symbol, e);
            }
        }
    }
    
    let total_duration = total_start.elapsed();
    println!("\nMulti-symbol summary:");
    println!("  Total rates: {}", total_rates);
    println!("  Successful symbols: {}/{}", successful_symbols, symbols.len());
    println!("  Total time: {:?}", total_duration);
    println!("  Overall performance: {:.2} rates/second", 
             total_rates as f64 / total_duration.as_secs_f64());
    
    println!("\n=== Testing Position-Based Retrieval ===");
    
    let position_tests = vec![1000, 5000, 10000, 20000];
    
    for &count in &position_tests {
        println!("\n--- Testing {} rates from position 0 ---", count);
        
        let start_time = Instant::now();
        
        match mt5.copy_rates_from_pos(symbol, TIMEFRAME_M1, 0, count) {
            Ok(rates) => {
                let duration = start_time.elapsed();
                println!("✅ Retrieved {} rates from position in {:?}", rates.len(), duration);
                
                if duration.as_millis() > 5000 {
                    println!("⚠️  WARNING: Slow position-based query");
                }
            },
            Err(e) => {
                println!("❌ Failed position-based retrieval: {}", e);
            }
        }
    }
    
    println!("\n=== Performance Test Complete ===");
    
    Ok(())
}

fn estimate_rate_memory_mb(rates: &[Rate]) -> f64 {
    // Rough estimate: each Rate struct is about 64 bytes
    (rates.len() * 64) as f64 / (1024.0 * 1024.0)
}

fn get_timeframe_minutes(timeframe: i32) -> f64 {
    match timeframe {
        TIMEFRAME_M1 => 1.0,
        TIMEFRAME_M5 => 5.0,
        TIMEFRAME_M15 => 15.0,
        TIMEFRAME_M30 => 30.0,
        TIMEFRAME_H1 => 60.0,
        TIMEFRAME_H4 => 240.0,
        TIMEFRAME_D1 => 1440.0,
        _ => 1.0,
    }
}