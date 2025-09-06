use metatrader5_rs::*;
use chrono::{DateTime, Utc};

fn main() -> MT5Result<()> {
    println!("=== MetaTrader5 Rust Library Demo ===\n");
    
    let mut mt5 = MT5::new();

    // Initialize MT5 connection
    if mt5.initialize(None, None, None, None, None)? {
        println!("✅ MT5 connected successfully!");

        // Get account information
        if let Some(account) = mt5.account_info()? {
            println!(
                "Account: {}, Balance: {:.2}, Equity: {:.2}, Profit: {:.2}",
                account.login, account.balance, account.equity, account.profit
            );

            // Get symbol information
            if let Some(symbol_info) = mt5.symbol_info("EURUSD")? {
                println!(
                    "EURUSD - Bid: {:.5}, Ask: {:.5}, Spread: {}",
                    symbol_info.bid, symbol_info.ask, symbol_info.spread
                );
            }

            // Get current tick
            if let Some(tick) = mt5.symbol_info_tick("EURUSD")? {
                println!(
                    "Latest EURUSD tick - Time: {}, Bid: {:.5}, Ask: {:.5}",
                    tick.time, tick.bid, tick.ask
                );
            }

            // Test copy ticks functionality
            println!("\n--- 📊 Testing Copy Ticks ---");

            // Get multiple ticks for EURUSD (last 10 ticks)
            let now = Utc::now();
            let ticks = mt5.copy_ticks_from("EURUSD", now, 10, COPY_TICKS_ALL)?;
            println!("Retrieved {} ticks for EURUSD:", ticks.len());

            for (i, tick) in ticks.iter().take(5).enumerate() {
                println!(
                    "Tick {}: Time={}, Bid={:.5}, Ask={:.5}, Volume={:.2}",
                    i + 1,
                    tick.time,
                    tick.bid,
                    tick.ask,
                    tick.volume_real
                );
            }

            // Get ticks from a specific time range (last hour)
            let now_utc = Utc::now();
            let one_hour_ago = now_utc - chrono::Duration::hours(1);

            let range_ticks = mt5.copy_ticks_range("EURUSD", one_hour_ago, now_utc, COPY_TICKS_ALL)?;
            println!("\nTicks in last hour: {}", range_ticks.len());

            if !range_ticks.is_empty() {
                let first_tick = &range_ticks[0];
                let last_tick = &range_ticks[range_ticks.len() - 1];
                println!(
                    "First tick: Time={}, Bid={:.5}, Ask={:.5}",
                    first_tick.time, first_tick.bid, first_tick.ask
                );
                println!(
                    "Last tick: Time={}, Bid={:.5}, Ask={:.5}",
                    last_tick.time, last_tick.bid, last_tick.ask
                );
            }

            // Test with different symbols
            let symbols = ["GBPUSD", "USDJPY", "AUDUSD"];
            for symbol in &symbols {
                if let Ok(symbol_ticks) = mt5.copy_ticks_from(symbol, now, 5, COPY_TICKS_ALL) {
                    println!("\n{} - Latest {} ticks:", symbol, symbol_ticks.len());
                    for tick in symbol_ticks.iter().take(3) {
                        println!("  Time={}, Bid={:.5}, Ask={:.5}", tick.time, tick.bid, tick.ask);
                    }
                } else {
                    println!("\n❌ Failed to get ticks for {}", symbol);
                }
            }

            // Test copy rates functionality
            println!("\n--- 📈 Testing Copy Rates ---");

            // Get candlestick data for EURUSD (last 20 M1 candles)
            let rates = mt5.copy_rates_from("EURUSD", TIMEFRAME_M1, now, 20)?;
            println!("Retrieved {} M1 rates for EURUSD:", rates.len());

            for (i, rate) in rates.iter().take(5).enumerate() {
                println!(
                    "Rate {}: Time={}, OHLC=({:.5}, {:.5}, {:.5}, {:.5}), Volume={}",
                    i + 1, rate.time, rate.open, rate.high, rate.low, rate.close, rate.tick_volume
                );
            }

            // Test different timeframes for EURUSD
            let timeframes = [
                (TIMEFRAME_M5, "M5"),
                (TIMEFRAME_M15, "M15"),
                (TIMEFRAME_M30, "M30"),
                (TIMEFRAME_H1, "H1"),
                (TIMEFRAME_H4, "H4"),
                (TIMEFRAME_D1, "D1"),
            ];

            println!("\n--- ⏰ Testing Different Timeframes ---");
            for (timeframe, name) in &timeframes {
                if let Ok(tf_rates) = mt5.copy_rates_from("EURUSD", *timeframe, now, 5) {
                    println!("{} - Retrieved {} candles", name, tf_rates.len());
                    if !tf_rates.is_empty() {
                        let latest = &tf_rates[tf_rates.len() - 1];
                        println!("  Latest {}: OHLC=({:.5}, {:.5}, {:.5}, {:.5})", 
                                 name, latest.open, latest.high, latest.low, latest.close);
                    }
                } else {
                    println!("{} - ❌ Failed to retrieve rates", name);
                }
            }

            // Test rates for multiple symbols with H1 timeframe
            println!("\n--- 🌍 Testing Multiple Symbols (H1) ---");
            let rate_symbols = ["GBPUSD", "USDJPY", "AUDUSD"];
            for symbol in &rate_symbols {
                if let Ok(symbol_rates) = mt5.copy_rates_from(symbol, TIMEFRAME_H1, now, 10) {
                    println!("\n{} H1 - Retrieved {} candles:", symbol, symbol_rates.len());
                    if !symbol_rates.is_empty() {
                        // Show latest candle
                        let last = &symbol_rates[symbol_rates.len() - 1];
                        println!("  Latest: Time={}, OHLC=({:.5}, {:.5}, {:.5}, {:.5})", 
                                 last.time, last.open, last.high, last.low, last.close);
                        
                        // Calculate basic statistics
                        let high_values: Vec<f64> = symbol_rates.iter().map(|r| r.high).collect();
                        let low_values: Vec<f64> = symbol_rates.iter().map(|r| r.low).collect();
                        let max_high = high_values.iter().fold(f64::NEG_INFINITY, |a, &b| a.max(b));
                        let min_low = low_values.iter().fold(f64::INFINITY, |a, &b| a.min(b));
                        println!("  Range: High={:.5}, Low={:.5}, Spread={:.5}", max_high, min_low, max_high - min_low);
                    }
                } else {
                    println!("\n{} - ❌ Failed to get H1 rates", symbol);
                }
            }

            // Get open positions
            println!("\n--- 📋 Positions & Orders ---");
            let positions = mt5.positions_get(None, None, None)?;
            println!("Open positions: {}", positions.len());
            for (i, pos) in positions.iter().enumerate() {
                println!(
                    "Position {}: Symbol={}, Volume={:.2}, Profit={:.2}",
                    i + 1, pos.symbol, pos.volume, pos.profit
                );
            }

            // Get pending orders
            let orders = mt5.orders_get(None, None, None)?;
            println!("Pending orders: {}", orders.len());

            // Get MT5 version and terminal info
            println!("\n--- ℹ️ System Information ---");
            let (major, minor, build) = mt5.version()?;
            println!("MT5 Version: {}.{} Build {}", major, minor, build);

            if let Some(terminal) = mt5.terminal_info()? {
                println!(
                    "Terminal: {}, Company: {}, Connected: {}",
                    terminal.name, terminal.company, terminal.connected
                );
            }

            println!("\n✅ MT5 operations completed successfully!");
        } else {
            println!("❌ Failed to get account info");
        }
    } else {
        println!("❌ Failed to initialize MT5 connection");
        println!("Make sure MetaTrader5 is running and Python integration is enabled.");
    }
    
    Ok(())
}