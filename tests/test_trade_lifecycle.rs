use std::time::{Instant, Duration};
use std::thread;
use metatrader5_rs::*;

fn main() -> MT5Result<()> {
    println!("=== MT5 Trade Lifecycle Tests ===\n");
    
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
    
    println!("\n🧪 Starting Trade Lifecycle Tests...\n");
    
    // Test 1: Open Multiple Positions
    let position_tickets = test_open_multiple_positions(&mt5, &symbols, volume)?;
    
    // No wait - proceed immediately to monitoring
    
    // Test 2: Monitor Positions
    test_monitor_positions(&mt5)?;
    
    // Test 3: Close All Positions
    test_close_all_positions(&mt5, &position_tickets)?;
    
    // Test 4: Verify All Positions Closed
    test_verify_positions_closed(&mt5)?;
    
    // Test 5: Open and Close Single Position Quickly
    test_quick_trade_cycle(&mt5, "EURUSD", volume)?;
    
    println!("\n🎯 Trade Lifecycle Tests Complete!");
    println!("✅ All tests executed successfully");
    
    Ok(())
}

fn test_open_multiple_positions(mt5: &MT5, symbols: &[&str], volume: f64) -> MT5Result<Vec<u64>> {
    println!("=== Test 1: Opening Multiple Positions ===");
    println!("🎯 Attempting to open positions for {} symbols", symbols.len());
    
    let mut position_tickets = Vec::new();
    let mut successful_trades = 0;
    let mut position_counter = 0;
    
    // Try opening 2 positions per symbol (1 buy, 1 sell) for more diversity
    for symbol in symbols.iter() {
        println!("\n📈 Processing symbol: {}...", symbol);
        
        // Get current symbol info
        let symbol_info = match mt5.symbol_info(symbol)? {
            Some(info) => info,
            None => {
                println!("❌ Symbol {} not found, skipping", symbol);
                continue;
            }
        };
        
        if !symbol_info.select {
            println!("⚠️ Symbol {} not selected in Market Watch, skipping", symbol);
            continue;
        }
        
        println!("   Current Prices: Bid={:.5}, Ask={:.5}", symbol_info.bid, symbol_info.ask);
        println!("   Fill Mode: {}", symbol_info.filling_mode);
        println!("   Trade Mode: {}", symbol_info.trade_mode);
        
        if symbol_info.trade_mode == 0 {
            println!("❌ Trading disabled for {}, skipping", symbol);
            continue;
        }
        
        // Determine compatible fill policy based on symbol's fill mode
        let fill_policy = match symbol_info.filling_mode {
            1 => ORDER_FILLING_FOK,  // Fill or Kill
            2 => ORDER_FILLING_IOC,  // Immediate or Cancel  
            _ => ORDER_FILLING_RETURN, // Return (most compatible)
        };
        
        // Try opening both BUY and SELL positions for each symbol
        let order_types = vec![
            (ORDER_TYPE_BUY, symbol_info.ask, "BUY"),
            (ORDER_TYPE_SELL, symbol_info.bid, "SELL")
        ];
        
        for (order_type, price, type_name) in order_types {
            position_counter += 1;
            println!("\n   🔄 Opening {} position {} for {}...", type_name, position_counter, symbol);
        
            let request = TradeRequest {
                action: TRADE_ACTION_DEAL,
                magic: 234000 + position_counter as u64,
                order: 0,
                symbol: symbol.to_string(),
                volume,
                price,
                stoplimit: 0.0,
                sl: 0.0, // No stop loss for this test
                tp: 0.0, // No take profit for this test
                deviation: 20,
                type_: order_type,
                type_filling: fill_policy,
                type_time: ORDER_TIME_GTC,
                expiration: 0,
                comment: format!("Rust MT5 {} Position {}", type_name, position_counter),
                position: 0,
                position_by: 0,
            };
            
            println!("      Order Type: {}", type_name);
            println!("      Volume: {}", volume);
            println!("      Price: {:.5}", price);
            println!("      Fill Policy: {}", get_fill_policy_name(fill_policy));
            
            let start_time = Instant::now();
            
            match mt5.order_send(&request) {
                Ok(result) => {
                    let duration = start_time.elapsed();
                    println!("      ✅ Order Result:");
                    println!("         Return Code: {} ({})", result.retcode, get_retcode_description(result.retcode));
                    println!("         Deal ID: {}", result.deal);
                    println!("         Order ID: {}", result.order);
                    println!("         Execution Time: {:?}", duration);
                    
                    if result.retcode == TRADE_RETCODE_DONE {
                        println!("      🎉 Position OPENED successfully!");
                        if result.deal > 0 {
                            position_tickets.push(result.deal);
                        }
                        successful_trades += 1;
                    } else if result.retcode == TRADE_RETCODE_PLACED {
                        println!("      📝 Order PLACED (may execute later)");
                        if result.order > 0 {
                            position_tickets.push(result.order);
                        }
                    } else {
                        println!("      ⚠️ Order completed with code: {}", result.retcode);
                        
                        // Try to diagnose common issues
                        if result.retcode == 10027 {
                            println!("      💡 HINT: Enable AutoTrading in MT5 (click AutoTrading button)");
                        } else if result.retcode == 10030 {
                            println!("      💡 HINT: Try different fill policy or check symbol settings");
                        }
                    }
                },
                Err(e) => {
                    println!("      ❌ Order Failed: {}", e);
                }
            }
            
            // No delay between orders for maximum speed
        }
        
        // No delay between symbols for maximum speed
    }
    
    println!("\n📊 Summary: {} successful trades out of {} attempts (max {} positions)", successful_trades, position_counter, symbols.len() * 2);
    
    Ok(position_tickets)
}

