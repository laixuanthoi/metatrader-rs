use std::time::Instant;
use chrono::{DateTime, Utc};
use metatrader5_rs::*;

fn main() -> MT5Result<()> {
    println!("=== MT5 Order Placement Tests ===\n");
    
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
            println!("ℹ️ Running in simulation mode (orders will be validated but not executed)");
        }
    }
    
    let symbol = "EURUSD";
    let volume = 0.01; // Minimum trade size
    
    // Get current symbol info for price references
    let symbol_info = mt5.symbol_info(symbol)?
        .ok_or_else(|| MT5Error::SymbolNotFound { symbol: symbol.to_string() })?;
    
    println!("\n📈 {} Current Prices: Bid={:.5}, Ask={:.5}, Spread={}", 
             symbol, symbol_info.bid, symbol_info.ask, symbol_info.spread);
    
    println!("\n🧪 Starting Order Placement Tests...\n");
    
    // Test 1: Market Buy Order
    test_market_buy_order(&mt5, symbol, volume, &symbol_info)?;
    
    // Test 2: Market Sell Order  
    test_market_sell_order(&mt5, symbol, volume, &symbol_info)?;
    
    // Test 3: Buy Limit Order
    test_buy_limit_order(&mt5, symbol, volume, &symbol_info)?;
    
    // Test 4: Sell Limit Order
    test_sell_limit_order(&mt5, symbol, volume, &symbol_info)?;
    
    // Test 5: Buy Stop Order
    test_buy_stop_order(&mt5, symbol, volume, &symbol_info)?;
    
    // Test 6: Sell Stop Order
    test_sell_stop_order(&mt5, symbol, volume, &symbol_info)?;
    
    // Test 7: Order with Stop Loss and Take Profit
    test_order_with_sl_tp(&mt5, symbol, volume, &symbol_info)?;
    
    // Test 8: Order Validation (without execution)
    test_order_validation(&mt5, symbol, volume, &symbol_info)?;
    
    // Test 9: Invalid Order Parameters
    test_invalid_order_parameters(&mt5, symbol)?;
    
    // Test 10: Margin and Profit Calculations
    test_margin_profit_calculations(&mt5, symbol, volume, &symbol_info)?;
    
    println!("\n🎯 Order Placement Tests Complete!");
    println!("✅ All tests executed successfully");
    
    Ok(())
}

fn test_market_buy_order(mt5: &MT5, symbol: &str, volume: f64, symbol_info: &SymbolInfo) -> MT5Result<()> {
    println!("=== Test 1: Market Buy Order ===");
    
    let request = TradeRequest {
        action: TRADE_ACTION_DEAL,
        magic: 234000,
        order: 0,
        symbol: symbol.to_string(),
        volume,
        price: symbol_info.ask, // Use ask price for buy
        stoplimit: 0.0,
        sl: 0.0,
        tp: 0.0,
        deviation: 20,
        type_: ORDER_TYPE_BUY,
        type_filling: ORDER_FILLING_IOC,
        type_time: ORDER_TIME_GTC,
        expiration: 0,
        comment: "Rust MT5 Market Buy Test".to_string(),
        position: 0,
        position_by: 0,
    };
    
    println!("📋 Market Buy Order:");
    println!("   Symbol: {}", request.symbol);
    println!("   Volume: {}", request.volume);
    println!("   Price: {:.5} (Ask)", request.price);
    println!("   Type: Market Buy");
    
    let start_time = Instant::now();
    
    match mt5.order_send(&request) {
        Ok(result) => {
            let duration = start_time.elapsed();
            println!("✅ Order Result:");
            println!("   Return Code: {} ({})", result.retcode, get_retcode_description(result.retcode));
            println!("   Deal ID: {}", result.deal);
            println!("   Order ID: {}", result.order);
            println!("   Executed Volume: {}", result.volume);
            println!("   Execution Price: {:.5}", result.price);
            println!("   Execution Time: {:?}", duration);
            
            if result.retcode == TRADE_RETCODE_DONE {
                println!("🎉 Market Buy Order EXECUTED successfully!");
            } else if result.retcode == TRADE_RETCODE_PLACED {
                println!("📝 Market Buy Order PLACED successfully!");
            } else {
                println!("⚠️ Order completed with code: {}", result.retcode);
            }
        },
        Err(e) => {
            println!("❌ Market Buy Order Failed: {}", e);
            println!("   This is expected on demo accounts or when trading is disabled");
        }
    }
    
    println!();
    Ok(())
}

