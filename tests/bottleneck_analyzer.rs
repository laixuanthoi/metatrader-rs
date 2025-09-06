use std::time::Instant;
use std::collections::HashMap;
use chrono::{DateTime, Utc, Duration};
use metatrader5_rs::*;

#[derive(Debug, Clone)]
struct PerformanceMetrics {
    operation: String,
    data_size: usize,
    duration_ms: u128,
    records_per_second: f64,
    memory_mb: f64,
    success: bool,
    error_message: Option<String>,
}

struct BottleneckAnalyzer {
    metrics: Vec<PerformanceMetrics>,
    mt5: MT5,
}

impl BottleneckAnalyzer {
    fn new() -> MT5Result<Self> {
        let mut mt5 = MT5::new();
        
        if !mt5.initialize(None, None, None, None, None)? {
            return Err(MT5Error::ConnectionError { 
                message: "Failed to initialize MT5".to_string() 
            });
        }
        
        Ok(Self {
            metrics: Vec::new(),
            mt5,
        })
    }
    
    fn analyze_tick_performance(&mut self, symbol: &str) -> MT5Result<()> {
        println!("=== Analyzing Tick Performance Bottlenecks ===\n");
        
        let now = Utc::now();
        let test_sizes = vec![10, 50, 100, 500, 1000, 2000, 5000, 10000, 25000, 50000];
        
        for &size in &test_sizes {
            println!("Testing {} ticks...", size);
            
            let start = Instant::now();
            
            match self.mt5.copy_ticks_from(symbol, now, size, COPY_TICKS_ALL) {
                Ok(ticks) => {
                    let duration = start.elapsed();
                    let records_per_sec = if duration.as_secs_f64() > 0.0 {
                        ticks.len() as f64 / duration.as_secs_f64()
                    } else {
                        0.0
                    };
                    
                    let metric = PerformanceMetrics {
                        operation: format!("copy_ticks_from({})", size),
                        data_size: ticks.len(),
                        duration_ms: duration.as_millis(),
                        records_per_second: records_per_sec,
                        memory_mb: estimate_tick_memory(&ticks),
                        success: true,
                        error_message: None,
                    };
                    
                    println!("  ✅ {} ticks in {}ms ({:.1} ticks/sec)", 
                             ticks.len(), duration.as_millis(), records_per_sec);
                    
                    self.metrics.push(metric);
                    
                    // Stop if performance degrades significantly
                    if duration.as_millis() > 30000 {
                        println!("  ⚠️ Stopping due to slow performance (>30s)");
                        break;
                    }
                },
                Err(e) => {
                    let duration = start.elapsed();
                    println!("  ❌ Failed in {}ms: {}", duration.as_millis(), e);
                    
                    let metric = PerformanceMetrics {
                        operation: format!("copy_ticks_from({})", size),
                        data_size: 0,
                        duration_ms: duration.as_millis(),
                        records_per_second: 0.0,
                        memory_mb: 0.0,
                        success: false,
                        error_message: Some(e.to_string()),
                    };
                    
                    self.metrics.push(metric);
                }
            }
            
            std::thread::sleep(std::time::Duration::from_millis(200));
        }
        
        Ok(())
    }
    
    fn analyze_rate_performance(&mut self, symbol: &str) -> MT5Result<()> {
        println!("\n=== Analyzing Rate Performance Bottlenecks ===\n");
        
        let now = Utc::now();
        let test_sizes = vec![10, 50, 100, 500, 1000, 2000, 5000, 10000, 25000, 50000, 100000];
        
        for &size in &test_sizes {
            println!("Testing {} M1 rates...", size);
            
            let start = Instant::now();
            
            match self.mt5.copy_rates_from(symbol, TIMEFRAME_M1, now, size) {
                Ok(rates) => {
                    let duration = start.elapsed();
                    let records_per_sec = if duration.as_secs_f64() > 0.0 {
                        rates.len() as f64 / duration.as_secs_f64()
                    } else {
                        0.0
                    };
                    
                    let metric = PerformanceMetrics {
                        operation: format!("copy_rates_from(M1, {})", size),
                        data_size: rates.len(),
                        duration_ms: duration.as_millis(),
                        records_per_second: records_per_sec,
                        memory_mb: estimate_rate_memory(&rates),
                        success: true,
                        error_message: None,
                    };
                    
                    println!("  ✅ {} rates in {}ms ({:.1} rates/sec)", 
                             rates.len(), duration.as_millis(), records_per_sec);
                    
                    self.metrics.push(metric);
                    
                    // Stop if performance degrades significantly
                    if duration.as_millis() > 45000 {
                        println!("  ⚠️ Stopping due to slow performance (>45s)");
                        break;
                    }
                },
                Err(e) => {
                    let duration = start.elapsed();
                    println!("  ❌ Failed in {}ms: {}", duration.as_millis(), e);
                    
                    let metric = PerformanceMetrics {
                        operation: format!("copy_rates_from(M1, {})", size),
                        data_size: 0,
                        duration_ms: duration.as_millis(),
                        records_per_second: 0.0,
                        memory_mb: 0.0,
                        success: false,
                        error_message: Some(e.to_string()),
                    };
                    
                    self.metrics.push(metric);
                }
            }
            
            std::thread::sleep(std::time::Duration::from_millis(300));
        }
        
        Ok(())
    }
    
