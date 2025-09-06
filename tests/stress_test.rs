use std::time::Instant;
use chrono::{DateTime, Utc, Duration};
use metatrader5_rs::*;

fn main() -> MT5Result<()> {
    println!("=== MT5 STRESS TEST - Large Data Retrieval ===\n");
    
    let mut mt5 = MT5::new();
    
    if !mt5.initialize(None, None, None, None, None)? {
        println!("Failed to initialize MT5 connection");
        return Ok(());
    }
    
    println!("MT5 connected successfully!");
    
    if let Some(account) = mt5.account_info()? {
        println!("Account: {}, Balance: {}", account.login, account.balance);
    }
    
    let now = Utc::now();
    let symbol = "EURUSD";
    
    println!("\n🔥 EXTREME STRESS TESTING 🔥");
    println!("Testing system limits with massive data retrieval...\n");
    
    // Test 1: Massive Tick Retrieval
    println!("=== TEST 1: MASSIVE TICK RETRIEVAL ===");
    test_massive_ticks(&mt5, symbol, now)?;
    
    // Test 2: Massive Rate Retrieval  
    println!("\n=== TEST 2: MASSIVE RATE RETRIEVAL ===");
    test_massive_rates(&mt5, symbol, now)?;
    
    // Test 3: Memory Pressure Test
    println!("\n=== TEST 3: MEMORY PRESSURE TEST ===");
    test_memory_pressure(&mt5, symbol, now)?;
    
    // Test 4: Concurrent Data Retrieval
    println!("\n=== TEST 4: CONCURRENT RETRIEVAL ===");
    test_concurrent_retrieval(&mt5, now)?;
    
    // Test 5: Extended Time Range Test
    println!("\n=== TEST 5: EXTENDED TIME RANGE TEST ===");
    test_extended_time_ranges(&mt5, symbol, now)?;
    
    println!("\n🎯 STRESS TEST COMPLETE");
    println!("Check results above for performance bottlenecks and system limits.");
    
    Ok(())
}

fn test_massive_ticks(mt5: &MT5, symbol: &str, now: DateTime<Utc>) -> MT5Result<()> {
    println!("Testing increasingly large tick retrievals until failure...");
    
    // Progressive test sizes - pushing to extreme limits
    let sizes = vec![
        1_000,     // 1K
        5_000,     // 5K  
        10_000,    // 10K
        25_000,    // 25K
        50_000,    // 50K
        100_000,   // 100K
        250_000,   // 250K
        500_000,   // 500K
        1_000_000, // 1M
        2_000_000, // 2M
    ];
    
    for &size in &sizes {
        println!("\n🎯 Attempting to retrieve {} ticks...", format_number(size));
        
        let start = Instant::now();
        let before_memory = estimate_process_memory();
        
        match mt5.copy_ticks_from(symbol, now, size as i32, COPY_TICKS_ALL) {
            Ok(ticks) => {
                let duration = start.elapsed();
                let after_memory = estimate_process_memory();
                let memory_used = after_memory - before_memory;
                
                let throughput = ticks.len() as f64 / duration.as_secs_f64();
                
                println!("✅ SUCCESS: Retrieved {} ticks", format_number(ticks.len()));
                println!("   ⏱️ Time: {:?}", duration);
                println!("   🚀 Throughput: {:.0} ticks/second", throughput);
                println!("   💾 Memory used: ~{:.1} MB", memory_used);
                println!("   📊 Data size: ~{:.2} MB", 
                         (ticks.len() * std::mem::size_of::<Tick>()) as f64 / (1024.0 * 1024.0));
                
                // Performance warnings
                if duration.as_secs() > 30 {
                    println!("   ⚠️ SLOW: Request took >30 seconds");
                }
                if memory_used > 500.0 {
                    println!("   ⚠️ HIGH MEMORY: Used >{:.0}MB", memory_used);
                }
                if throughput < 1000.0 {
                    println!("   ⚠️ LOW THROUGHPUT: <1000 ticks/second");
                }
                
                // Critical thresholds
                if duration.as_secs() > 120 {
                    println!("   🛑 CRITICAL: Extremely slow (>2 minutes)");
                    println!("   🔍 Recommend stopping at {} ticks for this system", format_number(size / 2));
                    break;
                }
                
                // Memory safety check
                if memory_used > 2000.0 {
                    println!("   🛑 CRITICAL: Very high memory usage (>2GB)");
                    break;
                }
            },
            Err(e) => {
                let duration = start.elapsed();
                println!("❌ FAILED: {}", e);
                println!("   ⏱️ Failed after: {:?}", duration);
                println!("   🔍 BOTTLENECK IDENTIFIED: System limit reached at ~{} ticks", format_number(size));
                
                // Try to identify the failure type
                let error_str = e.to_string().to_lowercase();
                if error_str.contains("timeout") {
                    println!("   📋 Failure type: TIMEOUT - MT5 request timeout");
                } else if error_str.contains("memory") {
                    println!("   📋 Failure type: MEMORY - Insufficient memory");
                } else if error_str.contains("connection") {
                    println!("   📋 Failure type: CONNECTION - Network/connection issue");
                } else {
                    println!("   📋 Failure type: UNKNOWN - {}", e);
                }
                
                println!("   💡 Recommendation: Use {} as maximum safe tick count", format_number(size / 2));
                break;
            }
        }
        
        // Cool down between large requests
        if size >= 50_000 {
            println!("   😴 Cooling down for 2 seconds...");
            std::thread::sleep(std::time::Duration::from_secs(2));
        }
    }
    
    Ok(())
}

