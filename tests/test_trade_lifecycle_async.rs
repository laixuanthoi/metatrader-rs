use std::time::Instant;
use std::sync::{Arc, Mutex};
use tokio::time::Duration;
use metatrader5_rs::*;

#[tokio::main]
async fn main() -> MT5Result<()> {
    println!("=== MT5 Async Trade Lifecycle Tests ===\n");
    
    let mut mt5 = MT5::new();
    
    // Initialize MT5 connection
    if !mt5.initialize(None, None, None, None, None)? {
        println!("Failed to initialize MT5 connection");
        return Ok(());
    }
    
    println!("✅ MT5 connected successfully!");
    
    // Get account info
    if let Some(account) = mt5.account_info()? {
        println!("📊 Account: {}, Balance: ${:.2}, Equity: ${:.2}", 
                 account.login, account.balance, account.equity);
        
        if !account.trade_allowed {
            println!("⚠️ WARNING: Trading not allowed on this account");
            println!("ℹ️ This test will attempt orders but they may be rejected");
        }
    }
    
    // Expand symbol list for more positions
    let symbols = vec!["EURUSD", "GBPUSD", "USDJPY", "AUDUSD", "USDCHF", "USDCAD", "NZDUSD", "EURJPY", "GBPJPY", "CHFJPY"];
    let volume = 0.01; // Minimum trade size
    
    println!("\n🧪 Starting Async Trade Lifecycle Tests...\n");
    
    // Wrap MT5 in Arc<Mutex<>> for thread-safe sharing across async tasks
    let mt5 = Arc::new(Mutex::new(mt5));
    
    // Test 1: Open Multiple Positions Concurrently
    let position_tickets = test_open_multiple_positions_async(&mt5, &symbols, volume).await?;
    
    // Test 2: Monitor Positions
    test_monitor_positions_async(&mt5).await?;
    
    // Test 3: Close All Opened Positions Immediately
    test_close_opened_positions_async(&mt5, &position_tickets).await?;
    
    // Test 4: Close Any Remaining Positions Concurrently
    test_close_all_positions_async(&mt5, &position_tickets).await?;
    
    // Test 5: Verify All Positions Closed
    test_verify_positions_closed_async(&mt5).await?;
    
    // Test 6: Full Concurrent Open-Close Cycle
    test_full_concurrent_cycle(&mt5, &["EURUSD", "GBPUSD", "USDJPY"], volume).await?;
    
    println!("\n🎯 Async Trade Lifecycle Tests Complete!");
    println!("✅ All tests executed successfully");
    
    Ok(())
}

async fn test_open_multiple_positions_async(mt5: &Arc<Mutex<MT5>>, symbols: &[&str], volume: f64) -> MT5Result<Vec<u64>> {
    println!("=== Test 1: Opening Multiple Positions Concurrently ===");
    println!("🎯 Attempting to open positions for {} symbols", symbols.len());
    
    let mut tasks = Vec::new();
    let start_time = Instant::now();
    
    // Create concurrent tasks for each symbol
    for (symbol_idx, symbol) in symbols.iter().enumerate() {
        let mt5_clone = Arc::clone(mt5);
        let symbol_str = symbol.to_string();
        let task_volume = volume;
        
        let task = tokio::spawn(async move {
            open_symbol_positions(mt5_clone, &symbol_str, task_volume, symbol_idx).await
        });
        
        tasks.push(task);
    }
    
    // Wait for all tasks to complete
    let mut all_tickets = Vec::new();
    let mut successful_trades = 0;
    let mut total_attempts = 0;
    
    for task in tasks {
        match task.await {
            Ok(Ok((tickets, success_count, attempt_count))) => {
                all_tickets.extend(tickets);
                successful_trades += success_count;
                total_attempts += attempt_count;
            },
            Ok(Err(e)) => {
                println!("❌ Task failed: {}", e);
            },
            Err(e) => {
                println!("❌ Task panicked: {}", e);
            }
        }
    }
    
    let total_duration = start_time.elapsed();
    
    println!("\n📊 Concurrent Opening Summary:");
    println!("   Total successful trades: {}", successful_trades);
    println!("   Total attempts: {}", total_attempts);
    println!("   Success rate: {:.1}%", (successful_trades as f64 / total_attempts as f64) * 100.0);
    println!("   Total execution time: {:?}", total_duration);
    println!("   Average time per position: {:?}", total_duration / total_attempts.max(1) as u32);
    
    Ok(all_tickets)
}

