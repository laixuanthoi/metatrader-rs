use std::time::Instant;
use std::sync::{Arc, Mutex};
use std::collections::HashMap;
use tokio::time::{sleep, Duration};
use metatrader5_rs::*;

#[tokio::main]
async fn main() -> MT5Result<()> {
    println!("=== MT5 Async Close All Positions Test ===\n");
    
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
            println!("ℹ️ This test will attempt to close positions but may be limited");
        }
    }
    
    // Wrap MT5 in Arc<Mutex<>> for thread-safe sharing across async tasks
    let mt5 = Arc::new(Mutex::new(mt5));
    
    // Run comprehensive close all positions tests
    println!("\n🧪 Starting Close All Positions Tests...\n");
    
    // Test 1: Check initial state
    test_initial_position_check(&mt5).await?;
    
    // Test 2: Create test positions (if needed)
    let _created_positions = test_create_test_positions(&mt5).await?;
    
    // Test 3: Close all positions with different strategies
    test_close_all_basic(&mt5).await?;
    
    // Test 4: Close all positions with advanced filtering
    test_close_all_filtered(&mt5).await?;
    
    // Test 5: Close all positions with batching
    test_close_all_batched(&mt5, 3).await?;
    
    // Test 6: Close all positions with retry mechanism
    test_close_all_with_retry(&mt5, 3).await?;
    
    // Test 7: Close all positions with concurrent limits
    test_close_all_with_concurrency_limit(&mt5, 5).await?;
    
    // Test 8: Emergency close all (fastest possible)
    test_emergency_close_all(&mt5).await?;
    
    // Test 9: Verify final state
    test_final_verification(&mt5).await?;
    
    println!("\n🎉 Close All Positions Tests Complete!");
    println!("✅ All test scenarios executed successfully");
    
    Ok(())
}

async fn test_initial_position_check(mt5: &Arc<Mutex<MT5>>) -> MT5Result<()> {
    println!("=== Test 1: Initial Position Check ===");
    
    let positions = get_all_positions(mt5).await?;
    
    println!("📊 Initial State:");
    println!("   Open positions: {}", positions.len());
    
    if !positions.is_empty() {
        println!("   Position Details:");
        for (i, pos) in positions.iter().enumerate() {
            println!("      {}. {} {} lots @ {:.5} (P&L: ${:.2})", 
                     i + 1, pos.symbol, pos.volume, pos.price_open, pos.profit);
        }
        
        let total_profit: f64 = positions.iter().map(|p| p.profit).sum();
        println!("   Total P&L: ${:.2}", total_profit);
    }
    
    Ok(())
}

async fn test_create_test_positions(mt5: &Arc<Mutex<MT5>>) -> MT5Result<Vec<u64>> {
    println!("\n=== Test 2: Create Test Positions (if needed) ===");
    
    let positions = get_all_positions(mt5).await?;
    let mut created_tickets = Vec::new();
    
    if positions.len() < 3 {
        println!("🔧 Creating additional test positions for comprehensive testing...");
        
        let test_symbols = ["EURUSD", "GBPUSD", "USDJPY"];
        let volume = 0.01;
        
        for (i, symbol) in test_symbols.iter().enumerate() {
            // Get symbol info
            let symbol_info = {
                let mt5_guard = mt5.lock().unwrap();
                mt5_guard.symbol_info(symbol)?
            };
            
            if let Some(info) = symbol_info {
                if info.select && info.trade_mode != 0 {
                    // Create BUY position
                    let request = TradeRequest {
                        action: TRADE_ACTION_DEAL,
                        magic: 999000 + i as u64,
                        order: 0,
                        symbol: symbol.to_string(),
                        volume,
                        price: info.ask,
                        stoplimit: 0.0,
                        sl: 0.0,
                        tp: 0.0,
                        deviation: 20,
                        type_: ORDER_TYPE_BUY,
                        type_filling: ORDER_FILLING_FOK,
                        type_time: ORDER_TIME_GTC,
                        expiration: 0,
                        comment: "Test Close All Position".to_string(),
                        position: 0,
                        position_by: 0,
                    };
                    
                    let result = {
                        let mt5_guard = mt5.lock().unwrap();
                        mt5_guard.order_send(&request)
                    };
                    
                    match result {
                        Ok(trade_result) => {
                            if trade_result.retcode == TRADE_RETCODE_DONE && trade_result.deal > 0 {
                                created_tickets.push(trade_result.deal);
                                println!("   ✅ Created test position: {} {} lots", symbol, volume);
                            } else {
                                println!("   ⚠️ Test position creation failed for {}: code {}", symbol, trade_result.retcode);
                            }
                        }
                        Err(e) => {
                            println!("   ❌ Error creating test position for {}: {}", symbol, e);
                        }
                    }
                    
                    // Small delay between orders
                    sleep(Duration::from_millis(100)).await;
                }
            }
        }
        
        println!("📊 Created {} test positions", created_tickets.len());
    } else {
        println!("📊 Sufficient positions available for testing ({} positions)", positions.len());
    }
    
    Ok(created_tickets)
}

