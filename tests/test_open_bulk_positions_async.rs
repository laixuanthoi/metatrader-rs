use std::time::Instant;
use std::sync::{Arc, Mutex};
use tokio::time::{sleep, Duration};
use metatrader5_rs::*;

#[derive(Debug, Clone)]
struct BulkPositionConfig {
    symbol: String,
    volume: f64,
    order_type: i32,
    magic_base: u64,
    count: usize,
    comment: String,
}

#[derive(Debug)]
struct BulkOpenResult {
    symbol: String,
    attempted: usize,
    successful: usize,
    failed: usize,
    tickets: Vec<u64>,
    duration: Duration,
    errors: Vec<String>,
}

#[tokio::main]
async fn main() -> MT5Result<()> {
    println!("=== MT5 Async Open Bulk Positions Test ===\n");
    
    let mut mt5 = MT5::new();
    
    // Initialize MT5 connection
    if !mt5.initialize(None, None, None, None, None)? {
        println!("❌ Failed to initialize MT5 connection");
        return Ok(());
    }
    
    println!("✅ MT5 connected successfully!");
    
    // Get account info
    if let Some(account) = mt5.account_info()? {
        println!("📊 Account: {}, Balance: ${:.2}, Equity: ${:.2}", 
                 account.login, account.balance, account.equity);
        
        if !account.trade_allowed {
            println!("⚠️ WARNING: Trading not allowed on this account");
            println!("ℹ️ This test will attempt to open positions but may be rejected");
        }
        
        println!("💰 Free Margin: ${:.2}, Leverage: 1:{}", 
                 account.margin_free, account.leverage);
    }
    
    // Wrap MT5 in Arc<Mutex<>> for thread-safe sharing across async tasks
    let mt5 = Arc::new(Mutex::new(mt5));
    
    // Run comprehensive bulk open positions tests
    println!("\n🧪 Starting Open Bulk Positions Tests...\n");
    
    // Test 1: Check initial state and available symbols
    test_initial_setup(&mt5).await?;
    
    // Test 2: Basic bulk open (single symbol)
    test_basic_bulk_open(&mt5).await?;
    
    // Test 3: Multi-symbol bulk open
    test_multi_symbol_bulk_open(&mt5).await?;
    
    // Test 4: Bulk open with different order types
    test_mixed_order_types_bulk_open(&mt5).await?;
    
    // Test 5: Batched bulk open (rate limiting)
    test_batched_bulk_open(&mt5, 5).await?;
    
    // Test 6: Bulk open with concurrency control
    test_concurrency_controlled_bulk_open(&mt5, 10).await?;
    
    // Test 7: Bulk open with retry mechanism
    test_bulk_open_with_retry(&mt5, 3).await?;
    
    // Test 8: Stress test bulk open (large volume)
    test_stress_bulk_open(&mt5).await?;
    
    // Test 9: Risk-managed bulk open (volume scaling)
    test_risk_managed_bulk_open(&mt5).await?;
    
    // Test 10: Clean up all test positions
    test_cleanup_positions(&mt5).await?;
    
    println!("\n🎉 Open Bulk Positions Tests Complete!");
    println!("✅ All test scenarios executed successfully");
    
    Ok(())
}

async fn test_initial_setup(mt5: &Arc<Mutex<MT5>>) -> MT5Result<()> {
    println!("=== Test 1: Initial Setup and Symbol Validation ===");
    
    // Check available symbols
    let available_symbols = get_available_symbols(mt5).await?;
    println!("📊 Available symbols for testing: {}", available_symbols.len());
    
    if available_symbols.len() < 3 {
        println!("⚠️ WARNING: Limited symbols available ({} found)", available_symbols.len());
        println!("ℹ️ Some tests may be skipped");
    }
    
    // Display symbol details
    for (i, symbol) in available_symbols.iter().take(5).enumerate() {
        if let Some(info) = get_symbol_info(mt5, symbol).await? {
            println!("   {}. {} - Bid: {:.5}, Ask: {:.5}, Spread: {} points", 
                     i + 1, symbol, info.bid, info.ask, info.spread);
            println!("      Volume limits: Min={:.2}, Max={:.2}, Step={:.2}",
                     info.volume_min, info.volume_max, info.volume_step);
        }
    }
    
    // Check current positions
    let current_positions = get_all_positions(mt5).await?;
    println!("\n📋 Current state:");
    println!("   Open positions: {}", current_positions.len());
    
    if !current_positions.is_empty() {
        let total_profit: f64 = current_positions.iter().map(|p| p.profit).sum();
        println!("   Total P&L: ${:.2}", total_profit);
    }
    
    Ok(())
}