async fn open_symbol_positions(mt5: Arc<Mutex<MT5>>, symbol: &str, volume: f64, symbol_idx: usize) -> MT5Result<(Vec<u64>, usize, usize)> {
    println!("\n📈 Processing symbol: {}...", symbol);
    
    // Get current symbol info
    let symbol_info = {
        let mt5_guard = mt5.lock().unwrap();
        match mt5_guard.symbol_info(symbol)? {
            Some(info) => info,
            None => {
                println!("❌ Symbol {} not found, skipping", symbol);
                return Ok((Vec::new(), 0, 0));
            }
        }
    };
    
    if !symbol_info.select {
        println!("⚠️ Symbol {} not selected in Market Watch, skipping", symbol);
        return Ok((Vec::new(), 0, 0));
    }
    
    println!("   Current Prices: Bid={:.5}, Ask={:.5}", symbol_info.bid, symbol_info.ask);
    println!("   Fill Mode: {}", symbol_info.filling_mode);
    println!("   Trade Mode: {}", symbol_info.trade_mode);
    
    if symbol_info.trade_mode == 0 {
        println!("❌ Trading disabled for {}, skipping", symbol);
        return Ok((Vec::new(), 0, 0));
    }
    
    // Determine compatible fill policy
    let fill_policy = match symbol_info.filling_mode {
        1 => ORDER_FILLING_FOK,  // Fill or Kill
        2 => ORDER_FILLING_IOC,  // Immediate or Cancel  
        _ => ORDER_FILLING_RETURN, // Return (most compatible)
    };
    
    // Create concurrent tasks for BUY and SELL orders
    let mut order_tasks = Vec::new();
    
    // BUY order task
    let mt5_buy = Arc::clone(&mt5);
    let symbol_buy = symbol.to_string();
    let buy_task = tokio::spawn(async move {
        open_single_position(
            mt5_buy,
            &symbol_buy,
            volume,
            symbol_info.ask,
            ORDER_TYPE_BUY,
            fill_policy,
            symbol_idx * 2 + 1,
            "BUY"
        ).await
    });
    order_tasks.push(buy_task);
    
    // SELL order task
    let mt5_sell = Arc::clone(&mt5);
    let symbol_sell = symbol.to_string();
    let sell_task = tokio::spawn(async move {
        open_single_position(
            mt5_sell,
            &symbol_sell,
            volume,
            symbol_info.bid,
            ORDER_TYPE_SELL,
            fill_policy,
            symbol_idx * 2 + 2,
            "SELL"
        ).await
    });
    order_tasks.push(sell_task);
    
    // Wait for both orders to complete
    let mut tickets = Vec::new();
    let mut successful_trades = 0;
    let total_attempts = 2;
    
    for task in order_tasks {
        match task.await {
            Ok(Ok(Some(ticket))) => {
                tickets.push(ticket);
                successful_trades += 1;
            },
            Ok(Ok(None)) => {
                // Order failed but no error
            },
            Ok(Err(e)) => {
                println!("      ❌ Order failed: {}", e);
            },
            Err(e) => {
                println!("      ❌ Order task panicked: {}", e);
            }
        }
    }
    
    Ok((tickets, successful_trades, total_attempts))
}