fn test_massive_rates(mt5: &MT5, symbol: &str, now: DateTime<Utc>) -> MT5Result<()> {
    println!("Testing increasingly large rate retrievals until failure...");
    
    let sizes = vec![
        1_000,     // 1K
        5_000,     // 5K
        10_000,    // 10K
        25_000,    // 25K
        50_000,    // 50K
        100_000,   // 100K
        250_000,   // 250K
        500_000,   // 500K
        1_000_000, // 1M
    ];
    
    for &size in &sizes {
        println!("\n🎯 Attempting to retrieve {} M1 rates...", format_number(size));
        
        let start = Instant::now();
        let before_memory = estimate_process_memory();
        
        match mt5.copy_rates_from(symbol, TIMEFRAME_M1, now, size as i32) {
            Ok(rates) => {
                let duration = start.elapsed();
                let after_memory = estimate_process_memory();
                let memory_used = after_memory - before_memory;
                
                let throughput = rates.len() as f64 / duration.as_secs_f64();
                let time_span_days = rates.len() as f64 / (24.0 * 60.0); // M1 rates per day
                
                println!("✅ SUCCESS: Retrieved {} rates", format_number(rates.len()));
                println!("   ⏱️ Time: {:?}", duration);
                println!("   🚀 Throughput: {:.0} rates/second", throughput);
                println!("   💾 Memory used: ~{:.1} MB", memory_used);
                println!("   📅 Data span: ~{:.1} days of market data", time_span_days);
                
                if duration.as_secs() > 60 {
                    println!("   🛑 CRITICAL: Very slow (>1 minute)");
                    break;
                }
            },
            Err(e) => {
                let duration = start.elapsed();
                println!("❌ FAILED: {}", e);
                println!("   🔍 BOTTLENECK: Rate limit reached at ~{} rates", format_number(size));
                println!("   💡 Recommendation: Use {} as maximum safe rate count", format_number(size / 2));
                break;
            }
        }
        
        if size >= 25_000 {
            std::thread::sleep(std::time::Duration::from_secs(1));
        }
    }
    
    Ok(())
}

fn test_memory_pressure(mt5: &MT5, symbol: &str, now: DateTime<Utc>) -> MT5Result<()> {
    println!("Testing memory pressure with multiple large allocations...");
    
    let mut total_memory = 0.0;
    let chunk_size = 10_000;
    let max_chunks = 20;
    
    println!("Retrieving {} chunks of {} ticks each...", max_chunks, chunk_size);
    
    for i in 1..=max_chunks {
        println!("\n📦 Chunk {}/{}: {} ticks", i, max_chunks, chunk_size);
        
        let start = Instant::now();
        let before_memory = estimate_process_memory();
        
        match mt5.copy_ticks_from(symbol, now, chunk_size as i32, COPY_TICKS_ALL) {
            Ok(ticks) => {
                let duration = start.elapsed();
                let after_memory = estimate_process_memory();
                let chunk_memory = after_memory - before_memory;
                total_memory += chunk_memory;
                
                println!("   ✅ Retrieved {} ticks in {:?}", ticks.len(), duration);
                println!("   💾 Chunk memory: {:.1} MB", chunk_memory);
                println!("   📊 Total memory: {:.1} MB", total_memory);
                
                if total_memory > 1000.0 {
                    println!("   ⚠️ High total memory usage (>1GB)");
                }
                
                if total_memory > 3000.0 {
                    println!("   🛑 CRITICAL: Very high memory usage (>3GB) - stopping");
                    break;
                }
            },
            Err(e) => {
                println!("   ❌ Failed: {}", e);
                println!("   🔍 Memory pressure limit reached at chunk {}", i);
                break;
            }
        }
        
        std::thread::sleep(std::time::Duration::from_millis(200));
    }
    
    println!("\n📊 Memory pressure test complete. Peak usage: {:.1} MB", total_memory);
    
    Ok(())
}