async fn test_basic_bulk_open(mt5: &Arc<Mutex<MT5>>) -> MT5Result<()> {
    println!("\n=== Test 2: Basic Bulk Open (Single Symbol) ===");
    
    let config = BulkPositionConfig {
        symbol: "EURUSD".to_string(),
        volume: 0.01,
        order_type: ORDER_TYPE_BUY,
        magic_base: 100000,
        count: 5,
        comment: "Basic Bulk Test".to_string(),
    };
    
    println!("🎯 Opening {} {} positions for {}", 
             config.count, get_order_type_name(config.order_type), config.symbol);
    
    let result = open_bulk_positions_concurrent(mt5, &[config]).await?;
    
    if let Some(symbol_result) = result.first() {
        println!("\n📊 Basic Bulk Open Results:");
        println!("   Symbol: {}", symbol_result.symbol);
        println!("   Attempted: {}", symbol_result.attempted);
        println!("   Successful: {}", symbol_result.successful);
        println!("   Failed: {}", symbol_result.failed);
        println!("   Success Rate: {:.1}%", 
                 (symbol_result.successful as f64 / symbol_result.attempted as f64) * 100.0);
        println!("   Total Duration: {:?}", symbol_result.duration);
        println!("   Average per Position: {:?}", 
                 symbol_result.duration / symbol_result.attempted.max(1) as u32);
        
        if !symbol_result.errors.is_empty() {
            println!("   Errors encountered:");
            for (i, error) in symbol_result.errors.iter().take(3).enumerate() {
                println!("      {}. {}", i + 1, error);
            }
        }
        
        if !symbol_result.tickets.is_empty() {
            println!("   Position tickets: {:?}", &symbol_result.tickets[..symbol_result.tickets.len().min(5)]);
        }
    }
    
    Ok(())
}

async fn test_multi_symbol_bulk_open(mt5: &Arc<Mutex<MT5>>) -> MT5Result<()> {
    println!("\n=== Test 3: Multi-Symbol Bulk Open ===");
    
    let symbols = ["EURUSD", "GBPUSD", "USDJPY", "AUDUSD"];
    let mut configs = Vec::new();
    
    for (i, symbol) in symbols.iter().enumerate() {
        configs.push(BulkPositionConfig {
            symbol: symbol.to_string(),
            volume: 0.01,
            order_type: if i % 2 == 0 { ORDER_TYPE_BUY } else { ORDER_TYPE_SELL },
            magic_base: 200000 + (i as u64 * 1000),
            count: 3,
            comment: format!("Multi-Symbol {}", symbol),
        });
    }
    
    println!("🎯 Opening positions across {} symbols ({} positions each)", 
             configs.len(), configs[0].count);
    
    let results = open_bulk_positions_concurrent(mt5, &configs).await?;
    
    println!("\n📊 Multi-Symbol Bulk Open Results:");
    let mut total_attempted = 0;
    let mut total_successful = 0;
    let mut total_failed = 0;
    
    for result in &results {
        total_attempted += result.attempted;
        total_successful += result.successful;
        total_failed += result.failed;
        
        println!("   {}: {}/{} successful ({:.1}%) in {:?}", 
                 result.symbol, result.successful, result.attempted,
                 (result.successful as f64 / result.attempted as f64) * 100.0,
                 result.duration);
    }
    
    println!("\n📈 Overall Summary:");
    println!("   Total Attempted: {}", total_attempted);
    println!("   Total Successful: {}", total_successful);
    println!("   Total Failed: {}", total_failed);
    println!("   Overall Success Rate: {:.1}%", 
             (total_successful as f64 / total_attempted as f64) * 100.0);
    
    Ok(())
}