async fn open_single_position(
    mt5: Arc<Mutex<MT5>>,
    symbol: &str,
    volume: f64,
    price: f64,
    order_type: i32,
    fill_policy: i32,
    position_counter: usize,
    type_name: &str
) -> MT5Result<Option<u64>> {
    println!("\n   🔄 Opening {} position {} for {}...", type_name, position_counter, symbol);
    
    let request = TradeRequest {
        action: TRADE_ACTION_DEAL,
        magic: 234000 + position_counter as u64,
        order: 0,
        symbol: symbol.to_string(),
        volume,
        price,
        stoplimit: 0.0,
        sl: 0.0,
        tp: 0.0,
        deviation: 20,
        type_: order_type,
        type_filling: fill_policy,
        type_time: ORDER_TIME_GTC,
        expiration: 0,
        comment: format!("Rust MT5 Async {} Position {}", type_name, position_counter),
        position: 0,
        position_by: 0,
    };
    
    println!("      Order Type: {}", type_name);
    println!("      Volume: {}", volume);
    println!("      Price: {:.5}", price);
    println!("      Fill Policy: {}", get_fill_policy_name(fill_policy));
    
    let start_time = Instant::now();
    
    // Use tokio::task::spawn_blocking for the synchronous MT5 call with mutex
    let mt5_clone = Arc::clone(&mt5);
    let result = tokio::task::spawn_blocking(move || {
        let mt5_guard = mt5_clone.lock().unwrap();
        mt5_guard.order_send(&request)
    }).await;
    
    match result {
        Ok(Ok(trade_result)) => {
            let duration = start_time.elapsed();
            println!("      ✅ Order Result:");
            println!("         Return Code: {} ({})", trade_result.retcode, get_retcode_description(trade_result.retcode));
            println!("         Deal ID: {}", trade_result.deal);
            println!("         Order ID: {}", trade_result.order);
            println!("         Execution Time: {:?}", duration);
            
            if trade_result.retcode == TRADE_RETCODE_DONE {
                println!("      🎉 Position OPENED successfully!");
                if trade_result.deal > 0 {
                    return Ok(Some(trade_result.deal));
                }
            } else if trade_result.retcode == TRADE_RETCODE_PLACED {
                println!("      📝 Order PLACED (may execute later)");
                if trade_result.order > 0 {
                    return Ok(Some(trade_result.order));
                }
            } else {
                println!("      ⚠️ Order completed with code: {}", trade_result.retcode);
                
                // Diagnose common issues
                if trade_result.retcode == 10027 {
                    println!("      💡 HINT: Enable AutoTrading in MT5 (click AutoTrading button)");
                } else if trade_result.retcode == 10030 {
                    println!("      💡 HINT: Try different fill policy or check symbol settings");
                }
            }
        },
        Ok(Err(e)) => {
            println!("      ❌ Order Failed: {}", e);
            return Err(e);
        },
        Err(e) => {
            println!("      ❌ Async task failed: {}", e);
            return Err(MT5Error::ConnectionError { message: format!("Async error: {}", e) });
        }
    }
    
    Ok(None)
}

async fn test_monitor_positions_async(mt5: &Arc<Mutex<MT5>>) -> MT5Result<()> {
    println!("\n=== Test 2: Monitoring Open Positions (Async) ===");
    
    // Use spawn_blocking for synchronous MT5 call
    let mt5_clone = Arc::clone(mt5);
    let positions = tokio::task::spawn_blocking(move || {
        let mt5_guard = mt5_clone.lock().unwrap();
        mt5_guard.positions_get(None, None, None)
    }).await.map_err(|e| MT5Error::ConnectionError { message: format!("Async error: {}", e) })??;
    
    println!("✅ Retrieved {} open positions", positions.len());
    
    if positions.is_empty() {
        println!("📭 No open positions found");
        return Ok(());
    }
    
    let mut total_profit = 0.0;
    let mut total_volume = 0.0;
    
    println!("\n📊 Position Details:");
    for (i, position) in positions.iter().enumerate() {
        println!("   Position {}: {} {} lots @ {:.5}", 
                 i + 1,
                 position.symbol,
                 position.volume,
                 position.price_open);
        println!("      Type: {}, Current: {:.5}, P&L: ${:.2}", 
                 if position.type_ == 0 { "BUY" } else { "SELL" },
                 position.price_current,
                 position.profit);
        
        total_profit += position.profit;
        total_volume += position.volume;
    }
    
    println!("\n📈 Portfolio Summary:");
    println!("   Total Volume: {:.2} lots", total_volume);
    println!("   Total P&L: ${:.2}", total_profit);
    
    if total_profit > 0.0 {
        println!("   🟢 Portfolio is profitable");
    } else if total_profit < 0.0 {
        println!("   🔴 Portfolio is at loss");
    } else {
        println!("   ⚪ Portfolio is break-even");
    }
    
    Ok(())
}

