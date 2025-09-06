use metatrader5_rs::*;

fn main() -> MT5Result<()> {
    println!("=== MT5 Account Diagnostics ===\n");
    
    let mut mt5 = MT5::new();
    
    // Initialize MT5 connection
    if !mt5.initialize(None, None, None, None, None)? {
        println!("Failed to initialize MT5 connection");
        return Ok(());
    }
    
    println!("✅ MT5 connected successfully!");
    
    // Get detailed account information
    if let Some(account) = mt5.account_info()? {
        println!("\n📊 Account Information:");
        println!("   Login: {}", account.login);
        println!("   Server: {}", account.server);
        println!("   Currency: {}", account.currency);
        println!("   Company: {}", account.company);
        println!("   Name: {}", account.name);
        println!("   Balance: ${:.2}", account.balance);
        println!("   Equity: ${:.2}", account.equity);
        println!("   Margin: ${:.2}", account.margin);
        println!("   Free Margin: ${:.2}", account.margin_free);
        println!("   Margin Level: {:.2}%", account.margin_level);
        
        println!("\n🔧 Trading Settings:");
        println!("   Trade Allowed: {}", if account.trade_allowed { "✅ YES" } else { "❌ NO" });
        println!("   Trade Expert: {}", if account.trade_expert { "✅ YES" } else { "❌ NO" });
        println!("   Margin SO Mode: {}", account.margin_so_mode);
        println!("   Margin SO Call: {:.2}%", account.margin_so_call);
        println!("   Margin SO SO: {:.2}%", account.margin_so_so);
        println!("   Currency Digits: {}", account.currency_digits);
        
        // Diagnose trading issues
        println!("\n🔍 Trading Diagnosis:");
        
        if !account.trade_allowed {
            println!("❌ ISSUE: Trading is not allowed on this account");
            println!("   SOLUTION: Contact your broker to enable trading");
        } else {
            println!("✅ Account trading is allowed");
        }
        
        if !account.trade_expert {
            println!("❌ ISSUE: Expert Advisor trading is disabled");
            println!("   SOLUTION: Enable AutoTrading in MetaTrader 5:");
            println!("   1. In MT5, go to Tools → Options → Expert Advisors");
            println!("   2. Check 'Allow algorithmic trading'");
            println!("   3. Check 'Allow DLL imports' (if needed)");
            println!("   4. Click the 'AutoTrading' button in the toolbar (should be green)");
        } else {
            println!("✅ Expert Advisor trading is enabled");
        }
        
        if account.balance <= 0.0 {
            println!("❌ ISSUE: Insufficient account balance");
        } else {
            println!("✅ Account has sufficient balance");
        }
        
        if account.margin_level < 100.0 && account.margin_level > 0.0 {
            println!("⚠️ WARNING: Low margin level ({:.2}%)", account.margin_level);
        }
    }
    
    // Check terminal info
    println!("\n🖥️ Terminal Information:");
    if let Some(terminal) = mt5.terminal_info()? {
        println!("   Terminal Build: {}", terminal.build);
        println!("   Terminal Name: {}", terminal.name);
        println!("   Terminal Path: {}", terminal.path);
        println!("   Terminal Company: {}", terminal.company);
        println!("   Connected: {}", if terminal.connected { "✅ YES" } else { "❌ NO" });
        println!("   Trade Allowed: {}", if terminal.trade_allowed { "✅ YES" } else { "❌ NO" });
        println!("   Email Enabled: {}", if terminal.email_enabled { "✅ YES" } else { "❌ NO" });
        println!("   Notifications Enabled: {}", if terminal.notifications_enabled { "✅ YES" } else { "❌ NO" });
        
        if !terminal.connected {
            println!("❌ ISSUE: Terminal is not connected to server");
        }
        
        if !terminal.trade_allowed {
            println!("❌ ISSUE: Trading is disabled in terminal");
            println!("   SOLUTION: Check AutoTrading button in MT5 toolbar");
        }
    }
    
    // Test a symbol to check its trading status
    println!("\n📈 Symbol Trading Status:");
    let test_symbols = vec!["EURUSD", "GBPUSD", "USDJPY"];
    
    for symbol in test_symbols {
        if let Some(symbol_info) = mt5.symbol_info(symbol)? {
            println!("   {} Status:", symbol);
            println!("      Selected: {}", if symbol_info.select { "✅ YES" } else { "❌ NO" });
            println!("      Visible: {}", if symbol_info.visible { "✅ YES" } else { "❌ NO" });
            println!("      Trade Mode: {}", get_trade_mode_description(symbol_info.trade_mode));
            println!("      Fill Mode: {}", symbol_info.filling_mode);
            println!("      Min Volume: {}", symbol_info.volume_min);
            println!("      Max Volume: {}", symbol_info.volume_max);
            println!("      Volume Step: {}", symbol_info.volume_step);
            println!("      Spread: {} points", symbol_info.spread);
            
            if !symbol_info.select {
                println!("      ⚠️ Symbol not selected in Market Watch");
            }
            
            if symbol_info.trade_mode == 0 {
                println!("      ❌ Trading disabled for this symbol");
            }
        } else {
            println!("   ❌ {}: Symbol not found", symbol);
        }
    }
    
    // Final recommendations
    println!("\n💡 Troubleshooting Steps:");
    println!("1. Enable AutoTrading in MT5:");
    println!("   - Click the 'AutoTrading' button in toolbar (should be green)");
    println!("   - Go to Tools → Options → Expert Advisors");
    println!("   - Check 'Allow algorithmic trading'");
    println!("2. Ensure symbols are in Market Watch");
    println!("3. Check if account allows Expert Advisor trading");
    println!("4. Verify account has sufficient balance and margin");
    
    Ok(())
}

fn get_trade_mode_description(mode: i32) -> &'static str {
    match mode {
        0 => "Disabled",
        1 => "Long positions only", 
        2 => "Short positions only",
        3 => "Close positions only",
        4 => "Full trading",
        _ => "Unknown",
    }
}