async fn test_mixed_order_types_bulk_open(mt5: &Arc<Mutex<MT5>>) -> MT5Result<()> {
    println!("\n=== Test 4: Mixed Order Types Bulk Open ===");
    
    let symbol = "EURUSD";
    let order_types = [
        (ORDER_TYPE_BUY, "BUY"),
        (ORDER_TYPE_SELL, "SELL"),
    ];
    
    let mut configs = Vec::new();
    
    for (i, (order_type, type_name)) in order_types.iter().enumerate() {
        configs.push(BulkPositionConfig {
            symbol: symbol.to_string(),
            volume: 0.01,
            order_type: *order_type,
            magic_base: 300000 + (i as u64 * 100),
            count: 4,
            comment: format!("Mixed Types {}", type_name),
        });
    }
    
    println!("🎯 Opening mixed order types for {}", symbol);
    for config in &configs {
        println!("   {} {} positions (magic: {})", 
                 config.count, get_order_type_name(config.order_type), config.magic_base);
    }
    
    let results = open_bulk_positions_sequential(mt5, &configs).await?;
    
    println!("\n📊 Mixed Order Types Results:");
    for result in &results {
        println!("   {} positions: {}/{} successful ({:.1}%)", 
                 get_order_type_name(configs.iter()
                     .find(|c| c.symbol == result.symbol)
                     .map(|c| c.order_type).unwrap_or(0)),
                 result.successful, result.attempted,
                 (result.successful as f64 / result.attempted as f64) * 100.0);
    }
    
    Ok(())
}

async fn test_batched_bulk_open(mt5: &Arc<Mutex<MT5>>, batch_size: usize) -> MT5Result<()> {
    println!("\n=== Test 5: Batched Bulk Open (batch size: {}) ===", batch_size);
    
    let config = BulkPositionConfig {
        symbol: "GBPUSD".to_string(),
        volume: 0.01,
        order_type: ORDER_TYPE_BUY,
        magic_base: 400000,
        count: 12,
        comment: "Batched Test".to_string(),
    };
    
    println!("🎯 Opening {} positions in batches of {}", config.count, batch_size);
    
    let result = open_bulk_positions_batched(mt5, &config, batch_size).await?;
    
    println!("\n📊 Batched Bulk Open Results:");
    println!("   Total Attempted: {}", result.attempted);
    println!("   Total Successful: {}", result.successful);
    println!("   Success Rate: {:.1}%", 
             (result.successful as f64 / result.attempted as f64) * 100.0);
    println!("   Total Duration: {:?}", result.duration);
    println!("   Batches Used: {}", (result.attempted + batch_size - 1) / batch_size);
    
    Ok(())
}

async fn test_concurrency_controlled_bulk_open(mt5: &Arc<Mutex<MT5>>, max_concurrent: usize) -> MT5Result<()> {
    println!("\n=== Test 6: Concurrency Controlled Bulk Open (max concurrent: {}) ===", max_concurrent);
    
    let configs = vec![
        BulkPositionConfig {
            symbol: "USDJPY".to_string(),
            volume: 0.01,
            order_type: ORDER_TYPE_BUY,
            magic_base: 500000,
            count: 8,
            comment: "Concurrency Test JPY".to_string(),
        },
        BulkPositionConfig {
            symbol: "AUDUSD".to_string(),
            volume: 0.01,
            order_type: ORDER_TYPE_SELL,
            magic_base: 500100,
            count: 8,
            comment: "Concurrency Test AUD".to_string(),
        },
    ];
    
    println!("🎯 Opening positions with max {} concurrent operations", max_concurrent);
    
    let results = open_bulk_positions_with_semaphore(mt5, &configs, max_concurrent).await?;
    
    println!("\n📊 Concurrency Controlled Results:");
    for result in &results {
        println!("   {}: {}/{} successful ({:.1}%) in {:?}", 
                 result.symbol, result.successful, result.attempted,
                 (result.successful as f64 / result.attempted as f64) * 100.0,
                 result.duration);
    }
    
    Ok(())
}