async fn test_close_opened_positions_async(mt5: &Arc<Mutex<MT5>>, position_tickets: &[u64]) -> MT5Result<()> {
    println!("\n=== Test 3: Closing Opened Positions Immediately ===");
    
    if position_tickets.is_empty() {
        println!("📭 No position tickets to close");
        return Ok(());
    }
    
    println!("🎯 Attempting to close {} recently opened positions", position_tickets.len());
    
    // Get all current positions first
    let mt5_clone = Arc::clone(mt5);
    let all_positions = tokio::task::spawn_blocking(move || {
        let mt5_guard = mt5_clone.lock().unwrap();
        mt5_guard.positions_get(None, None, None)
    }).await.map_err(|e| MT5Error::ConnectionError { message: format!("Async error: {}", e) })??;
    
    // Filter positions that match our opened tickets (by deal ID or magic number)
    let target_positions: Vec<_> = all_positions.into_iter()
        .filter(|pos| {
            // Check if position was opened recently (magic numbers 234001-234020)
            pos.magic >= 234001 && pos.magic <= 234020
        })
        .collect();
    
    if target_positions.is_empty() {
        println!("📭 No matching positions found to close");
        return Ok(());
    }
    
    println!("🔍 Found {} matching positions to close", target_positions.len());
    
    let start_time = Instant::now();
    let mut close_tasks = Vec::new();
    
    // Create concurrent close tasks for the opened positions
    for (i, position) in target_positions.iter().enumerate() {
        let mt5_clone = Arc::clone(mt5);
        let position_clone = position.clone();
        
        let task = tokio::spawn(async move {
            close_specific_position(mt5_clone, position_clone, i + 1).await
        });
        
        close_tasks.push(task);
    }
    
    // Wait for all close tasks to complete
    let mut closed_count = 0;
    for task in close_tasks {
        match task.await {
            Ok(Ok(success)) => {
                if success {
                    closed_count += 1;
                }
            },
            Ok(Err(e)) => {
                println!("❌ Close task failed: {}", e);
            },
            Err(e) => {
                println!("❌ Close task panicked: {}", e);
            }
        }
    }
    
    let total_duration = start_time.elapsed();
    
    println!("\n📊 Immediate Close Summary:");
    println!("   Positions closed: {} out of {}", closed_count, target_positions.len());
    println!("   Success rate: {:.1}%", (closed_count as f64 / target_positions.len() as f64) * 100.0);
    println!("   Total close time: {:?}", total_duration);
    println!("   Average time per close: {:?}", total_duration / target_positions.len().max(1) as u32);
    
    Ok(())
}