    fn analyze_timeframe_scaling(&mut self, symbol: &str) -> MT5Result<()> {
        println!("\n=== Analyzing Timeframe Scaling ===\n");
        
        let now = Utc::now();
        let timeframes = vec![
            (TIMEFRAME_M1, "M1", 5000),
            (TIMEFRAME_M5, "M5", 2000),
            (TIMEFRAME_M15, "M15", 1000),
            (TIMEFRAME_M30, "M30", 500),
            (TIMEFRAME_H1, "H1", 500),
            (TIMEFRAME_H4, "H4", 200),
            (TIMEFRAME_D1, "D1", 100),
        ];
        
        for (timeframe, name, count) in timeframes {
            println!("Testing {} {} rates...", count, name);
            
            let start = Instant::now();
            
            match self.mt5.copy_rates_from(symbol, timeframe, now, count) {
                Ok(rates) => {
                    let duration = start.elapsed();
                    let records_per_sec = if duration.as_secs_f64() > 0.0 {
                        rates.len() as f64 / duration.as_secs_f64()
                    } else {
                        0.0
                    };
                    
                    let metric = PerformanceMetrics {
                        operation: format!("copy_rates_from({}, {})", name, count),
                        data_size: rates.len(),
                        duration_ms: duration.as_millis(),
                        records_per_second: records_per_sec,
                        memory_mb: estimate_rate_memory(&rates),
                        success: true,
                        error_message: None,
                    };
                    
                    println!("  ✅ {} {} rates in {}ms ({:.1} rates/sec)", 
                             rates.len(), name, duration.as_millis(), records_per_sec);
                    
                    self.metrics.push(metric);
                },
                Err(e) => {
                    println!("  ❌ Failed {}: {}", name, e);
                }
            }
        }
        
        Ok(())
    }
    