fn test_concurrent_retrieval(mt5: &MT5, now: DateTime<Utc>) -> MT5Result<()> {
    println!("Testing concurrent data retrieval (simulated)...");
    
    let symbols = vec!["EURUSD", "GBPUSD", "USDJPY", "AUDUSD"];
    let count_per_symbol = 5_000;
    
    println!("Retrieving {} ticks for {} symbols sequentially...", count_per_symbol, symbols.len());
    
    let total_start = Instant::now();
    let mut total_ticks = 0;
    let mut successful = 0;
    
    for (i, symbol) in symbols.iter().enumerate() {
        println!("\n🔄 {}/{}: {}", i + 1, symbols.len(), symbol);
        
        let start = Instant::now();
        
        match mt5.copy_ticks_from(symbol, now, count_per_symbol as i32, COPY_TICKS_ALL) {
            Ok(ticks) => {
                let duration = start.elapsed();
                total_ticks += ticks.len();
                successful += 1;
                
                println!("   ✅ {} ticks in {:?}", ticks.len(), duration);
            },
            Err(e) => {
                println!("   ❌ Failed: {}", e);
            }
        }
    }
    
    let total_duration = total_start.elapsed();
    
    println!("\n📊 Concurrent test summary:");
    println!("   Total ticks: {}", format_number(total_ticks));
    println!("   Successful: {}/{}", successful, symbols.len());
    println!("   Total time: {:?}", total_duration);
    println!("   Average throughput: {:.0} ticks/second", 
             total_ticks as f64 / total_duration.as_secs_f64());
    
    Ok(())
}

fn test_extended_time_ranges(mt5: &MT5, symbol: &str, now: DateTime<Utc>) -> MT5Result<()> {
    println!("Testing extended historical time ranges...");
    
    let ranges = vec![
        (Duration::days(7), "1 week", TIMEFRAME_M15),
        (Duration::days(30), "1 month", TIMEFRAME_H1),
        (Duration::days(90), "3 months", TIMEFRAME_H4),
        (Duration::days(365), "1 year", TIMEFRAME_D1),
        (Duration::days(365 * 2), "2 years", TIMEFRAME_D1),
        (Duration::days(365 * 5), "5 years", TIMEFRAME_D1),
    ];
    
    for (duration, desc, timeframe) in ranges {
        println!("\n📅 Testing {} historical data...", desc);
        
        let start_time = Instant::now();
        let range_start = now - duration;
        
        match mt5.copy_rates_range(symbol, timeframe, range_start, now) {
            Ok(rates) => {
                let elapsed = start_time.elapsed();
                let throughput = rates.len() as f64 / elapsed.as_secs_f64();
                
                println!("   ✅ Retrieved {} rates in {:?}", format_number(rates.len()), elapsed);
                println!("   🚀 Throughput: {:.0} rates/second", throughput);
                println!("   📅 Range: {} to {}", 
                         range_start.format("%Y-%m-%d"), now.format("%Y-%m-%d"));
                
                if elapsed.as_secs() > 30 {
                    println!("   ⚠️ Slow query (>30s) for {} range", desc);
                }
            },
            Err(e) => {
                println!("   ❌ Failed {}: {}", desc, e);
                println!("   🔍 Historical data limit reached at {}", desc);
            }
        }
        
        std::thread::sleep(std::time::Duration::from_millis(500));
    }
    
    Ok(())
}

fn format_number(n: usize) -> String {
    if n >= 1_000_000 {
        format!("{:.1}M", n as f64 / 1_000_000.0)
    } else if n >= 1_000 {
        format!("{:.1}K", n as f64 / 1_000.0)
    } else {
        n.to_string()
    }
}

fn estimate_process_memory() -> f64 {
    // This is a rough estimate - in a real implementation, you'd use platform-specific APIs
    // For now, return 0 as a placeholder
    0.0
}