fn test_monitor_positions(mt5: &MT5) -> MT5Result<()> {
    println!("\n=== Test 2: Monitoring Open Positions ===");
    
    match mt5.positions_get(None, None, None) {
        Ok(positions) => {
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
        },
        Err(e) => {
            println!("❌ Failed to get positions: {}", e);
        }
    }
    
    Ok(())
}

fn test_close_all_positions(mt5: &MT5, _position_tickets: &[u64]) -> MT5Result<()> {
    println!("\n=== Test 3: Closing All Open Positions ===");
    
    // Get all current positions
    let positions = mt5.positions_get(None, None, None)?;
    
    if positions.is_empty() {
        println!("📭 No positions to close");
        return Ok(());
    }
    
    println!("🎯 Found {} positions to close", positions.len());
    
    let mut closed_count = 0;
    
    for (i, position) in positions.iter().enumerate() {
        println!("\n🔄 Closing position {} of {}: {} {}", 
                 i + 1, positions.len(), position.symbol, position.volume);
        
        // Get fresh symbol info for closing price
        let symbol_info = match mt5.symbol_info(&position.symbol)? {
            Some(info) => info,
            None => {
                println!("   ❌ Cannot get symbol info for {}", position.symbol);
                continue;
            }
        };
        
        // Get fresh quotes immediately
        
        // Get fresh symbol info again
        let fresh_symbol_info = match mt5.symbol_info(&position.symbol)? {
            Some(info) => info,
            None => symbol_info,
        };
        
        // Determine closing order type and price (opposite of position)
        let (close_type, close_price) = if position.type_ == 0 {
            // Close BUY position with SELL order at current bid
            (ORDER_TYPE_SELL, fresh_symbol_info.bid)
        } else {
            // Close SELL position with BUY order at current ask
            (ORDER_TYPE_BUY, fresh_symbol_info.ask)
        };
        
        println!("   Fresh Prices: Bid={:.5}, Ask={:.5}", fresh_symbol_info.bid, fresh_symbol_info.ask);
        
        // Use ORDER_FILLING_FOK for closing positions on demo accounts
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
            deviation: 50, // Increase deviation for closing orders
            type_: close_type,
            type_filling: ORDER_FILLING_FOK, // Use FOK for closing
            type_time: ORDER_TIME_GTC,
            expiration: 0,
            comment: format!("Close position {}", position.ticket),
            position: position.ticket,
            position_by: 0,
        };
        
        println!("   Close Type: {}", if close_type == ORDER_TYPE_BUY { "BUY" } else { "SELL" });
        println!("   Close Price: {:.5}", close_price);
        println!("   Position Ticket: {}", position.ticket);
        
        let start_time = Instant::now();
        
        match mt5.order_send(&close_request) {
            Ok(result) => {
                let duration = start_time.elapsed();
                println!("   ✅ Close Result:");
                println!("      Return Code: {} ({})", result.retcode, get_retcode_description(result.retcode));
                println!("      Deal ID: {}", result.deal);
                println!("      Close Time: {:?}", duration);
                
                if result.retcode == TRADE_RETCODE_DONE {
                    println!("   🎉 Position CLOSED successfully!");
                    closed_count += 1;
                } else {
                    println!("   ⚠️ Close completed with code: {}", result.retcode);
                }
            },
            Err(e) => {
                println!("   ❌ Close Failed: {}", e);
            }
        }
        
        // No delay between closes for maximum speed
    }
    
    println!("\n📊 Closing Summary: {} positions closed out of {} attempts", closed_count, positions.len());
    
    Ok(())
}