async fn test_close_all_basic(mt5: &Arc<Mutex<MT5>>) -> MT5Result<()> {
    println!("\n=== Test 3: Basic Close All Positions ===");
    
    let positions = get_all_positions(mt5).await?;
    
    if positions.is_empty() {
        println!("📭 No positions to close");
        return Ok(());
    }
    
    println!("🎯 Closing {} positions concurrently (basic method)", positions.len());
    let start_time = Instant::now();
    
    let close_results = close_all_positions_concurrent(mt5, &positions).await?;
    
    let duration = start_time.elapsed();
    let successful_closes = close_results.iter().filter(|&&success| success).count();
    
    println!("📊 Basic Close All Results:");
    println!("   Positions closed: {} out of {}", successful_closes, positions.len());
    println!("   Success rate: {:.1}%", (successful_closes as f64 / positions.len() as f64) * 100.0);
    println!("   Total time: {:?}", duration);
    println!("   Average time per position: {:?}", duration / positions.len().max(1) as u32);
    
    Ok(())
}

async fn test_close_all_filtered(mt5: &Arc<Mutex<MT5>>) -> MT5Result<()> {
    println!("\n=== Test 4: Close All with Symbol Filtering ===");
    
    let positions = get_all_positions(mt5).await?;
    
    if positions.is_empty() {
        println!("📭 No positions to close");
        return Ok(());
    }
    
    // Group positions by symbol
    let mut symbol_groups: HashMap<String, Vec<Position>> = HashMap::new();
    for position in positions {
        symbol_groups.entry(position.symbol.clone()).or_insert_with(Vec::new).push(position);
    }
    
    println!("🎯 Closing positions by symbol groups:");
    for (symbol, symbol_positions) in symbol_groups.iter() {
        println!("   {}: {} positions", symbol, symbol_positions.len());
    }
    
    let start_time = Instant::now();
    let mut total_closed = 0;
    let mut total_attempted = 0;
    
    // Close each symbol group sequentially
    for (symbol, symbol_positions) in symbol_groups {
        println!("\n   🔄 Closing {} positions for {}...", symbol_positions.len(), symbol);
        
        let close_results = close_all_positions_concurrent(mt5, &symbol_positions).await?;
        let closed_count = close_results.iter().filter(|&&success| success).count();
        
        total_closed += closed_count;
        total_attempted += symbol_positions.len();
        
        println!("      ✅ Closed {} out of {} {} positions", closed_count, symbol_positions.len(), symbol);
        
        // Small delay between symbol groups
        sleep(Duration::from_millis(200)).await;
    }
    
    let duration = start_time.elapsed();
    
    println!("\n📊 Filtered Close All Results:");
    println!("   Total positions closed: {} out of {}", total_closed, total_attempted);
    println!("   Success rate: {:.1}%", (total_closed as f64 / total_attempted as f64) * 100.0);
    println!("   Total time: {:?}", duration);
    
    Ok(())
}