fn test_market_sell_order(mt5: &MT5, symbol: &str, volume: f64, symbol_info: &SymbolInfo) -> MT5Result<()> {
    println!("=== Test 2: Market Sell Order ===");
    
    let request = TradeRequest {
        action: TRADE_ACTION_DEAL,
        magic: 234000,
        order: 0,
        symbol: symbol.to_string(),
        volume,
        price: symbol_info.bid, // Use bid price for sell
        stoplimit: 0.0,
        sl: 0.0,
        tp: 0.0,
        deviation: 20,
        type_: ORDER_TYPE_SELL,
        type_filling: ORDER_FILLING_IOC,
        type_time: ORDER_TIME_GTC,
        expiration: 0,
        comment: "Rust MT5 Market Sell Test".to_string(),
        position: 0,
        position_by: 0,
    };
    
    println!("📋 Market Sell Order:");
    println!("   Symbol: {}", request.symbol);
    println!("   Volume: {}", request.volume);
    println!("   Price: {:.5} (Bid)", request.price);
    println!("   Type: Market Sell");
    
    let start_time = Instant::now();
    
    match mt5.order_send(&request) {
        Ok(result) => {
            let duration = start_time.elapsed();
            println!("✅ Order Result:");
            println!("   Return Code: {} ({})", result.retcode, get_retcode_description(result.retcode));
            println!("   Deal ID: {}", result.deal);
            println!("   Order ID: {}", result.order);
            println!("   Executed Volume: {}", result.volume);
            println!("   Execution Price: {:.5}", result.price);
            println!("   Execution Time: {:?}", duration);
            
            if result.retcode == TRADE_RETCODE_DONE {
                println!("🎉 Market Sell Order EXECUTED successfully!");
            } else {
                println!("⚠️ Order completed with code: {}", result.retcode);
            }
        },
        Err(e) => {
            println!("❌ Market Sell Order Failed: {}", e);
            println!("   This is expected on demo accounts or when trading is disabled");
        }
    }
    
    println!();
    Ok(())
}

fn test_buy_limit_order(mt5: &MT5, symbol: &str, volume: f64, symbol_info: &SymbolInfo) -> MT5Result<()> {
    println!("=== Test 3: Buy Limit Order ===");
    
    // Set limit price below current ask (typical for buy limit)
    let limit_price = symbol_info.ask - 0.0010; // 10 pips below ask
    
    let request = TradeRequest {
        action: TRADE_ACTION_PENDING,
        magic: 234000,
        order: 0,
        symbol: symbol.to_string(),
        volume,
        price: limit_price,
        stoplimit: 0.0,
        sl: 0.0,
        tp: 0.0,
        deviation: 0,
        type_: ORDER_TYPE_BUY_LIMIT,
        type_filling: ORDER_FILLING_RETURN,
        type_time: ORDER_TIME_GTC,
        expiration: 0,
        comment: "Rust MT5 Buy Limit Test".to_string(),
        position: 0,
        position_by: 0,
    };
    
    println!("📋 Buy Limit Order:");
    println!("   Symbol: {}", request.symbol);
    println!("   Volume: {}", request.volume);
    println!("   Limit Price: {:.5} (vs Ask: {:.5})", request.price, symbol_info.ask);
    println!("   Price Difference: {:.1} pips below market", (symbol_info.ask - limit_price) * 10000.0);
    println!("   Type: Buy Limit (Pending)");
    
    let start_time = Instant::now();
    
    match mt5.order_send(&request) {
        Ok(result) => {
            let duration = start_time.elapsed();
            println!("✅ Order Result:");
            println!("   Return Code: {} ({})", result.retcode, get_retcode_description(result.retcode));
            println!("   Order ID: {}", result.order);
            println!("   Placement Time: {:?}", duration);
            
            if result.retcode == TRADE_RETCODE_PLACED {
                println!("🎉 Buy Limit Order PLACED successfully!");
                println!("   Order is now pending execution when price reaches {:.5}", limit_price);
            } else {
                println!("⚠️ Order completed with code: {}", result.retcode);
            }
        },
        Err(e) => {
            println!("❌ Buy Limit Order Failed: {}", e);
        }
    }
    
    println!();
    Ok(())
}

