use std::time::Instant;
use std::sync::{Arc, Mutex};
use tokio::time::{sleep, Duration};
use metatrader5_rs::*;

#[derive(Debug, Clone)]
struct FireAndForgetConfig {
    symbols: Vec<String>,
    volume: f64,
    magic_base: u64,
    positions_per_symbol: usize,
}

#[tokio::main]
async fn main() -> MT5Result<()> {
    println!("=== MT5 Fire-and-Forget Async Trading Test ===\n");
    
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
            println!("ℹ️ Fire-and-forget operations may be rejected");
        }
    }
    
    // Wrap MT5 in Arc<Mutex<>> for thread-safe sharing
    let mt5 = Arc::new(Mutex::new(mt5));
    
    println!("\n🚀 Starting Fire-and-Forget Trading Tests...\n");
    
    // Test 1: Fire-and-forget bulk open positions
    test_fire_and_forget_bulk_open(&mt5).await?;
    
    // Small delay to let positions settle
    sleep(Duration::from_secs(2)).await;
    
    // Test 2: Fire-and-forget close all positions
    test_fire_and_forget_close_all(&mt5).await?;
    
    // Test 3: Rapid fire trading (open and close immediately)
    test_rapid_fire_trading(&mt5).await?;
    
    // Test 4: Emergency stop - close everything instantly
    test_emergency_stop(&mt5).await?;
    
    println!("\n🎉 Fire-and-Forget Tests Complete!");
    println!("⚡ All operations executed without waiting for responses");
    
    // Calculate total operations
    let config = FireAndForgetConfig {
        symbols: vec![
            "EURUSD".to_string(), "GBPUSD".to_string(), "USDJPY".to_string(),
            "AUDUSD".to_string(), "USDCHF".to_string(), "NZDUSD".to_string(),
            "USDCAD".to_string(), "EURJPY".to_string(), "GBPJPY".to_string(),
            "EURGBP".to_string()
        ],
        volume: 0.01,
        magic_base: 777000,
        positions_per_symbol: 10,
    };
    let total_bulk_opens = config.symbols.len() * config.positions_per_symbol;
    let rapid_fire_cycles = 20;
    
    println!("\n📊 MASSIVE SCALE FIRE-AND-FORGET SUMMARY:");
    println!("   🔥 Bulk open positions fired: {}", total_bulk_opens);
    println!("   🔥 Close all positions fired: Variable (depends on existing positions)");
    println!("   🔥 Rapid fire cycles: {}", rapid_fire_cycles);
    println!("   🔥 Emergency close operations: Variable");
    println!("   🚀 TOTAL SCALE: {}+ trading operations in fire-and-forget mode", 
             total_bulk_opens + rapid_fire_cycles * 2); // *2 for open+close in rapid fire
    
    Ok(())
}

async fn test_fire_and_forget_bulk_open(mt5: &Arc<Mutex<MT5>>) -> MT5Result<()> {
    println!("=== Test 1: Fire-and-Forget Bulk Open Positions ===");
    
    let config = FireAndForgetConfig {
        symbols: vec![
            "EURUSD".to_string(), "GBPUSD".to_string(), "USDJPY".to_string(),
            "AUDUSD".to_string(), "USDCHF".to_string(), "NZDUSD".to_string(),
            "USDCAD".to_string(), "EURJPY".to_string(), "GBPJPY".to_string(),
            "EURGBP".to_string()
        ],
        volume: 0.01,
        magic_base: 777000,
        positions_per_symbol: 10, // 10 positions per symbol = 100 total positions
    };
    
    println!("🚀 Opening {} positions per symbol across {} symbols", 
             config.positions_per_symbol, config.symbols.len());
    println!("⚡ Fire-and-forget mode: NOT waiting for responses");
    
    let start_time = Instant::now();
    
    // Fire all open requests simultaneously without waiting
    fire_and_forget_bulk_open(mt5, &config).await;
    
    let duration = start_time.elapsed();
    let total_requests = config.symbols.len() * config.positions_per_symbol;
    
    println!("📊 Fire-and-Forget Bulk Open Results:");
    println!("   Total requests fired: {}", total_requests);
    println!("   Fire time: {:?}", duration);
    println!("   Requests per second: {:.0}", total_requests as f64 / duration.as_secs_f64());
    println!("   ⚠️ Success/failure status unknown (fire-and-forget)");
    
    Ok(())
}