async fn test_bulk_open_with_retry(mt5: &Arc<Mutex<MT5>>, max_retries: usize) -> MT5Result<()> {
    println!("\n=== Test 7: Bulk Open with Retry Mechanism (max retries: {}) ===", max_retries);
    
    let config = BulkPositionConfig {
        symbol: "USDCHF".to_string(),
        volume: 0.01,
        order_type: ORDER_TYPE_BUY,
        magic_base: 600000,
        count: 6,
        comment: "Retry Test".to_string(),
    };
    
    println!("🎯 Opening {} positions with retry mechanism", config.count);
    
    let result = open_bulk_positions_with_retry(mt5, &config, max_retries).await?;
    
    println!("\n📊 Retry-enabled Bulk Open Results:");
    println!("   Final Successful: {}/{}", result.successful, result.attempted);
    println!("   Success Rate: {:.1}%", 
             (result.successful as f64 / result.attempted as f64) * 100.0);
    println!("   Total Duration: {:?}", result.duration);
    
    if !result.errors.is_empty() {
        println!("   Persistent Errors: {}", result.errors.len());
    }
    
    Ok(())
}

async fn test_stress_bulk_open(mt5: &Arc<Mutex<MT5>>) -> MT5Result<()> {
    println!("\n=== Test 8: Stress Test Bulk Open ===");
    
    let configs = vec![
        BulkPositionConfig {
            symbol: "EURUSD".to_string(),
            volume: 0.01,
            order_type: ORDER_TYPE_BUY,
            magic_base: 700000,
            count: 15,
            comment: "Stress Test EUR".to_string(),
        },
        BulkPositionConfig {
            symbol: "GBPUSD".to_string(),
            volume: 0.01,
            order_type: ORDER_TYPE_SELL,
            magic_base: 700100,
            count: 15,
            comment: "Stress Test GBP".to_string(),
        },
        BulkPositionConfig {
            symbol: "USDJPY".to_string(),
            volume: 0.01,
            order_type: ORDER_TYPE_BUY,
            magic_base: 700200,
            count: 15,
            comment: "Stress Test JPY".to_string(),
        },
    ];
    
    let total_positions: usize = configs.iter().map(|c| c.count).sum();
    println!("🎯 STRESS TEST: Opening {} total positions across {} symbols", 
             total_positions, configs.len());
    println!("⚠️ This may take several minutes and use significant resources");
    
    let start_time = Instant::now();
    let results = open_bulk_positions_concurrent(mt5, &configs).await?;
    let total_duration = start_time.elapsed();
    
    println!("\n📊 Stress Test Results:");
    let mut total_successful = 0;
    let mut total_attempted = 0;
    
    for result in &results {
        total_attempted += result.attempted;
        total_successful += result.successful;
        println!("   {}: {}/{} ({:.1}%)", 
                 result.symbol, result.successful, result.attempted,
                 (result.successful as f64 / result.attempted as f64) * 100.0);
    }
    
    println!("\n🔥 Stress Test Summary:");
    println!("   Total Positions Attempted: {}", total_attempted);
    println!("   Total Positions Opened: {}", total_successful);
    println!("   Overall Success Rate: {:.1}%", 
             (total_successful as f64 / total_attempted as f64) * 100.0);
    println!("   Total Execution Time: {:?}", total_duration);
    println!("   Average Time per Position: {:?}", 
             total_duration / total_attempted.max(1) as u32);
    
    if total_successful >= total_attempted * 8 / 10 {
        println!("   🎉 STRESS TEST PASSED (>80% success rate)");
    } else {
        println!("   ⚠️ STRESS TEST WARNING (low success rate)");
    }
    
    Ok(())
}

async fn test_risk_managed_bulk_open(mt5: &Arc<Mutex<MT5>>) -> MT5Result<()> {
    println!("\n=== Test 9: Risk-Managed Bulk Open ===");
    
    // Get account info for risk calculation
    let account = {
        let mt5_guard = mt5.lock().unwrap();
        mt5_guard.account_info()?
    };
    
    if let Some(acc) = account {
        let max_risk_amount = acc.margin_free * 0.05; // Use 5% of free margin
        let position_margin = 100.0; // Estimated margin per 0.01 lot
        let max_positions = (max_risk_amount / position_margin) as usize;
        
        println!("💰 Risk Management:");
        println!("   Free Margin: ${:.2}", acc.margin_free);
        println!("   Max Risk (5%): ${:.2}", max_risk_amount);
        println!("   Max Safe Positions: {}", max_positions);
        
        let safe_count = max_positions.min(10).max(2); // Between 2-10 positions
        
        let config = BulkPositionConfig {
            symbol: "NZDUSD".to_string(),
            volume: 0.01,
            order_type: ORDER_TYPE_BUY,
            magic_base: 800000,
            count: safe_count,
            comment: "Risk Managed Test".to_string(),
        };
        
        println!("🎯 Opening {} risk-managed positions", config.count);
        
        let result = open_bulk_positions_with_risk_check(mt5, &config).await?;
        
        println!("\n📊 Risk-Managed Results:");
        println!("   Positions Opened: {}/{}", result.successful, result.attempted);
        println!("   Success Rate: {:.1}%", 
                 (result.successful as f64 / result.attempted as f64) * 100.0);
        println!("   Duration: {:?}", result.duration);
        
        // Check final margin state
        let final_account = {
            let mt5_guard = mt5.lock().unwrap();
            mt5_guard.account_info()?
        };
        
        if let Some(final_acc) = final_account {
            let margin_used = acc.margin_free - final_acc.margin_free;
            println!("   Margin Used: ${:.2}", margin_used);
            println!("   Remaining Free Margin: ${:.2}", final_acc.margin_free);
        }
    }
    
    Ok(())
}

