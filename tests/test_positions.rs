use std::time::Instant;
use chrono::{DateTime, Utc};
use metatrader5_rs::*;

fn main() -> MT5Result<()> {
    println!("=== MT5 Position Management Tests ===\n");
    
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
        println!("   Free Margin: ${:.2}, Margin Level: {:.2}%", 
                 account.margin_free, account.margin_level);
    }
    
    println!("\n🧪 Starting Position Management Tests...\n");
    
    // Test 1: Get All Positions
    test_get_all_positions(&mt5)?;
    
    // Test 2: Get Positions by Symbol
    test_get_positions_by_symbol(&mt5, "EURUSD")?;
    
    // Test 3: Get Positions by Group
    test_get_positions_by_group(&mt5, "*EUR*")?;
    
    // Test 4: Position Details Analysis
    test_position_details_analysis(&mt5)?;
    
    // Test 5: Position Statistics
    test_position_statistics(&mt5)?;
    
    // Test 6: Get All Orders
    test_get_all_orders(&mt5)?;
    
    // Test 7: Get Orders by Symbol
    test_get_orders_by_symbol(&mt5, "EURUSD")?;
    
    // Test 8: Order Details Analysis
    test_order_details_analysis(&mt5)?;
    
    // Test 9: Portfolio Overview
    test_portfolio_overview(&mt5)?;
    
    println!("\n🎯 Position Management Tests Complete!");
    println!("✅ All tests executed successfully");
    
    Ok(())
}

fn test_get_all_positions(mt5: &MT5) -> MT5Result<()> {
    println!("=== Test 1: Get All Open Positions ===");
    
    let start_time = Instant::now();
    
    match mt5.positions_get(None, None, None) {
        Ok(positions) => {
            let duration = start_time.elapsed();
            println!("✅ Retrieved {} open positions in {:?}", positions.len(), duration);
            
            if positions.is_empty() {
                println!("📭 No open positions found");
                println!("   This is normal for new accounts or when no trades are active");
            } else {
                println!("📊 Open Positions Summary:");
                for (i, position) in positions.iter().enumerate() {
                    println!("   Position {}: {} {} lots @ {:.5}", 
                             i + 1,
                             position.symbol,
                             position.volume,
                             position.price_open);
                    println!("      Type: {}, Profit: ${:.2}, Swap: ${:.2}",
                             if position.type_ == 0 { "BUY" } else { "SELL" },
                             position.profit,
                             position.swap);
                }
            }
        },
        Err(e) => {
            println!("❌ Failed to get positions: {}", e);
        }
    }
    
    // Also test positions_total for comparison
    match mt5.positions_total() {
        Ok(total) => {
            println!("📊 Total positions count: {}", total);
        },
        Err(e) => {
            println!("❌ Failed to get positions total: {}", e);
        }
    }
    
    println!();
    Ok(())
}

fn test_get_positions_by_symbol(mt5: &MT5, symbol: &str) -> MT5Result<()> {
    println!("=== Test 2: Get Positions by Symbol ({}) ===", symbol);
    
    let start_time = Instant::now();
    
    match mt5.positions_get(Some(symbol), None, None) {
        Ok(positions) => {
            let duration = start_time.elapsed();
            println!("✅ Retrieved {} positions for {} in {:?}", positions.len(), symbol, duration);
            
            if positions.is_empty() {
                println!("📭 No open positions found for {}", symbol);
            } else {
                println!("📊 {} Positions:", symbol);
                for position in positions.iter() {
                    println!("   {} {} lots @ {:.5} | Profit: ${:.2} | Open: {}", 
                             if position.type_ == 0 { "BUY" } else { "SELL" },
                             position.volume,
                             position.price_open,
                             position.profit,
                             format_timestamp(position.time));
                    
                    if position.sl > 0.0 {
                        println!("      Stop Loss: {:.5}", position.sl);
                    }
                    if position.tp > 0.0 {
                        println!("      Take Profit: {:.5}", position.tp);
                    }
                }
            }
        },
        Err(e) => {
            println!("❌ Failed to get positions for {}: {}", symbol, e);
        }
    }
    
    println!();
    Ok(())
}

fn test_get_positions_by_group(mt5: &MT5, group: &str) -> MT5Result<()> {
    println!("=== Test 3: Get Positions by Group ({}) ===", group);
    
    let start_time = Instant::now();
    
    match mt5.positions_get(None, Some(group), None) {
        Ok(positions) => {
            let duration = start_time.elapsed();
            println!("✅ Retrieved {} positions in group '{}' in {:?}", positions.len(), group, duration);
            
            if positions.is_empty() {
                println!("📭 No open positions found in group '{}'", group);
            } else {
                println!("📊 Positions in group '{}':", group);
                let mut symbols = std::collections::HashSet::new();
                for position in positions.iter() {
                    symbols.insert(&position.symbol);
                }
                println!("   Symbols: {:?}", symbols.into_iter().collect::<Vec<_>>());
            }
        },
        Err(e) => {
            println!("❌ Failed to get positions for group '{}': {}", group, e);
        }
    }
    
    println!();
    Ok(())
}