async fn test_close_all_batched(mt5: &Arc<Mutex<MT5>>, batch_size: usize) -> MT5Result<()> {
    println!("\n=== Test 5: Close All with Batching (batch size: {}) ===", batch_size);
    
    let positions = get_all_positions(mt5).await?;
    
    if positions.is_empty() {
        println!("📭 No positions to close");
        return Ok(());
    }
    
    println!("🎯 Closing {} positions in batches of {}", positions.len(), batch_size);
    let start_time = Instant::now();
    
    let mut total_closed = 0;
    let batches: Vec<_> = positions.chunks(batch_size).collect();
    
    for (i, batch) in batches.iter().enumerate() {
        println!("   📦 Processing batch {} of {} ({} positions)...", 
                 i + 1, batches.len(), batch.len());
        
        let close_results = close_all_positions_concurrent(mt5, batch).await?;
        let closed_count = close_results.iter().filter(|&&success| success).count();
        
        total_closed += closed_count;
        
        println!("✅ Batch {}: closed {} out of {}", i + 1, closed_count, batch.len());
        
        // Delay between batches
        if i < batches.len() - 1 {
            sleep(Duration::from_millis(500)).await;
        }
    }
    
    let duration = start_time.elapsed();
    
    println!("\n📊 Batched Close All Results:");
    println!("   Total positions closed: {} out of {}", total_closed, positions.len());
    println!("   Success rate: {:.1}%", (total_closed as f64 / positions.len() as f64) * 100.0);
    println!("   Total time: {:?}", duration);
    
    Ok(())
}

async fn test_close_all_with_retry(mt5: &Arc<Mutex<MT5>>, max_retries: usize) -> MT5Result<()> {
    println!("\n=== Test 6: Close All with Retry Mechanism (max retries: {}) ===", max_retries);
    
    let positions = get_all_positions(mt5).await?;
    
    if positions.is_empty() {
        println!("📭 No positions to close");
        return Ok(());
    }
    
    let initial_count = positions.len();
    println!("🎯 Closing {} positions with retry mechanism", initial_count);
    let start_time = Instant::now();
    
    let mut remaining_positions = positions;
    let mut retry_count = 0;
    let mut total_closed = 0;
    
    while !remaining_positions.is_empty() && retry_count <= max_retries {
        println!("   🔄 Attempt {} - {} positions remaining", retry_count + 1, remaining_positions.len());
        
        let close_results = close_all_positions_concurrent(mt5, &remaining_positions).await?;
        
        // Filter out successfully closed positions
        let mut still_open = Vec::new();
        for (i, position) in remaining_positions.iter().enumerate() {
            if let Some(&success) = close_results.get(i) {
                if success {
                    total_closed += 1;
                    println!("✅ Closed: {} {}", position.symbol, position.ticket);
                } else {
                    still_open.push(position.clone());
                    println!("      ⚠️ Failed: {} {}", position.symbol, position.ticket);
                }
            }
        }
        
        remaining_positions = still_open;
        retry_count += 1;
        
        if !remaining_positions.is_empty() && retry_count <= max_retries {
            println!("      ⏳ Waiting before retry...");
            sleep(Duration::from_secs(1)).await;
        }
    }
    
    let duration = start_time.elapsed();
    
    println!("\n📊 Retry Close All Results:");
    println!("   Total positions closed: {} out of {}", total_closed, initial_count);
    println!("   Positions still open: {}", remaining_positions.len());
    println!("   Retries needed: {}", retry_count);
    println!("   Success rate: {:.1}%", (total_closed as f64 / initial_count as f64) * 100.0);
    println!("   Total time: {:?}", duration);
    
    Ok(())
}

async fn test_close_all_with_concurrency_limit(mt5: &Arc<Mutex<MT5>>, max_concurrent: usize) -> MT5Result<()> {
    println!("\n=== Test 7: Close All with Concurrency Limit ({} concurrent) ===", max_concurrent);
    
    let positions = get_all_positions(mt5).await?;
    
    if positions.is_empty() {
        println!("📭 No positions to close");
        return Ok(());
    }
    
    println!("🎯 Closing {} positions with max {} concurrent operations", positions.len(), max_concurrent);
    let start_time = Instant::now();
    
    let close_results = close_positions_with_semaphore(mt5, &positions, max_concurrent).await?;
    
    let duration = start_time.elapsed();
    let successful_closes = close_results.iter().filter(|&&success| success).count();
    
    println!("\n📊 Concurrency Limited Close All Results:");
    println!("   Positions closed: {} out of {}", successful_closes, positions.len());
    println!("   Success rate: {:.1}%", (successful_closes as f64 / positions.len() as f64) * 100.0);
    println!("   Total time: {:?}", duration);
    println!("   Average time per position: {:?}", duration / positions.len().max(1) as u32);
    
    Ok(())
}