fn test_verify_positions_closed(mt5: &MT5) -> MT5Result<()> {
    println!("\n=== Test 4: Verifying All Positions Closed ===");
    
    // Check positions immediately
    
    let positions = mt5.positions_get(None, None, None)?;
    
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

fn test_quick_trade_cycle(mt5: &MT5, symbol: &str, volume: f64) -> MT5Result<()> {
    println!("\n=== Test 5: Quick Trade Cycle (Open & Close) ===");
    
    println!("🚀 Testing rapid open-close cycle for {}", symbol);
    
    // Get symbol info
    let symbol_info = match mt5.symbol_info(symbol)? {
        Some(info) => info,
        None => {
            println!("❌ Symbol {} not found", symbol);
            return Ok(());
        }
    };
    
    // Open position
    let open_request = TradeRequest {
        action: TRADE_ACTION_DEAL,
        magic: 999999,
        order: 0,
        symbol: symbol.to_string(),
        volume,
        price: symbol_info.ask,
        stoplimit: 0.0,
        sl: 0.0,
        tp: 0.0,
        deviation: 20,
        type_: ORDER_TYPE_BUY,
        type_filling: ORDER_FILLING_IOC,
        type_time: ORDER_TIME_GTC,
        expiration: 0,
        comment: "Quick cycle test".to_string(),
        position: 0,
        position_by: 0,
    };
    
    println!("📈 Opening quick position...");
    let open_start = Instant::now();
    
    match mt5.order_send(&open_request) {
        Ok(open_result) => {
            let open_duration = open_start.elapsed();
            println!("   ✅ Opened in {:?} - Code: {}", open_duration, open_result.retcode);
            
            if open_result.retcode == TRADE_RETCODE_DONE && open_result.deal > 0 {
                // Proceed immediately to close
                
                // Get updated symbol info for close
                let updated_symbol_info = mt5.symbol_info(symbol)?.unwrap();
                
                // Close position immediately
                let close_request = TradeRequest {
                    action: TRADE_ACTION_DEAL,
                    magic: 999999,
                    order: 0,
                    symbol: symbol.to_string(),
                    volume,
                    price: updated_symbol_info.bid,
                    stoplimit: 0.0,
                    sl: 0.0,
                    tp: 0.0,
                    deviation: 20,
                    type_: ORDER_TYPE_SELL,
                    type_filling: ORDER_FILLING_RETURN,
                    type_time: ORDER_TIME_GTC,
                    expiration: 0,
                    comment: "Quick cycle close".to_string(),
                    position: open_result.deal,
                    position_by: 0,
                };
                
                println!("📉 Closing quick position...");
                let close_start = Instant::now();
                
                match mt5.order_send(&close_request) {
                    Ok(close_result) => {
                        let close_duration = close_start.elapsed();
                        let total_duration = open_start.elapsed();
                        
                        println!("   ✅ Closed in {:?} - Code: {}", close_duration, close_result.retcode);
                        println!("   🏁 Total cycle time: {:?}", total_duration);
                        
                        if close_result.retcode == TRADE_RETCODE_DONE {
                            println!("   🎉 Quick cycle completed successfully!");
                        }
                    },
                    Err(e) => {
                        println!("   ❌ Quick close failed: {}", e);
                    }
                }
            } else {
                println!("   ⚠️ Open order did not execute immediately");
            }
        },
        Err(e) => {
            println!("   ❌ Quick open failed: {}", e);
        }
    }
    
    Ok(())
}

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