async fn test_fire_and_forget_close_all(mt5: &Arc<Mutex<MT5>>) -> MT5Result<()> {
    println!("\n=== Test 2: Fire-and-Forget Close All Positions ===");
    
    // Get current positions
    let positions = get_all_positions(mt5).await?;
    
    if positions.is_empty() {
        println!("📭 No positions to close");
        return Ok(());
    }
    
    println!("🚀 Closing {} positions", positions.len());
    println!("⚡ Fire-and-forget mode: NOT waiting for responses");
    
    let start_time = Instant::now();
    
    // Fire all close requests simultaneously without waiting
    fire_and_forget_close_all(mt5, &positions).await;
    
    let duration = start_time.elapsed();
    
    println!("📊 Fire-and-Forget Close All Results:");
    println!("   Total close requests fired: {}", positions.len());
    println!("   Fire time: {:?}", duration);
    println!("   Requests per second: {:.0}", positions.len() as f64 / duration.as_secs_f64());
    println!("   ⚠️ Close status unknown (fire-and-forget)");
    
    Ok(())
}

async fn test_rapid_fire_trading(mt5: &Arc<Mutex<MT5>>) -> MT5Result<()> {
    println!("\n=== Test 3: Rapid Fire Trading (Open + Immediate Close) ===");
    
    let symbol = "EURUSD";
    let volume = 0.01;
    let rapid_fire_count = 20; // Increase rapid fire cycles
    
    println!("🚀 Rapid fire: Opening and immediately closing {} positions", rapid_fire_count);
    println!("⚡ Maximum speed: NO waiting between operations");
    
    let start_time = Instant::now();
    
    // Rapid fire open and close cycles
    for i in 0..rapid_fire_count {
        let magic = 888000 + i as u64;
        
        // Fire open request (don't wait)
        fire_single_open_request(Arc::clone(mt5), symbol, volume, magic, ORDER_TYPE_BUY).await;
        
        // Immediately fire close request for any positions with this magic (don't wait)
        fire_close_by_magic(mt5, magic).await;
        
        println!("   ⚡ Fired open+close cycle #{}", i + 1);
    }
    
    let duration = start_time.elapsed();
    
    println!("📊 Rapid Fire Results:");
    println!("   Rapid fire cycles: {}", rapid_fire_count);
    println!("   Total time: {:?}", duration);
    println!("   Cycles per second: {:.1}", rapid_fire_count as f64 / duration.as_secs_f64());
    println!("   ⚠️ All operations were fire-and-forget");
    
    Ok(())
}

async fn test_emergency_stop(mt5: &Arc<Mutex<MT5>>) -> MT5Result<()> {
    println!("\n=== Test 4: Emergency Stop (Close Everything) ===");
    
    // Get all positions
    let positions = get_all_positions(mt5).await?;
    
    if positions.is_empty() {
        println!("📭 No positions for emergency stop");
        return Ok(());
    }
    
    println!("🚨 EMERGENCY STOP: Closing {} positions INSTANTLY", positions.len());
    println!("⚡ Maximum priority: Fire all close requests immediately");
    
    let start_time = Instant::now();
    
    // Emergency close - fire all requests with maximum priority
    emergency_fire_close_all(mt5, &positions).await;
    
    let duration = start_time.elapsed();
    
    println!("📊 Emergency Stop Results:");
    println!("   Emergency close requests fired: {}", positions.len());
    println!("   Emergency fire time: {:?}", duration);
    println!("   Emergency speed: {:.0} requests/second", positions.len() as f64 / duration.as_secs_f64());
    println!("   🚨 EMERGENCY MODE: No response waiting");
    
    Ok(())
}

// Fire-and-forget helper functions