async fn test_cleanup_positions(mt5: &Arc<Mutex<MT5>>) -> MT5Result<()> {
    println!("\n=== Test 10: Cleanup Test Positions ===");
    
    // Get all positions with our test magic numbers
    let all_positions = get_all_positions(mt5).await?;
    let test_positions: Vec<_> = all_positions.into_iter()
        .filter(|pos| pos.magic >= 100000 && pos.magic < 900000)
        .collect();
    
    if test_positions.is_empty() {
        println!("📭 No test positions to clean up");
        return Ok(());
    }
    
    println!("🧹 Cleaning up {} test positions", test_positions.len());
    
    let start_time = Instant::now();
    let mut closed_count = 0;
    
    for position in test_positions {
        if close_single_position_simple(mt5, &position).await? {
            closed_count += 1;
            println!("   ✅ Closed: {} {} ({})", 
                     position.symbol, position.ticket, position.magic);
        } else {
            println!("   ❌ Failed to close: {} {} ({})", 
                     position.symbol, position.ticket, position.magic);
        }
        
        // Small delay between closes
        sleep(Duration::from_millis(100)).await;
    }
    
    let duration = start_time.elapsed();
    
    println!("\n🧹 Cleanup Results:");
    println!("   Positions Closed: {}", closed_count);
    println!("   Cleanup Duration: {:?}", duration);
    
    // Final verification
    sleep(Duration::from_secs(1)).await;
    let remaining_test_positions = get_all_positions(mt5).await?
        .into_iter()
        .filter(|pos| pos.magic >= 100000 && pos.magic < 900000)
        .count();
    
    if remaining_test_positions == 0 {
        println!("   🎉 All test positions successfully cleaned up!");
    } else {
        println!("   ⚠️ {} test positions still remain", remaining_test_positions);
    }
    
    Ok(())
}

// Helper functions

async fn get_available_symbols(mt5: &Arc<Mutex<MT5>>) -> MT5Result<Vec<String>> {
    let mt5_clone = Arc::clone(mt5);
    tokio::task::spawn_blocking(move || {
        let mt5_guard = mt5_clone.lock().unwrap();
        // Get major forex pairs that are commonly available
        let symbols = ["EURUSD", "GBPUSD", "USDJPY", "AUDUSD", "USDCHF", "USDCAD", "NZDUSD"];
        let mut available = Vec::new();
        
        for symbol in symbols {
            if let Ok(Some(info)) = mt5_guard.symbol_info(symbol) {
                if info.select && info.trade_mode != 0 {
                    available.push(symbol.to_string());
                }
            }
        }
        Ok(available)
    }).await.map_err(|e| MT5Error::ConnectionError { message: format!("Async error: {}", e) })?
}

async fn get_symbol_info(mt5: &Arc<Mutex<MT5>>, symbol: &str) -> MT5Result<Option<SymbolInfo>> {
    let mt5_clone = Arc::clone(mt5);
    let symbol = symbol.to_string();
    tokio::task::spawn_blocking(move || {
        let mt5_guard = mt5_clone.lock().unwrap();
        mt5_guard.symbol_info(&symbol)
    }).await.map_err(|e| MT5Error::ConnectionError { message: format!("Async error: {}", e) })?
}