fn test_position_details_analysis(mt5: &MT5) -> MT5Result<()> {
    println!("=== Test 4: Position Details Analysis ===");
    
    match mt5.positions_get(None, None, None) {
        Ok(positions) => {
            if positions.is_empty() {
                println!("📭 No positions to analyze");
                return Ok(());
            }
            
            println!("🔍 Detailed Position Analysis:");
            
            for (i, position) in positions.iter().enumerate() {
                println!("\n📊 Position {} Details:", i + 1);
                println!("   Ticket: {}", position.ticket);
                println!("   Symbol: {}", position.symbol);
                println!("   Type: {}", if position.type_ == 0 { "BUY" } else { "SELL" });
                println!("   Volume: {} lots", position.volume);
                println!("   Open Price: {:.5}", position.price_open);
                println!("   Current Price: {:.5}", position.price_current);
                println!("   Open Time: {}", format_timestamp(position.time));
                println!("   Last Update: {}", format_timestamp(position.time_update));
                
                // Calculate unrealized P&L details
                let price_diff = if position.type_ == 0 {
                    position.price_current - position.price_open // BUY position
                } else {
                    position.price_open - position.price_current // SELL position
                };
                
                println!("   Price Movement: {:.5} ({:.1} pips)", 
                         price_diff, price_diff * 10000.0);
                println!("   Unrealized P&L: ${:.2}", position.profit);
                println!("   Swap: ${:.2}", position.swap);
                println!("   Net P&L: ${:.2}", position.profit + position.swap);
                
                if position.sl > 0.0 {
                    let sl_distance = if position.type_ == 0 {
                        position.price_current - position.sl
                    } else {
                        position.sl - position.price_current
                    };
                    println!("   Stop Loss: {:.5} ({:.1} pips away)", 
                             position.sl, sl_distance * 10000.0);
                }
                
                if position.tp > 0.0 {
                    let tp_distance = if position.type_ == 0 {
                        position.tp - position.price_current
                    } else {
                        position.price_current - position.tp
                    };
                    println!("   Take Profit: {:.5} ({:.1} pips away)", 
                             position.tp, tp_distance * 10000.0);
                }
                
                if !position.comment.is_empty() {
                    println!("   Comment: {}", position.comment);
                }
                
                println!("   Magic Number: {}", position.magic);
                println!("   Identifier: {}", position.identifier);
            }
        },
        Err(e) => {
            println!("❌ Failed to analyze positions: {}", e);
        }
    }
    
    println!();
    Ok(())
}

fn test_position_statistics(mt5: &MT5) -> MT5Result<()> {
    println!("=== Test 5: Position Statistics ===");
    
    match mt5.positions_get(None, None, None) {
        Ok(positions) => {
            if positions.is_empty() {
                println!("📭 No positions for statistics");
                return Ok(());
            }
            
            // Calculate portfolio statistics
            let total_positions = positions.len();
            let buy_positions = positions.iter().filter(|p| p.type_ == 0).count();
            let sell_positions = positions.iter().filter(|p| p.type_ == 1).count();
            
            let total_profit: f64 = positions.iter().map(|p| p.profit).sum();
            let total_swap: f64 = positions.iter().map(|p| p.swap).sum();
            let total_volume: f64 = positions.iter().map(|p| p.volume).sum();
            
            let profitable_positions = positions.iter().filter(|p| p.profit > 0.0).count();
            let losing_positions = positions.iter().filter(|p| p.profit < 0.0).count();
            
            println!("📈 Portfolio Statistics:");
            println!("   Total Positions: {}", total_positions);
            println!("   Buy Positions: {} ({:.1}%)", buy_positions, 
                     (buy_positions as f64 / total_positions as f64) * 100.0);
            println!("   Sell Positions: {} ({:.1}%)", sell_positions,
                     (sell_positions as f64 / total_positions as f64) * 100.0);
            println!();
            println!("   Total Volume: {:.2} lots", total_volume);
            println!("   Total Unrealized P&L: ${:.2}", total_profit);
            println!("   Total Swap: ${:.2}", total_swap);
            println!("   Net Unrealized P&L: ${:.2}", total_profit + total_swap);
            println!();
            println!("   Profitable Positions: {} ({:.1}%)", profitable_positions,
                     (profitable_positions as f64 / total_positions as f64) * 100.0);
            println!("   Losing Positions: {} ({:.1}%)", losing_positions,
                     (losing_positions as f64 / total_positions as f64) * 100.0);
            
            if total_profit != 0.0 {
                let avg_profit = total_profit / total_positions as f64;
                println!("   Average P&L per Position: ${:.2}", avg_profit);
            }
            
            // Symbol distribution
            let mut symbol_counts = std::collections::HashMap::new();
            for position in &positions {
                *symbol_counts.entry(&position.symbol).or_insert(0) += 1;
            }
            
            println!("\n📊 Symbol Distribution:");
            for (symbol, count) in symbol_counts.iter() {
                let percentage = (*count as f64 / total_positions as f64) * 100.0;
                println!("   {}: {} positions ({:.1}%)", symbol, count, percentage);
            }
        },
        Err(e) => {
            println!("❌ Failed to calculate statistics: {}", e);
        }
    }
    
    println!();
    Ok(())
}