async fn close_specific_position(mt5: Arc<Mutex<MT5>>, position: Position, position_num: usize) -> MT5Result<bool> {
    println!("\n🔄 Closing opened position {} ({}): {} {}", 
             position_num, position.ticket, position.symbol, position.volume);
    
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
            println!("   ❌ Cannot get symbol info for {}", position.symbol);
            return Ok(false);
        }
    };
    
    // Determine closing order type and price (opposite of position)
    let (close_type, close_price) = if position.type_ == 0 {
        // Close BUY position with SELL order at current bid
        (ORDER_TYPE_SELL, symbol_info.bid)
    } else {
        // Close SELL position with BUY order at current ask
        (ORDER_TYPE_BUY, symbol_info.ask)
    };
    
    println!("   Fresh Prices: Bid={:.5}, Ask={:.5}", symbol_info.bid, symbol_info.ask);
    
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
        comment: format!("Async Close Opened {}", position.ticket),
        position: position.ticket,
        position_by: 0,
    };
    
    println!("   Close Type: {}", if close_type == ORDER_TYPE_BUY { "BUY" } else { "SELL" });
    println!("   Close Price: {:.5}", close_price);
    println!("   Position Ticket: {}", position.ticket);
    
    let start_time = Instant::now();
    
    // Use spawn_blocking for the synchronous MT5 call
    let result = tokio::task::spawn_blocking(move || {
        let mt5_guard = mt5.lock().unwrap();
        mt5_guard.order_send(&close_request)
    }).await;
    
    match result {
        Ok(Ok(trade_result)) => {
            let duration = start_time.elapsed();
            println!("   ✅ Close Result:");
            println!("      Return Code: {} ({})", trade_result.retcode, get_retcode_description(trade_result.retcode));
            println!("      Deal ID: {}", trade_result.deal);
            println!("      Close Time: {:?}", duration);
            
            if trade_result.retcode == TRADE_RETCODE_DONE {
                println!("   🎉 Position CLOSED successfully!");
                Ok(true)
            } else {
                println!("   ⚠️ Close completed with code: {}", trade_result.retcode);
                Ok(false)
            }
        },
        Ok(Err(e)) => {
            println!("   ❌ Close Failed: {}", e);
            Err(e)
        },
        Err(e) => {
            println!("   ❌ Async close task failed: {}", e);
            Err(MT5Error::ConnectionError { message: format!("Async error: {}", e) })
        }
    }
}

async fn test_close_all_positions_async(mt5: &Arc<Mutex<MT5>>, _position_tickets: &[u64]) -> MT5Result<()> {
    println!("\n=== Test 4: Closing All Remaining Positions Concurrently ===");
    
    // Get all current positions
    let mt5_clone = Arc::clone(mt5);
    let positions = tokio::task::spawn_blocking(move || {
        let mt5_guard = mt5_clone.lock().unwrap();
        mt5_guard.positions_get(None, None, None)
    }).await.map_err(|e| MT5Error::ConnectionError { message: format!("Async error: {}", e) })??;
    
    if positions.is_empty() {
        println!("📭 No positions to close");
        return Ok(());
    }
    
    println!("🎯 Found {} positions to close concurrently", positions.len());
    
    let start_time = Instant::now();
    let mut close_tasks = Vec::new();
    
    // Create concurrent tasks for closing positions
    for (i, position) in positions.iter().enumerate() {
        let mt5_clone = Arc::clone(mt5);
        let position_clone = position.clone();
        
        let task = tokio::spawn(async move {
            close_single_position(mt5_clone, position_clone, i + 1).await
        });
        
        close_tasks.push(task);
    }
    
    // Wait for all closing tasks to complete
    let mut closed_count = 0;
    for task in close_tasks {
        match task.await {
            Ok(Ok(success)) => {
                if success {
                    closed_count += 1;
                }
            },
            Ok(Err(e)) => {
                println!("❌ Close task failed: {}", e);
            },
            Err(e) => {
                println!("❌ Close task panicked: {}", e);
            }
        }
    }
    
    let total_duration = start_time.elapsed();
    
    println!("\n📊 Concurrent Closing Summary:");
    println!("   Positions closed: {} out of {}", closed_count, positions.len());
    println!("   Success rate: {:.1}%", (closed_count as f64 / positions.len() as f64) * 100.0);
    println!("   Total closing time: {:?}", total_duration);
    println!("   Average time per position: {:?}", total_duration / positions.len().max(1) as u32);
    
    Ok(())
}