async fn get_all_positions(mt5: &Arc<Mutex<MT5>>) -> MT5Result<Vec<Position>> {
    let mt5_clone = Arc::clone(mt5);
    tokio::task::spawn_blocking(move || {
        let mt5_guard = mt5_clone.lock().unwrap();
        mt5_guard.positions_get(None, None, None)
    }).await.map_err(|e| MT5Error::ConnectionError { message: format!("Async error: {}", e) })?
}

async fn open_bulk_positions_concurrent(mt5: &Arc<Mutex<MT5>>, configs: &[BulkPositionConfig]) -> MT5Result<Vec<BulkOpenResult>> {
    let mut tasks = Vec::new();
    
    for config in configs {
        let mt5_clone = Arc::clone(mt5);
        let config_clone = config.clone();
        
        let task = tokio::spawn(async move {
            open_positions_for_symbol(mt5_clone, config_clone).await
        });
        
        tasks.push(task);
    }
    
    let mut results = Vec::new();
    for task in tasks {
        match task.await {
            Ok(Ok(result)) => results.push(result),
            Ok(Err(e)) => {
                println!("❌ Task failed: {}", e);
            },
            Err(e) => {
                println!("❌ Task panicked: {}", e);
            }
        }
    }
    
    Ok(results)
}

async fn open_bulk_positions_sequential(mt5: &Arc<Mutex<MT5>>, configs: &[BulkPositionConfig]) -> MT5Result<Vec<BulkOpenResult>> {
    let mut results = Vec::new();
    
    for config in configs {
        let result = open_positions_for_symbol(Arc::clone(mt5), config.clone()).await?;
        results.push(result);
        
        // Small delay between different order types
        sleep(Duration::from_millis(200)).await;
    }
    
    Ok(results)
}

async fn open_bulk_positions_batched(mt5: &Arc<Mutex<MT5>>, config: &BulkPositionConfig, batch_size: usize) -> MT5Result<BulkOpenResult> {
    let start_time = Instant::now();
    let mut total_successful = 0;
    let mut total_tickets = Vec::new();
    let mut total_errors = Vec::new();
    
    let batches = (config.count + batch_size - 1) / batch_size;
    
    for batch_num in 0..batches {
        let start_idx = batch_num * batch_size;
        let end_idx = (start_idx + batch_size).min(config.count);
        let batch_count = end_idx - start_idx;
        
        println!("   📦 Processing batch {} of {} ({} positions)...", 
                 batch_num + 1, batches, batch_count);
        
        let batch_config = BulkPositionConfig {
            magic_base: config.magic_base + (batch_num as u64 * 100),
            count: batch_count,
            ..config.clone()
        };
        
        let batch_result = open_positions_for_symbol(Arc::clone(mt5), batch_config).await?;
        total_successful += batch_result.successful;
        total_tickets.extend(batch_result.tickets);
        total_errors.extend(batch_result.errors);
        
        println!("      ✅ Batch {}: {}/{} successful", 
                 batch_num + 1, batch_result.successful, batch_result.attempted);
        
        // Delay between batches
        if batch_num < batches - 1 {
            sleep(Duration::from_millis(500)).await;
        }
    }
    
    Ok(BulkOpenResult {
        symbol: config.symbol.clone(),
        attempted: config.count,
        successful: total_successful,
        failed: config.count - total_successful,
        tickets: total_tickets,
        duration: start_time.elapsed(),
        errors: total_errors,
    })
}

async fn open_bulk_positions_with_semaphore(mt5: &Arc<Mutex<MT5>>, configs: &[BulkPositionConfig], max_concurrent: usize) -> MT5Result<Vec<BulkOpenResult>> {
    use tokio::sync::Semaphore;
    
    let semaphore = Arc::new(Semaphore::new(max_concurrent));
    let mut tasks = Vec::new();
    
    for config in configs {
        let mt5_clone = Arc::clone(mt5);
        let config_clone = config.clone();
        let semaphore_clone = Arc::clone(&semaphore);
        
        let task = tokio::spawn(async move {
            let _permit = semaphore_clone.acquire().await.unwrap();
            open_positions_for_symbol(mt5_clone, config_clone).await
        });
        
        tasks.push(task);
    }
    
    let mut results = Vec::new();
    for task in tasks {
        match task.await {
            Ok(Ok(result)) => results.push(result),
            Ok(Err(e)) => {
                println!("❌ Semaphore task failed: {}", e);
            },
            Err(e) => {
                println!("❌ Semaphore task panicked: {}", e);
            }
        }
    }
    
    Ok(results)
}