fn test_get_all_orders(mt5: &MT5) -> MT5Result<()> {
    println!("=== Test 6: Get All Pending Orders ===");
    
    let start_time = Instant::now();
    
    match mt5.orders_get(None, None, None) {
        Ok(orders) => {
            let duration = start_time.elapsed();
            println!("✅ Retrieved {} pending orders in {:?}", orders.len(), duration);
            
            if orders.is_empty() {
                println!("📭 No pending orders found");
            } else {
                println!("📊 Pending Orders Summary:");
                for (i, order) in orders.iter().enumerate() {
                    println!("   Order {}: {} {} lots @ {:.5}", 
                             i + 1,
                             order.symbol,
                             order.volume_current,
                             order.price_open);
                    println!("      Type: {}, State: {}, Setup: {}",
                             get_order_type_description(order.type_),
                             get_order_state_description(order.state),
                             format_timestamp(order.time_setup));
                }
            }
        },
        Err(e) => {
            println!("❌ Failed to get orders: {}", e);
        }
    }
    
    // Also test orders_total for comparison
    match mt5.orders_total() {
        Ok(total) => {
            println!("📊 Total orders count: {}", total);
        },
        Err(e) => {
            println!("❌ Failed to get orders total: {}", e);
        }
    }
    
    println!();
    Ok(())
}

fn test_get_orders_by_symbol(mt5: &MT5, symbol: &str) -> MT5Result<()> {
    println!("=== Test 7: Get Orders by Symbol ({}) ===", symbol);
    
    match mt5.orders_get(Some(symbol), None, None) {
        Ok(orders) => {
            println!("✅ Retrieved {} pending orders for {}", orders.len(), symbol);
            
            if orders.is_empty() {
                println!("📭 No pending orders found for {}", symbol);
            } else {
                println!("📊 {} Pending Orders:", symbol);
                for order in orders.iter() {
                    println!("   {} {} lots @ {:.5} | Setup: {}", 
                             get_order_type_description(order.type_),
                             order.volume_current,
                             order.price_open,
                             format_timestamp(order.time_setup));
                    
                    if order.sl > 0.0 {
                        println!("      Stop Loss: {:.5}", order.sl);
                    }
                    if order.tp > 0.0 {
                        println!("      Take Profit: {:.5}", order.tp);
                    }
                    if order.time_expiration > 0 {
                        println!("      Expiration: {}", format_timestamp(order.time_expiration));
                    }
                }
            }
        },
        Err(e) => {
            println!("❌ Failed to get orders for {}: {}", symbol, e);
        }
    }
    
    println!();
    Ok(())
}

fn test_order_details_analysis(mt5: &MT5) -> MT5Result<()> {
    println!("=== Test 8: Order Details Analysis ===");
    
    match mt5.orders_get(None, None, None) {
        Ok(orders) => {
            if orders.is_empty() {
                println!("📭 No orders to analyze");
                return Ok(());
            }
            
            println!("🔍 Detailed Order Analysis:");
            
            for (i, order) in orders.iter().enumerate() {
                println!("\n📊 Order {} Details:", i + 1);
                println!("   Ticket: {}", order.ticket);
                println!("   Symbol: {}", order.symbol);
                println!("   Type: {}", get_order_type_description(order.type_));
                println!("   State: {}", get_order_state_description(order.state));
                println!("   Volume Initial: {} lots", order.volume_initial);
                println!("   Volume Current: {} lots", order.volume_current);
                println!("   Open Price: {:.5}", order.price_open);
                println!("   Current Price: {:.5}", order.price_current);
                println!("   Setup Time: {}", format_timestamp(order.time_setup));
                
                if order.time_expiration > 0 {
                    println!("   Expiration: {}", format_timestamp(order.time_expiration));
                }
                
                if order.sl > 0.0 {
                    println!("   Stop Loss: {:.5}", order.sl);
                }
                
                if order.tp > 0.0 {
                    println!("   Take Profit: {:.5}", order.tp);
                }
                
                if order.price_stoplimit > 0.0 {
                    println!("   Stop Limit Price: {:.5}", order.price_stoplimit);
                }
                
                if !order.comment.is_empty() {
                    println!("   Comment: {}", order.comment);
                }
                
                println!("   Magic Number: {}", order.magic);
                println!("   Position ID: {}", order.position_id);
            }
        },
        Err(e) => {
            println!("❌ Failed to analyze orders: {}", e);
        }
    }
    
    println!();
    Ok(())
}