async fn close_single_position(mt5: Arc<Mutex<MT5>>, position: Position, position_num: usize) -> MT5Result<bool> {
    println!("\n🔄 Closing position {} of total: {} {}", position_num, position.symbol, position.volume);
    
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
            println!("   ❌ Cannot get symbol info for {}", position.symbol);
            return Ok(false);
        }
    };
    
    // Determine closing order type and price (opposite of position)
    let (close_type, close_price) = if position.type_ == 0 {
        // Close BUY position with SELL order at current bid
        (ORDER_TYPE_SELL, symbol_info.bid)
    } else {
        // Close SELL position with BUY order at current ask
        (ORDER_TYPE_BUY, symbol_info.ask)
    };
    
    println!("   Fresh Prices: Bid={:.5}, Ask={:.5}", symbol_info.bid, symbol_info.ask);
    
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
        comment: format!("Async Close position {}", position.ticket),
        position: position.ticket,
        position_by: 0,
    };
    
    println!("   Close Type: {}", if close_type == ORDER_TYPE_BUY { "BUY" } else { "SELL" });
    println!("   Close Price: {:.5}", close_price);
    println!("   Position Ticket: {}", position.ticket);
    
    let start_time = Instant::now();
    
    // Use spawn_blocking for the synchronous MT5 call
    let result = tokio::task::spawn_blocking(move || {
        let mt5_guard = mt5.lock().unwrap();
        mt5_guard.order_send(&close_request)
    }).await;
    
    match result {
        Ok(Ok(trade_result)) => {
            let duration = start_time.elapsed();
            println!("   ✅ Close Result:");
            println!("      Return Code: {} ({})", trade_result.retcode, get_retcode_description(trade_result.retcode));
            println!("      Deal ID: {}", trade_result.deal);
            println!("      Close Time: {:?}", duration);
            
            if trade_result.retcode == TRADE_RETCODE_DONE {
                println!("   🎉 Position CLOSED successfully!");
                Ok(true)
            } else {
                println!("   ⚠️ Close completed with code: {}", trade_result.retcode);
                Ok(false)
            }
        },
        Ok(Err(e)) => {
            println!("   ❌ Close Failed: {}", e);
            Err(e)
        },
        Err(e) => {
            println!("   ❌ Async close task failed: {}", e);
            Err(MT5Error::ConnectionError { message: format!("Async error: {}", e) })
        }
    }
}

async fn test_verify_positions_closed_async(mt5: &Arc<Mutex<MT5>>) -> MT5Result<()> {
    println!("\n=== Test 4: Verifying All Positions Closed (Async) ===");
    
    // Check positions immediately
    let mt5_clone = Arc::clone(mt5);
    let positions = tokio::task::spawn_blocking(move || {
        let mt5_guard = mt5_clone.lock().unwrap();
        mt5_guard.positions_get(None, None, None)
    }).await.map_err(|e| MT5Error::ConnectionError { message: format!("Async error: {}", e) })??;
    
    println!("🔍 Checking remaining positions...");
    println!("✅ Current open positions: {}", positions.len());
    
    if positions.is_empty() {
        println!("🎉 SUCCESS: All positions have been closed!");
    } else {
        println!("⚠️ {} positions still remain open:", positions.len());
        for position in positions.iter() {
            println!("   - {} {} lots @ {:.5} (Ticket: {})", 
                     position.symbol, position.volume, position.price_open, position.ticket);
        }
    }
    
    Ok(())
}

async fn test_full_concurrent_cycle(mt5: &Arc<Mutex<MT5>>, symbols: &[&str], volume: f64) -> MT5Result<()> {
    println!("\n=== Test 5: Full Concurrent Open-Close Cycle ===");
    println!("🚀 Testing complete open-monitor-close cycle for {} symbols concurrently", symbols.len());
    
    let start_time = Instant::now();
    let mut cycle_tasks = Vec::new();
    
    // Create concurrent full cycle tasks
    for (i, symbol) in symbols.iter().enumerate() {
        let mt5_clone = Arc::clone(mt5);
        let symbol_str = symbol.to_string();
        
        let task = tokio::spawn(async move {
            full_trade_cycle_async(mt5_clone, &symbol_str, volume, i + 100).await
        });
        
        cycle_tasks.push(task);
    }
    
    // Wait for all cycles to complete
    let mut successful_cycles = 0;
    let mut total_positions_opened = 0;
    let mut total_positions_closed = 0;
    
    for task in cycle_tasks {
        match task.await {
            Ok(Ok((opened, closed))) => {
                total_positions_opened += opened;
                total_positions_closed += closed;
                if opened > 0 && closed == opened {
                    successful_cycles += 1;
                }
            },
            Ok(Err(e)) => {
                println!("❌ Full cycle failed: {}", e);
            },
            Err(e) => {
                println!("❌ Full cycle task panicked: {}", e);
            }
        }
    }
    
    let total_duration = start_time.elapsed();
    
    println!("\n📊 Full Concurrent Cycle Summary:");
    println!("   Successful complete cycles: {} out of {}", successful_cycles, symbols.len());
    println!("   Total positions opened: {}", total_positions_opened);
    println!("   Total positions closed: {}", total_positions_closed);
    println!("   Total cycle time: {:?}", total_duration);
    println!("   Average time per cycle: {:?}", total_duration / symbols.len().max(1) as u32);
    
    Ok(())
}