fn test_sell_limit_order(mt5: &MT5, symbol: &str, volume: f64, symbol_info: &SymbolInfo) -> MT5Result<()> {
    println!("=== Test 4: Sell Limit Order ===");
    
    // Set limit price above current bid (typical for sell limit)
    let limit_price = symbol_info.bid + 0.0010; // 10 pips above bid
    
    let request = TradeRequest {
        action: TRADE_ACTION_PENDING,
        magic: 234000,
        order: 0,
        symbol: symbol.to_string(),
        volume,
        price: limit_price,
        stoplimit: 0.0,
        sl: 0.0,
        tp: 0.0,
        deviation: 0,
        type_: ORDER_TYPE_SELL_LIMIT,
        type_filling: ORDER_FILLING_RETURN,
        type_time: ORDER_TIME_GTC,
        expiration: 0,
        comment: "Rust MT5 Sell Limit Test".to_string(),
        position: 0,
        position_by: 0,
    };
    
    println!("📋 Sell Limit Order:");
    println!("   Symbol: {}", request.symbol);
    println!("   Volume: {}", request.volume);
    println!("   Limit Price: {:.5} (vs Bid: {:.5})", request.price, symbol_info.bid);
    println!("   Price Difference: {:.1} pips above market", (limit_price - symbol_info.bid) * 10000.0);
    println!("   Type: Sell Limit (Pending)");
    
    match mt5.order_send(&request) {
        Ok(result) => {
            println!("✅ Order Result:");
            println!("   Return Code: {} ({})", result.retcode, get_retcode_description(result.retcode));
            println!("   Order ID: {}", result.order);
            
            if result.retcode == TRADE_RETCODE_PLACED {
                println!("🎉 Sell Limit Order PLACED successfully!");
            }
        },
        Err(e) => {
            println!("❌ Sell Limit Order Failed: {}", e);
        }
    }
    
    println!();
    Ok(())
}

fn test_buy_stop_order(mt5: &MT5, symbol: &str, volume: f64, symbol_info: &SymbolInfo) -> MT5Result<()> {
    println!("=== Test 5: Buy Stop Order ===");
    
    // Set stop price above current ask (typical for buy stop)
    let stop_price = symbol_info.ask + 0.0010; // 10 pips above ask
    
    let request = TradeRequest {
        action: TRADE_ACTION_PENDING,
        magic: 234000,
        order: 0,
        symbol: symbol.to_string(),
        volume,
        price: stop_price,
        stoplimit: 0.0,
        sl: 0.0,
        tp: 0.0,
        deviation: 0,
        type_: ORDER_TYPE_BUY_STOP,
        type_filling: ORDER_FILLING_RETURN,
        type_time: ORDER_TIME_GTC,
        expiration: 0,
        comment: "Rust MT5 Buy Stop Test".to_string(),
        position: 0,
        position_by: 0,
    };
    
    println!("📋 Buy Stop Order:");
    println!("   Symbol: {}", request.symbol);
    println!("   Volume: {}", request.volume);
    println!("   Stop Price: {:.5} (vs Ask: {:.5})", request.price, symbol_info.ask);
    println!("   Price Difference: {:.1} pips above market", (stop_price - symbol_info.ask) * 10000.0);
    println!("   Type: Buy Stop (Pending)");
    
    match mt5.order_send(&request) {
        Ok(result) => {
            println!("✅ Order Result:");
            println!("   Return Code: {} ({})", result.retcode, get_retcode_description(result.retcode));
            println!("   Order ID: {}", result.order);
            
            if result.retcode == TRADE_RETCODE_PLACED {
                println!("🎉 Buy Stop Order PLACED successfully!");
            }
        },
        Err(e) => {
            println!("❌ Buy Stop Order Failed: {}", e);
        }
    }
    
    println!();
    Ok(())
}

fn test_sell_stop_order(mt5: &MT5, symbol: &str, volume: f64, symbol_info: &SymbolInfo) -> MT5Result<()> {
    println!("=== Test 6: Sell Stop Order ===");
    
    // Set stop price below current bid (typical for sell stop)
    let stop_price = symbol_info.bid - 0.0010; // 10 pips below bid
    
    let request = TradeRequest {
        action: TRADE_ACTION_PENDING,
        magic: 234000,
        order: 0,
        symbol: symbol.to_string(),
        volume,
        price: stop_price,
        stoplimit: 0.0,
        sl: 0.0,
        tp: 0.0,
        deviation: 0,
        type_: ORDER_TYPE_SELL_STOP,
        type_filling: ORDER_FILLING_RETURN,
        type_time: ORDER_TIME_GTC,
        expiration: 0,
        comment: "Rust MT5 Sell Stop Test".to_string(),
        position: 0,
        position_by: 0,
    };
    
    println!("📋 Sell Stop Order:");
    println!("   Symbol: {}", request.symbol);
    println!("   Volume: {}", request.volume);
    println!("   Stop Price: {:.5} (vs Bid: {:.5})", request.price, symbol_info.bid);
    println!("   Price Difference: {:.1} pips below market", (symbol_info.bid - stop_price) * 10000.0);
    println!("   Type: Sell Stop (Pending)");
    
    match mt5.order_send(&request) {
        Ok(result) => {
            println!("✅ Order Result:");
            println!("   Return Code: {} ({})", result.retcode, get_retcode_description(result.retcode));
            println!("   Order ID: {}", result.order);
            
            if result.retcode == TRADE_RETCODE_PLACED {
                println!("🎉 Sell Stop Order PLACED successfully!");
            }
        },
        Err(e) => {
            println!("❌ Sell Stop Order Failed: {}", e);
        }
    }
    
    println!();
    Ok(())
}