async fn test_emergency_close_all(mt5: &Arc<Mutex<MT5>>) -> MT5Result<()> {
    println!("\n=== Test 8: Emergency Close All (fastest possible) ===");
    
    let positions = get_all_positions(mt5).await?;
    
    if positions.is_empty() {
        println!("📭 No positions to close");
        return Ok(());
    }
    
    println!("🚨 EMERGENCY: Closing {} positions as fast as possible", positions.len());
    let start_time = Instant::now();
    
    // Fire-and-forget approach with maximum concurrency
    let close_results = emergency_close_all_positions(mt5, &positions).await?;
    
    let duration = start_time.elapsed();
    let successful_closes = close_results.iter().filter(|&&success| success).count();
    
    println!("\n📊 Emergency Close All Results:");
    println!("   Positions closed: {} out of {}", successful_closes, positions.len());
    println!("   Success rate: {:.1}%", (successful_closes as f64 / positions.len() as f64) * 100.0);
    println!("   Emergency close time: {:?}", duration);
    println!("   Average time per position: {:?}", duration / positions.len().max(1) as u32);
    
    if successful_closes == positions.len() {
        println!("   🎉 EMERGENCY CLOSE SUCCESSFUL!");
    } else {
        println!("   ⚠️ Some positions may still be open");
    }
    
    Ok(())
}

async fn test_final_verification(mt5: &Arc<Mutex<MT5>>) -> MT5Result<()> {
    println!("\n=== Test 9: Final Verification ===");
    
    // Wait a moment for any pending closes to complete
    sleep(Duration::from_secs(2)).await;
    
    let remaining_positions = get_all_positions(mt5).await?;
    
    println!("📊 Final State:");
    println!("   Remaining open positions: {}", remaining_positions.len());
    
    if remaining_positions.is_empty() {
        println!("   🎉 SUCCESS: All positions have been closed!");
    } else {
        println!("   ⚠️ {} positions still remain open:", remaining_positions.len());
        for pos in remaining_positions.iter() {
            println!("      - {} {} lots @ {:.5} (Ticket: {})", 
                     pos.symbol, pos.volume, pos.price_open, pos.ticket);
        }
        
        let total_profit: f64 = remaining_positions.iter().map(|p| p.profit).sum();
        println!("   Total remaining P&L: ${:.2}", total_profit);
    }
    
    Ok(())
}

// Helper functions
async fn get_all_positions(mt5: &Arc<Mutex<MT5>>) -> MT5Result<Vec<Position>> {
    let mt5_clone = Arc::clone(mt5);
    tokio::task::spawn_blocking(move || {
        let mt5_guard = mt5_clone.lock().unwrap();
        mt5_guard.positions_get(None, None, None)
    }).await.map_err(|e| MT5Error::ConnectionError { message: format!("Async error: {}", e) })?
}

async fn close_all_positions_concurrent(mt5: &Arc<Mutex<MT5>>, positions: &[Position]) -> MT5Result<Vec<bool>> {
    let mut close_tasks = Vec::new();
    
    for (i, position) in positions.iter().enumerate() {
        let mt5_clone = Arc::clone(mt5);
        let position_clone = position.clone();
        
        let task = tokio::spawn(async move {
            close_single_position_optimized(mt5_clone, position_clone, i + 1).await
        });
        
        close_tasks.push(task);
    }
    
    let mut results = Vec::new();
    for task in close_tasks {
        match task.await {
            Ok(Ok(success)) => results.push(success),
            Ok(Err(_)) => results.push(false),
            Err(_) => results.push(false),
        }
    }
    
    Ok(results)
}