async fn fire_and_forget_bulk_open(mt5: &Arc<Mutex<MT5>>, config: &FireAndForgetConfig) {
    let mut fire_tasks = Vec::new();
    
    for (symbol_idx, symbol) in config.symbols.iter().enumerate() {
        for position_idx in 0..config.positions_per_symbol {
            let mt5_clone = Arc::clone(mt5);
            let symbol_clone = symbol.clone();
            let magic = config.magic_base + (symbol_idx * 1000 + position_idx) as u64;
            let volume = config.volume;
            
            // Fire the request without waiting for result
            let task = tokio::spawn(async move {
                fire_single_open_request(mt5_clone, &symbol_clone, volume, magic, ORDER_TYPE_BUY).await;
            });
            
            fire_tasks.push(task);
        }
    }
    
    // Don't wait for any results - true fire-and-forget
    // The tasks will complete in the background
    drop(fire_tasks);
}

async fn fire_and_forget_close_all(mt5: &Arc<Mutex<MT5>>, positions: &[Position]) {
    let mut fire_tasks = Vec::new();
    
    for position in positions {
        let mt5_clone = Arc::clone(mt5);
        let position_clone = position.clone();
        
        // Fire the close request without waiting for result
        let task = tokio::spawn(async move {
            fire_single_close_request(mt5_clone, &position_clone).await;
        });
        
        fire_tasks.push(task);
    }
    
    // Don't wait for any results - true fire-and-forget
    drop(fire_tasks);
}

async fn emergency_fire_close_all(mt5: &Arc<Mutex<MT5>>, positions: &[Position]) {
    // Emergency mode: fire all requests instantly with minimum overhead
    for position in positions {
        let mt5_clone = Arc::clone(mt5);
        let position_clone = position.clone();
        
        // Spawn emergency close task (detached)
        tokio::spawn(async move {
            emergency_fire_single_close(mt5_clone, &position_clone).await;
        });
    }
}

async fn fire_single_open_request(mt5: Arc<Mutex<MT5>>, symbol: &str, volume: f64, magic: u64, order_type: i32) {
    // Get symbol info quickly
    let symbol_info = match get_symbol_info_fast(&mt5, symbol).await {
        Some(info) => info,
        None => return, // Silently fail in fire-and-forget mode
    };
    
    // Get compatible filling mode for this symbol
    let filling_mode = get_compatible_filling_mode(&mt5, symbol).await;
    
    // Debug: Show which filling mode is being used
    let filling_name = match filling_mode {
        ORDER_FILLING_FOK => "FOK",
        ORDER_FILLING_IOC => "IOC", 
        ORDER_FILLING_RETURN => "RETURN",
        _ => "UNKNOWN"
    };
    println!("   🔧 Using {} filling mode for {}", filling_name, symbol);
    
    let price = match order_type {
        ORDER_TYPE_BUY => symbol_info.ask,
        ORDER_TYPE_SELL => symbol_info.bid,
        _ => symbol_info.ask,
    };
    
    let request = TradeRequest {
        action: TRADE_ACTION_DEAL,
        magic,
        order: 0,
        symbol: symbol.to_string(),
        volume,
        price,
        stoplimit: 0.0,
        sl: 0.0,
        tp: 0.0,
        deviation: 100, // High deviation for fire-and-forget
        type_: order_type,
        type_filling: filling_mode, // Use compatible filling mode
        type_time: ORDER_TIME_GTC,
        expiration: 0,
        comment: "Fire-and-Forget Open".to_string(),
        position: 0,
        position_by: 0,
    };
    
    // Fire the request and ignore result
    let _ = tokio::task::spawn_blocking(move || {
        let mt5_guard = mt5.lock().unwrap();
        let _ = mt5_guard.order_send(&request); // Ignore result
    }).await;
}