    fn generate_bottleneck_report(&self) {
        println!("\n=== BOTTLENECK ANALYSIS REPORT ===\n");
        
        // Find performance patterns
        let mut tick_metrics: Vec<_> = self.metrics.iter()
            .filter(|m| m.operation.contains("copy_ticks_from") && m.success)
            .collect();
        tick_metrics.sort_by_key(|m| m.data_size);
        
        let mut rate_metrics: Vec<_> = self.metrics.iter()
            .filter(|m| m.operation.contains("copy_rates_from") && m.success)
            .collect();
        rate_metrics.sort_by_key(|m| m.data_size);
        
        println!("📊 PERFORMANCE SUMMARY:");
        println!("========================");
        
        // Tick performance analysis
        if !tick_metrics.is_empty() {
            println!("\n🔹 TICK PERFORMANCE:");
            let fastest_tick = tick_metrics.iter().max_by(|a, b| a.records_per_second.partial_cmp(&b.records_per_second).unwrap()).unwrap();
            let slowest_tick = tick_metrics.iter().min_by(|a, b| a.records_per_second.partial_cmp(&b.records_per_second).unwrap()).unwrap();
            
            println!("  Best performance: {:.1} ticks/sec ({} ticks in {}ms)", 
                     fastest_tick.records_per_second, fastest_tick.data_size, fastest_tick.duration_ms);
            println!("  Worst performance: {:.1} ticks/sec ({} ticks in {}ms)", 
                     slowest_tick.records_per_second, slowest_tick.data_size, slowest_tick.duration_ms);
            
            // Find scaling bottleneck
            let mut degradation_point = None;
            for window in tick_metrics.windows(2) {
                let current_perf = window[1].records_per_second;
                let prev_perf = window[0].records_per_second;
                
                if current_perf < prev_perf * 0.5 { // 50% performance drop
                    degradation_point = Some(window[1].data_size);
                    break;
                }
            }
            
            if let Some(point) = degradation_point {
                println!("  ⚠️ Performance degradation starts around {} ticks", point);
            }
        }
        
        // Rate performance analysis
        if !rate_metrics.is_empty() {
            println!("\n🔹 RATE PERFORMANCE:");
            let fastest_rate = rate_metrics.iter().max_by(|a, b| a.records_per_second.partial_cmp(&b.records_per_second).unwrap()).unwrap();
            let slowest_rate = rate_metrics.iter().min_by(|a, b| a.records_per_second.partial_cmp(&b.records_per_second).unwrap()).unwrap();
            
            println!("  Best performance: {:.1} rates/sec ({} rates in {}ms)", 
                     fastest_rate.records_per_second, fastest_rate.data_size, fastest_rate.duration_ms);
            println!("  Worst performance: {:.1} rates/sec ({} rates in {}ms)", 
                     slowest_rate.records_per_second, slowest_rate.data_size, slowest_rate.duration_ms);
        }
        
        // Memory usage analysis
        let max_memory = self.metrics.iter()
            .map(|m| m.memory_mb)
            .fold(0.0f64, |a, b| a.max(b));
        
        println!("\n🔹 MEMORY USAGE:");
        println!("  Peak memory usage: {:.2} MB", max_memory);
        
        // Error analysis
        let failed_operations: Vec<_> = self.metrics.iter()
            .filter(|m| !m.success)
            .collect();
        
        if !failed_operations.is_empty() {
            println!("\n🔹 FAILED OPERATIONS:");
            for op in &failed_operations {
                println!("  ❌ {}: {}", op.operation, op.error_message.as_ref().unwrap_or(&"Unknown error".to_string()));
            }
        }
        
        // Recommendations
        println!("\n🔹 RECOMMENDATIONS:");
        
        if tick_metrics.iter().any(|m| m.duration_ms > 10000) {
            println!("  • Consider chunking large tick requests (>10k records)");
        }
        
        if rate_metrics.iter().any(|m| m.duration_ms > 15000) {
            println!("  • Consider chunking large rate requests (>25k records)");
        }
        
        if max_memory > 100.0 {
            println!("  • Monitor memory usage for large datasets (>100MB)");
        }
        
        if !failed_operations.is_empty() {
            println!("  • Handle MT5 connection timeouts and data limits");
        }
        
        println!("\n📈 DETAILED METRICS:");
        println!("====================");
        for metric in &self.metrics {
            if metric.success {
                println!("{:<35} | {:>8} records | {:>8}ms | {:>10.1} rec/s | {:>8.2} MB", 
                         metric.operation, metric.data_size, metric.duration_ms, 
                         metric.records_per_second, metric.memory_mb);
            }
        }
    }
}

fn main() -> MT5Result<()> {
    let mut analyzer = BottleneckAnalyzer::new()?;
    
    println!("MT5 Bottleneck Analyzer");
    println!("========================\n");
    
    if let Some(account) = analyzer.mt5.account_info()? {
        println!("Account: {}, Balance: {}", account.login, account.balance);
    }
    
    let symbol = "EURUSD";
    
    // Run comprehensive analysis
    analyzer.analyze_tick_performance(symbol)?;
    analyzer.analyze_rate_performance(symbol)?;
    analyzer.analyze_timeframe_scaling(symbol)?;
    
    // Generate detailed report
    analyzer.generate_bottleneck_report();
    
    Ok(())
}

fn estimate_tick_memory(ticks: &[Tick]) -> f64 {
    (ticks.len() * std::mem::size_of::<Tick>()) as f64 / (1024.0 * 1024.0)
}

fn estimate_rate_memory(rates: &[Rate]) -> f64 {
    (rates.len() * std::mem::size_of::<Rate>()) as f64 / (1024.0 * 1024.0)
}