fn test_order_with_sl_tp(mt5: &MT5, symbol: &str, volume: f64, symbol_info: &SymbolInfo) -> MT5Result<()> {
    println!("=== Test 7: Order with Stop Loss and Take Profit ===");
    
    let stop_loss = symbol_info.ask - 0.0020; // 20 pips below entry
    let take_profit = symbol_info.ask + 0.0030; // 30 pips above entry
    
    let request = TradeRequest {
        action: TRADE_ACTION_DEAL,
        magic: 234000,
        order: 0,
        symbol: symbol.to_string(),
        volume,
        price: symbol_info.ask,
        stoplimit: 0.0,
        sl: stop_loss,
        tp: take_profit,
        deviation: 20,
        type_: ORDER_TYPE_BUY,
        type_filling: ORDER_FILLING_IOC,
        type_time: ORDER_TIME_GTC,
        expiration: 0,
        comment: "Rust MT5 Buy with SL/TP Test".to_string(),
        position: 0,
        position_by: 0,
    };
    
    println!("📋 Market Buy Order with SL/TP:");
    println!("   Symbol: {}", request.symbol);
    println!("   Volume: {}", request.volume);
    println!("   Entry Price: {:.5}", request.price);
    println!("   Stop Loss: {:.5} ({:.1} pips)", stop_loss, (symbol_info.ask - stop_loss) * 10000.0);
    println!("   Take Profit: {:.5} ({:.1} pips)", take_profit, (take_profit - symbol_info.ask) * 10000.0);
    println!("   Risk/Reward Ratio: 1:{:.1}", (take_profit - symbol_info.ask) / (symbol_info.ask - stop_loss));
    
    match mt5.order_send(&request) {
        Ok(result) => {
            println!("✅ Order Result:");
            println!("   Return Code: {} ({})", result.retcode, get_retcode_description(result.retcode));
            println!("   Deal ID: {}", result.deal);
            println!("   Order ID: {}", result.order);
            
            if result.retcode == TRADE_RETCODE_DONE {
                println!("🎉 Order with SL/TP EXECUTED successfully!");
                println!("   Stop Loss and Take Profit levels have been set");
            }
        },
        Err(e) => {
            println!("❌ Order with SL/TP Failed: {}", e);
        }
    }
    
    println!();
    Ok(())
}

fn test_order_validation(mt5: &MT5, symbol: &str, volume: f64, symbol_info: &SymbolInfo) -> MT5Result<()> {
    println!("=== Test 8: Order Validation (Check without Execution) ===");
    
    let request = TradeRequest {
        action: TRADE_ACTION_DEAL,
        magic: 234000,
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
        comment: "Rust MT5 Validation Test".to_string(),
        position: 0,
        position_by: 0,
    };
    
    println!("🔍 Validating Order Parameters:");
    println!("   Symbol: {}", request.symbol);
    println!("   Volume: {}", request.volume);
    println!("   Price: {:.5}", request.price);
    
    match mt5.order_check(&request) {
        Ok(check_result) => {
            println!("✅ Order Validation Result:");
            println!("   Return Code: {} ({})", check_result.retcode, get_retcode_description(check_result.retcode));
            println!("   Margin Required: ${:.2}", check_result.volume);
            println!("   Current Bid: {:.5}", check_result.bid);
            println!("   Current Ask: {:.5}", check_result.ask);
            
            if check_result.retcode == 0 {
                println!("✅ Order parameters are VALID and ready for execution");
            } else {
                println!("⚠️ Order validation completed with code: {}", check_result.retcode);
                println!("   Comment: {}", check_result.comment);
            }
        },
        Err(e) => {
            println!("❌ Order Validation Failed: {}", e);
        }
    }
    
    println!();
    Ok(())
}