async fn close_positions_with_semaphore(mt5: &Arc<Mutex<MT5>>, positions: &[Position], max_concurrent: usize) -> MT5Result<Vec<bool>> {
    use tokio::sync::Semaphore;
    
    let semaphore = Arc::new(Semaphore::new(max_concurrent));
    let mut close_tasks = Vec::new();
    
    for (i, position) in positions.iter().enumerate() {
        let mt5_clone = Arc::clone(mt5);
        let position_clone = position.clone();
        let semaphore_clone = Arc::clone(&semaphore);
        
        let task = tokio::spawn(async move {
            let _permit = semaphore_clone.acquire().await.unwrap();
            close_single_position_optimized(mt5_clone, position_clone, i + 1).await
        });
        
        close_tasks.push(task);
    }
    
    let mut results = Vec::new();
    for task in close_tasks {
        match task.await {
            Ok(Ok(success)) => results.push(success),
            Ok(Err(_)) => results.push(false),
            Err(_) => results.push(false),
        }
    }
    
    Ok(results)
}

async fn emergency_close_all_positions(mt5: &Arc<Mutex<MT5>>, positions: &[Position]) -> MT5Result<Vec<bool>> {
    // Maximum speed close - no delays, maximum concurrency
    let mut close_tasks = Vec::new();
    
    for (i, position) in positions.iter().enumerate() {
        let mt5_clone = Arc::clone(mt5);
        let position_clone = position.clone();
        
        let task = tokio::spawn(async move {
            emergency_close_single_position(mt5_clone, position_clone, i + 1).await
        });
        
        close_tasks.push(task);
    }
    
    let mut results = Vec::new();
    for task in close_tasks {
        match task.await {
            Ok(Ok(success)) => results.push(success),
            Ok(Err(_)) => results.push(false),
            Err(_) => results.push(false),
        }
    }
    
    Ok(results)
}

async fn close_single_position_optimized(mt5: Arc<Mutex<MT5>>, position: Position, position_num: usize) -> MT5Result<bool> {
    // Get current symbol info for closing price
    let symbol_info = {
        let mt5_clone = Arc::clone(&mt5);
        let symbol = position.symbol.clone();
        tokio::task::spawn_blocking(move || {
            let mt5_guard = mt5_clone.lock().unwrap();
            mt5_guard.symbol_info(&symbol)
        }).await.map_err(|e| MT5Error::ConnectionError { message: format!("Async error: {}", e) })??
    };
    
    let symbol_info = match symbol_info {
        Some(info) => info,
        None => {
            println!("   ❌ Position {}: Cannot get symbol info for {}", position_num, position.symbol);
            return Ok(false);
        }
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
        comment: format!("Async Close Test {}", position.ticket),
        position: position.ticket,
        position_by: 0,
    };
    
    let result = tokio::task::spawn_blocking(move || {
        let mt5_guard = mt5.lock().unwrap();
        mt5_guard.order_send(&close_request)
    }).await;
    
    match result {
        Ok(Ok(trade_result)) => {
            if trade_result.retcode == TRADE_RETCODE_DONE {
                Ok(true)
            } else {
                Ok(false)
            }
        },
        Ok(Err(_)) => Ok(false),
        Err(_) => Ok(false),
    }
}

async fn emergency_close_single_position(mt5: Arc<Mutex<MT5>>, position: Position, _position_num: usize) -> MT5Result<bool> {
    // Emergency close - minimal error handling, maximum speed
    let close_request = TradeRequest {
        action: TRADE_ACTION_DEAL,
        magic: position.magic,
        order: 0,
        symbol: position.symbol.clone(),
        volume: position.volume,
        price: if position.type_ == 0 { 0.0 } else { 999999.0 }, // Market price
        stoplimit: 0.0,
        sl: 0.0,
        tp: 0.0,
        deviation: 100, // High deviation for emergency
        type_: if position.type_ == 0 { ORDER_TYPE_SELL } else { ORDER_TYPE_BUY },
        type_filling: ORDER_FILLING_IOC, // Immediate or cancel
        type_time: ORDER_TIME_GTC,
        expiration: 0,
        comment: format!("EMERGENCY CLOSE {}", position.ticket),
        position: position.ticket,
        position_by: 0,
    };
    
    let result = tokio::task::spawn_blocking(move || {
        let mt5_guard = mt5.lock().unwrap();
        mt5_guard.order_send(&close_request)
    }).await;
    
    match result {
        Ok(Ok(trade_result)) => Ok(trade_result.retcode == TRADE_RETCODE_DONE),
        _ => Ok(false),
    }
}