async fn open_bulk_positions_with_retry(mt5: &Arc<Mutex<MT5>>, config: &BulkPositionConfig, max_retries: usize) -> MT5Result<BulkOpenResult> {
    let mut retry_count = 0;
    let mut best_result = BulkOpenResult {
        symbol: config.symbol.clone(),
        attempted: config.count,
        successful: 0,
        failed: config.count,
        tickets: Vec::new(),
        duration: Duration::from_secs(0),
        errors: Vec::new(),
    };
    
    while retry_count <= max_retries && best_result.successful < config.count {
        println!("   🔄 Attempt {} - target: {} positions", retry_count + 1, config.count);
        
        let retry_config = BulkPositionConfig {
            magic_base: config.magic_base + (retry_count as u64 * 1000),
            count: config.count - best_result.successful,
            ..config.clone()
        };
        
        let result = open_positions_for_symbol(Arc::clone(mt5), retry_config).await?;
        
        best_result.successful += result.successful;
        best_result.tickets.extend(result.tickets);
        best_result.errors.extend(result.errors);
        best_result.duration += result.duration;
        
        println!("      📊 Attempt {}: +{} successful (total: {})", 
                 retry_count + 1, result.successful, best_result.successful);
        
        retry_count += 1;
        
        if best_result.successful < config.count && retry_count <= max_retries {
            println!("      ⏳ Waiting before retry...");
            sleep(Duration::from_secs(1)).await;
        }
    }
    
    best_result.failed = config.count - best_result.successful;
    Ok(best_result)
}

async fn open_bulk_positions_with_risk_check(mt5: &Arc<Mutex<MT5>>, config: &BulkPositionConfig) -> MT5Result<BulkOpenResult> {
    // Check margin before each position
    let start_time = Instant::now();
    let mut successful = 0;
    let mut tickets = Vec::new();
    let mut errors = Vec::new();
    
    for i in 0..config.count {
        // Check available margin
        let account = {
            let mt5_guard = mt5.lock().unwrap();
            mt5_guard.account_info()?
        };
        
        if let Some(acc) = account {
            if acc.margin_free < 50.0 { // Minimum margin threshold
                errors.push("Insufficient margin for additional positions".to_string());
                break;
            }
        }
        
        let position_config = BulkPositionConfig {
            magic_base: config.magic_base + i as u64,
            count: 1,
            ..config.clone()
        };
        
        let result = open_positions_for_symbol(Arc::clone(mt5), position_config).await?;
        if result.successful > 0 {
            successful += 1;
            tickets.extend(result.tickets);
        } else {
            errors.extend(result.errors);
        }
        
        // Small delay between positions for margin calculation
        sleep(Duration::from_millis(200)).await;
    }
    
    Ok(BulkOpenResult {
        symbol: config.symbol.clone(),
        attempted: config.count,
        successful,
        failed: config.count - successful,
        tickets,
        duration: start_time.elapsed(),
        errors,
    })
}