fn test_portfolio_overview(mt5: &MT5) -> MT5Result<()> {
    println!("=== Test 9: Portfolio Overview ===");
    
    // Get account info
    let account = mt5.account_info()?;
    let positions = mt5.positions_get(None, None, None)?;
    let orders = mt5.orders_get(None, None, None)?;
    
    println!("💼 Complete Portfolio Overview:");
    
    if let Some(ref acc) = account {
        println!("\n📊 Account Summary:");
        println!("   Login: {}", acc.login);
        println!("   Balance: ${:.2}", acc.balance);
        println!("   Equity: ${:.2}", acc.equity);
        println!("   Margin: ${:.2}", acc.margin);
        println!("   Free Margin: ${:.2}", acc.margin_free);
        println!("   Margin Level: {:.2}%", acc.margin_level);
        println!("   Profit: ${:.2}", acc.profit);
        
        if acc.balance > 0.0 {
            let equity_percentage = (acc.equity / acc.balance) * 100.0;
            println!("   Equity/Balance Ratio: {:.2}%", equity_percentage);
        }
        
        println!("   Currency: {}", acc.currency);
        println!("   Server: {}", acc.server);
        println!("   Trading Allowed: {}", acc.trade_allowed);
    }
    
    println!("\n🎯 Trading Activity:");
    println!("   Open Positions: {}", positions.len());
    println!("   Pending Orders: {}", orders.len());
    
    if !positions.is_empty() {
        let total_volume: f64 = positions.iter().map(|p| p.volume).sum();
        let total_profit: f64 = positions.iter().map(|p| p.profit).sum();
        println!("   Total Position Volume: {:.2} lots", total_volume);
        println!("   Total Unrealized P&L: ${:.2}", total_profit);
    }
    
    if !orders.is_empty() {
        let total_order_volume: f64 = orders.iter().map(|o| o.volume_current).sum();
        println!("   Total Pending Volume: {:.2} lots", total_order_volume);
    }
    
    // Risk assessment
    if let Some(ref acc) = account {
        if acc.margin_level > 0.0 {
            if acc.margin_level < 100.0 {
                println!("\n⚠️ Risk Warning: Low margin level ({:.2}%)", acc.margin_level);
            } else if acc.margin_level < 200.0 {
                println!("\n⚠️ Risk Notice: Moderate margin level ({:.2}%)", acc.margin_level);
            } else {
                println!("\n✅ Risk Status: Healthy margin level ({:.2}%)", acc.margin_level);
            }
        }
        
        if acc.equity < acc.balance * 0.9 {
            let drawdown = ((acc.balance - acc.equity) / acc.balance) * 100.0;
            println!("⚠️ Drawdown Alert: {:.2}% equity drawdown", drawdown);
        }
    }
    
    println!();
    Ok(())
}

fn format_timestamp(timestamp: i64) -> String {
    use chrono::{DateTime, Utc, TimeZone};
    let dt = Utc.timestamp_opt(timestamp, 0).unwrap();
    dt.format("%Y-%m-%d %H:%M:%S UTC").to_string()
}

fn get_order_type_description(order_type: i32) -> &'static str {
    match order_type {
        0 => "Buy",
        1 => "Sell", 
        2 => "Buy Limit",
        3 => "Sell Limit",
        4 => "Buy Stop",
        5 => "Sell Stop",
        6 => "Buy Stop Limit",
        7 => "Sell Stop Limit",
        8 => "Close By",
        _ => "Unknown",
    }
}

fn get_order_state_description(state: i32) -> &'static str {
    match state {
        0 => "Started",
        1 => "Placed",
        2 => "Canceled",
        3 => "Partial",
        4 => "Filled",
        5 => "Rejected",
        6 => "Expired",
        7 => "Request Add",
        8 => "Request Modify",
        9 => "Request Cancel",
        _ => "Unknown",
    }
}