async fn fire_single_close_request(mt5: Arc<Mutex<MT5>>, position: &Position) {
    // Get current symbol info for closing
    let symbol_info = match get_symbol_info_fast(&mt5, &position.symbol).await {
        Some(info) => info,
        None => return, // Silently fail in fire-and-forget mode
    };
    
    // Get compatible filling mode for this symbol
    let filling_mode = get_compatible_filling_mode(&mt5, &position.symbol).await;
    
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
        deviation: 100, // High deviation for fire-and-forget
        type_: close_type,
        type_filling: filling_mode, // Use compatible filling mode
        type_time: ORDER_TIME_GTC,
        expiration: 0,
        comment: "Fire-and-Forget Close".to_string(),
        position: position.ticket,
        position_by: 0,
    };
    
    // Fire the request and ignore result
    let _ = tokio::task::spawn_blocking(move || {
        let mt5_guard = mt5.lock().unwrap();
        let _ = mt5_guard.order_send(&close_request); // Ignore result
    }).await;
}

async fn emergency_fire_single_close(mt5: Arc<Mutex<MT5>>, position: &Position) {
    // Emergency close with minimal processing - use FOK for fastest execution
    let filling_mode = get_compatible_filling_mode(&mt5, &position.symbol).await;
    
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
        deviation: 200, // Very high deviation for emergency
        type_: if position.type_ == 0 { ORDER_TYPE_SELL } else { ORDER_TYPE_BUY },
        type_filling: filling_mode, // Use compatible filling mode
        type_time: ORDER_TIME_GTC,
        expiration: 0,
        comment: "EMERGENCY CLOSE".to_string(),
        position: position.ticket,
        position_by: 0,
    };
    
    // Emergency fire - ignore all errors
    let _ = tokio::task::spawn_blocking(move || {
        if let Ok(mt5_guard) = mt5.lock() {
            let _ = mt5_guard.order_send(&close_request);
        }
    }).await;
}

async fn fire_close_by_magic(mt5: &Arc<Mutex<MT5>>, magic: u64) {
    // Get positions with specific magic number
    let positions = match get_all_positions(mt5).await {
        Ok(pos) => pos.into_iter().filter(|p| p.magic == magic).collect::<Vec<_>>(),
        Err(_) => return,
    };
    
    // Fire close requests for all positions with this magic
    for position in positions {
        let mt5_clone = Arc::clone(mt5);
        tokio::spawn(async move {
            fire_single_close_request(mt5_clone, &position).await;
        });
    }
}

// Fast helper functions

async fn get_compatible_filling_mode(mt5: &Arc<Mutex<MT5>>, symbol: &str) -> i32 {
    // Get symbol info to check supported filling modes
    let symbol_info = get_symbol_info_fast(mt5, symbol).await;
    
    if let Some(info) = symbol_info {
        // Check filling modes in order of preference for fire-and-forget
        if info.filling_mode & SYMBOL_FILLING_FOK != 0 {
            return ORDER_FILLING_FOK; // Fill or Kill - best for fire-and-forget
        }
        if info.filling_mode & SYMBOL_FILLING_IOC != 0 {
            return ORDER_FILLING_IOC; // Immediate or Cancel
        }
        if info.filling_mode & SYMBOL_FILLING_RETURN != 0 {
            return ORDER_FILLING_RETURN; // Return (partial fills allowed)
        }
    }
    
    // Default fallback - FOK is most commonly supported
    ORDER_FILLING_FOK
}

async fn get_symbol_info_fast(mt5: &Arc<Mutex<MT5>>, symbol: &str) -> Option<SymbolInfo> {
    let mt5_clone = Arc::clone(mt5);
    let symbol = symbol.to_string();
    
    match tokio::task::spawn_blocking(move || {
        let mt5_guard = mt5_clone.lock().unwrap();
        mt5_guard.symbol_info(&symbol)
    }).await {
        Ok(Ok(info)) => info,
        _ => None,
    }
}

async fn get_all_positions(mt5: &Arc<Mutex<MT5>>) -> MT5Result<Vec<Position>> {
    let mt5_clone = Arc::clone(mt5);
    tokio::task::spawn_blocking(move || {
        let mt5_guard = mt5_clone.lock().unwrap();
        mt5_guard.positions_get(None, None, None)
    }).await.map_err(|e| MT5Error::ConnectionError { message: format!("Async error: {}", e) })?
}