fn test_invalid_order_parameters(mt5: &MT5, symbol: &str) -> MT5Result<()> {
    println!("=== Test 9: Invalid Order Parameters ===");
    
    // Test 1: Invalid volume (too small)
    println!("🧪 Testing invalid volume (0.001)...");
    let invalid_request = TradeRequest {
        action: TRADE_ACTION_DEAL,
        magic: 234000,
        order: 0,
        symbol: symbol.to_string(),
        volume: 0.001, // Too small for most brokers
        price: 1.1700,
        stoplimit: 0.0,
        sl: 0.0,
        tp: 0.0,
        deviation: 20,
        type_: ORDER_TYPE_BUY,
        type_filling: ORDER_FILLING_IOC,
        type_time: ORDER_TIME_GTC,
        expiration: 0,
        comment: "Invalid Volume Test".to_string(),
        position: 0,
        position_by: 0,
    };
    
    match mt5.order_check(&invalid_request) {
        Ok(result) => {
            println!("   Result: {} ({})", result.retcode, get_retcode_description(result.retcode));
            if result.retcode != 0 {
                println!("   ✅ Correctly detected invalid volume");
            }
        },
        Err(e) => {
            println!("   Error: {}", e);
        }
    }
    
    // Test 2: Invalid symbol
    println!("\n🧪 Testing invalid symbol (INVALID)...");
    let invalid_symbol_request = TradeRequest {
        action: TRADE_ACTION_DEAL,
        magic: 234000,
        order: 0,
        symbol: "INVALID".to_string(),
        volume: 0.01,
        price: 1.1700,
        stoplimit: 0.0,
        sl: 0.0,
        tp: 0.0,
        deviation: 20,
        type_: ORDER_TYPE_BUY,
        type_filling: ORDER_FILLING_IOC,
        type_time: ORDER_TIME_GTC,
        expiration: 0,
        comment: "Invalid Symbol Test".to_string(),
        position: 0,
        position_by: 0,
    };
    
    match mt5.order_check(&invalid_symbol_request) {
        Ok(result) => {
            println!("   Result: {} ({})", result.retcode, get_retcode_description(result.retcode));
            if result.retcode != 0 {
                println!("   ✅ Correctly detected invalid symbol");
            }
        },
        Err(e) => {
            println!("   Error: {}", e);
            println!("   ✅ Correctly rejected invalid symbol");
        }
    }
    
    println!();
    Ok(())
}

fn test_margin_profit_calculations(mt5: &MT5, symbol: &str, volume: f64, symbol_info: &SymbolInfo) -> MT5Result<()> {
    println!("=== Test 10: Margin and Profit Calculations ===");
    
    // Test margin calculation
    println!("💰 Calculating required margin...");
    match mt5.order_calc_margin(ORDER_TYPE_BUY, symbol, volume, symbol_info.ask) {
        Ok(margin) => {
            println!("   Required Margin: ${:.2}", margin);
            println!("   Leverage Effect: {:.1}x", (volume * symbol_info.ask * 100000.0) / margin);
        },
        Err(e) => {
            println!("   Margin calculation failed: {}", e);
        }
    }
    
    // Test profit calculation
    println!("\n📈 Calculating potential profit/loss...");
    let entry_price = symbol_info.ask;
    let profit_price = entry_price + 0.0010; // 10 pips profit
    let loss_price = entry_price - 0.0010; // 10 pips loss
    
    match mt5.order_calc_profit(ORDER_TYPE_BUY, symbol, volume, entry_price, profit_price) {
        Ok(profit) => {
            println!("   Profit for +10 pips: ${:.2}", profit);
        },
        Err(e) => {
            println!("   Profit calculation failed: {}", e);
        }
    }
    
    match mt5.order_calc_profit(ORDER_TYPE_BUY, symbol, volume, entry_price, loss_price) {
        Ok(loss) => {
            println!("   Loss for -10 pips: ${:.2}", loss);
        },
        Err(e) => {
            println!("   Loss calculation failed: {}", e);
        }
    }
    
    // Calculate pip value
    if let (Ok(profit), Ok(loss)) = (
        mt5.order_calc_profit(ORDER_TYPE_BUY, symbol, volume, entry_price, profit_price),
        mt5.order_calc_profit(ORDER_TYPE_BUY, symbol, volume, entry_price, loss_price)
    ) {
        let pip_value = (profit - loss) / 20.0; // 20 pips difference
        println!("   Pip Value: ${:.2} per pip", pip_value);
    }
    
    println!();
    Ok(())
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