async fn full_trade_cycle_async(mt5: Arc<Mutex<MT5>>, symbol: &str, volume: f64, base_magic: usize) -> MT5Result<(usize, usize)> {
    println!("🏁 Starting full cycle for {}", symbol);
    
    let start_time = Instant::now();
    let mut opened_positions = Vec::new();
    
    // Step 1: Open BUY and SELL positions for the symbol
    let symbol_info = {
        let mt5_guard = mt5.lock().unwrap();
        match mt5_guard.symbol_info(symbol)? {
            Some(info) => info,
            None => {
                println!("   ❌ Symbol {} not found", symbol);
                return Ok((0, 0));
            }
        }
    };
    
    if !symbol_info.select {
        println!("   ⚠️ Symbol {} not in Market Watch", symbol);
        return Ok((0, 0));
    }
    
    // Open BUY position
    let buy_request = TradeRequest {
        action: TRADE_ACTION_DEAL,
        magic: (base_magic * 10 + 1) as u64,
        order: 0,
        symbol: symbol.to_string(),
        volume,
        price: symbol_info.ask,
        stoplimit: 0.0,
        sl: 0.0,
        tp: 0.0,
        deviation: 20,
        type_: ORDER_TYPE_BUY,
        type_filling: ORDER_FILLING_FOK,
        type_time: ORDER_TIME_GTC,
        expiration: 0,
        comment: format!("Async Full Cycle BUY {}", symbol),
        position: 0,
        position_by: 0,
    };
    
    let mt5_clone = Arc::clone(&mt5);
    let buy_result = tokio::task::spawn_blocking(move || {
        let mt5_guard = mt5_clone.lock().unwrap();
        mt5_guard.order_send(&buy_request)
    }).await;
    
    if let Ok(Ok(result)) = buy_result {
        if result.retcode == TRADE_RETCODE_DONE && result.deal > 0 {
            opened_positions.push(result.deal);
            println!("   ✅ Opened BUY position: {}", result.deal);
        }
    }
    
    // Small delay before SELL order
    tokio::time::sleep(Duration::from_millis(50)).await;
    
    // Open SELL position
    let sell_request = TradeRequest {
        action: TRADE_ACTION_DEAL,
        magic: (base_magic * 10 + 2) as u64,
        order: 0,
        symbol: symbol.to_string(),
        volume,
        price: symbol_info.bid,
        stoplimit: 0.0,
        sl: 0.0,
        tp: 0.0,
        deviation: 20,
        type_: ORDER_TYPE_SELL,
        type_filling: ORDER_FILLING_FOK,
        type_time: ORDER_TIME_GTC,
        expiration: 0,
        comment: format!("Async Full Cycle SELL {}", symbol),
        position: 0,
        position_by: 0,
    };
    
    let mt5_clone = Arc::clone(&mt5);
    let sell_result = tokio::task::spawn_blocking(move || {
        let mt5_guard = mt5_clone.lock().unwrap();
        mt5_guard.order_send(&sell_request)
    }).await;
    
    if let Ok(Ok(result)) = sell_result {
        if result.retcode == TRADE_RETCODE_DONE && result.deal > 0 {
            opened_positions.push(result.deal);
            println!("   ✅ Opened SELL position: {}", result.deal);
        }
    }
    
    println!("   📊 Opened {} positions for {}", opened_positions.len(), symbol);
    
    // Step 2: Monitor briefly
    tokio::time::sleep(Duration::from_millis(100)).await;
    
    // Step 3: Close all opened positions
    let mut closed_count = 0;
    
    // Get current positions for this symbol
    let positions = {
        let mt5_guard = mt5.lock().unwrap();
        mt5_guard.positions_get(Some(symbol), None, None)?
    };
    
    // Close positions that match our magic numbers
    for position in positions {
        if position.magic == (base_magic * 10 + 1) as u64 || position.magic == (base_magic * 10 + 2) as u64 {
            // Get fresh symbol info for closing
            let fresh_symbol_info = {
                let mt5_guard = mt5.lock().unwrap();
                mt5_guard.symbol_info(symbol)?.unwrap_or(symbol_info.clone())
            };
            
            let (close_type, close_price) = if position.type_ == 0 {
                (ORDER_TYPE_SELL, fresh_symbol_info.bid)
            } else {
                (ORDER_TYPE_BUY, fresh_symbol_info.ask)
            };
            
            let close_request = TradeRequest {
                action: TRADE_ACTION_DEAL,
                magic: position.magic,
                order: 0,
                symbol: symbol.to_string(),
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
                comment: format!("Async Close {}", symbol),
                position: position.ticket,
                position_by: 0,
            };
            
            let mt5_clone = Arc::clone(&mt5);
            let close_result = tokio::task::spawn_blocking(move || {
                let mt5_guard = mt5_clone.lock().unwrap();
                mt5_guard.order_send(&close_request)
            }).await;
            
            if let Ok(Ok(result)) = close_result {
                if result.retcode == TRADE_RETCODE_DONE {
                    closed_count += 1;
                    println!("   ✅ Closed position: {}", position.ticket);
                }
            }
            
            // Small delay between closes
            tokio::time::sleep(Duration::from_millis(25)).await;
        }
    }
    
    let total_duration = start_time.elapsed();
    println!("   🏁 Full cycle for {} completed in {:?} - Opened: {}, Closed: {}", 
             symbol, total_duration, opened_positions.len(), closed_count);
    
    Ok((opened_positions.len(), closed_count))
}