async fn open_positions_for_symbol(mt5: Arc<Mutex<MT5>>, config: BulkPositionConfig) -> MT5Result<BulkOpenResult> {
    let start_time = Instant::now();
    
    // Get symbol info
    let symbol_info = get_symbol_info(&mt5, &config.symbol).await?;
    let symbol_info = match symbol_info {
        Some(info) => info,
        None => {
            let symbol_name = config.symbol.clone();
            return Ok(BulkOpenResult {
                symbol: config.symbol,
                attempted: config.count,
                successful: 0,
                failed: config.count,
                tickets: Vec::new(),
                duration: start_time.elapsed(),
                errors: vec![format!("Symbol {} not available", symbol_name)],
            });
        }
    };
    
    // Create concurrent tasks for all positions
    let mut tasks = Vec::new();
    
    for i in 0..config.count {
        let mt5_clone = Arc::clone(&mt5);
        let symbol = config.symbol.clone();
        let comment = format!("{} #{}", config.comment, i + 1);
        
        let price = match config.order_type {
            ORDER_TYPE_BUY => symbol_info.ask,
            ORDER_TYPE_SELL => symbol_info.bid,
            _ => symbol_info.ask, // Default to ask price
        };
        
        let request = TradeRequest {
            action: TRADE_ACTION_DEAL,
            magic: config.magic_base + i as u64,
            order: 0,
            symbol,
            volume: config.volume,
            price,
            stoplimit: 0.0,
            sl: 0.0,
            tp: 0.0,
            deviation: 20,
            type_: config.order_type,
            type_filling: ORDER_FILLING_FOK,
            type_time: ORDER_TIME_GTC,
            expiration: 0,
            comment,
            position: 0,
            position_by: 0,
        };
        
        let task = tokio::spawn(async move {
            open_single_position(mt5_clone, request).await
        });
        
        tasks.push(task);
    }
    
    // Wait for all tasks to complete
    let mut successful = 0;
    let mut tickets = Vec::new();
    let mut errors = Vec::new();
    
    for task in tasks {
        match task.await {
            Ok(Ok(Some(ticket))) => {
                successful += 1;
                tickets.push(ticket);
            },
            Ok(Ok(None)) => {
                // Order failed but no error returned
            },
            Ok(Err(e)) => {
                errors.push(format!("{}", e));
            },
            Err(e) => {
                errors.push(format!("Task error: {}", e));
            }
        }
    }
    
    Ok(BulkOpenResult {
        symbol: config.symbol,
        attempted: config.count,
        successful,
        failed: config.count - successful,
        tickets,
        duration: start_time.elapsed(),
        errors,
    })
}

async fn open_single_position(mt5: Arc<Mutex<MT5>>, request: TradeRequest) -> MT5Result<Option<u64>> {
    let result = tokio::task::spawn_blocking(move || {
        let mt5_guard = mt5.lock().unwrap();
        mt5_guard.order_send(&request)
    }).await;
    
    match result {
        Ok(Ok(trade_result)) => {
            if trade_result.retcode == TRADE_RETCODE_DONE && trade_result.deal > 0 {
                Ok(Some(trade_result.deal))
            } else {
                Ok(None)
            }
        },
        Ok(Err(e)) => Err(e),
        Err(e) => Err(MT5Error::ConnectionError { message: format!("Async error: {}", e) }),
    }
}

async fn close_single_position_simple(mt5: &Arc<Mutex<MT5>>, position: &Position) -> MT5Result<bool> {
    // Get current symbol info
    let symbol_info = get_symbol_info(mt5, &position.symbol).await?;
    let symbol_info = match symbol_info {
        Some(info) => info,
        None => return Ok(false),
    };
    
    // Determine closing order type and price
    let (close_type, close_price) = if position.type_ == 0 {
        (ORDER_TYPE_SELL, symbol_info.bid)
    } else {
        (ORDER_TYPE_BUY, symbol_info.ask)
    };
    
    let close_request = TradeRequest {
        action: TRADE_ACTION_DEAL,
        magic: position.magic,
        order: 0,
        symbol: position.symbol.clone(),
        volume: position.volume,
        price: close_price,
        stoplimit: 0.0,
        sl: 0.0,
        tp: 0.0,
        deviation: 50,
        type_: close_type,
        type_filling: ORDER_FILLING_FOK,
        type_time: ORDER_TIME_GTC,
        expiration: 0,
        comment: format!("Cleanup {}", position.ticket),
        position: position.ticket,
        position_by: 0,
    };
    
    let result = {
        let mt5_clone = Arc::clone(mt5);
        tokio::task::spawn_blocking(move || {
            let mt5_guard = mt5_clone.lock().unwrap();
            mt5_guard.order_send(&close_request)
        }).await
    };
    
    match result {
        Ok(Ok(trade_result)) => Ok(trade_result.retcode == TRADE_RETCODE_DONE),
        _ => Ok(false),
    }
}

fn get_order_type_name(order_type: i32) -> &'static str {
    match order_type {
        ORDER_TYPE_BUY => "BUY",
        ORDER_TYPE_SELL => "SELL",
        ORDER_TYPE_BUY_LIMIT => "BUY_LIMIT",
        ORDER_TYPE_SELL_LIMIT => "SELL_LIMIT",
        ORDER_TYPE_BUY_STOP => "BUY_STOP",
        ORDER_TYPE_SELL_STOP => "SELL_STOP",
        _ => "UNKNOWN",
    }
}