// Helper functions
fn get_fill_policy_name(fill_policy: i32) -> &'static str {
    match fill_policy {
        0 => "FOK (Fill or Kill)",
        1 => "IOC (Immediate or Cancel)", 
        2 => "RETURN (Return)",
        _ => "Unknown",
    }
}

fn get_retcode_description(retcode: i32) -> &'static str {
    match retcode {
        0 => "Success",
        10004 => "Requote",
        10006 => "Request rejected",
        10007 => "Request canceled",
        10008 => "Order placed",
        10009 => "Request completed",
        10010 => "Request completed partially",
        10011 => "Request processing error",
        10012 => "Request timeout",
        10013 => "Invalid request",
        10014 => "Invalid volume",
        10015 => "Invalid price",
        10016 => "Invalid stops",
        10017 => "Trading disabled",
        10018 => "Market closed",
        10019 => "No money",
        10020 => "Price changed",
        10021 => "Off quotes",
        10022 => "Invalid expiration",
        10023 => "Order changed",
        10024 => "Too many requests",
        10025 => "No changes",
        10026 => "Autotrading disabled",
        10027 => "Autotrading disabled",
        10028 => "Request locked",
        10029 => "Order or position frozen",
        10030 => "Invalid fill",
        10031 => "Connection error",
        10032 => "Only real accounts",
        10033 => "Limit orders",
        10034 => "Limit volume",
        10035 => "Invalid order",
        10036 => "Position closed",
        10038 => "Invalid close volume",
        10039 => "Close order already exists",
        10040 => "Limit positions",
        10041 => "Reject cancel",
        10042 => "Long only",
        10043 => "Short only",
        10044 => "Close only",
        10045 => "FIFO close",
        _ => "Unknown error code",
    }
}