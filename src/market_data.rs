use pyo3::{Python, types::{PyDict, PyDictMethods, PyAnyMethods}, Bound, PyAny};
use chrono::{DateTime, Utc, Datelike, Timelike};
use crate::{MT5, MT5Error, MT5Result, SymbolInfo, Tick, Rate, BookInfo};

impl MT5 {
    pub fn symbol_info(&self, symbol: &str) -> MT5Result<Option<SymbolInfo>> {
        Python::with_gil(|py| {
            let mt5 = self.get_mt5_module(py)?;
            let result = mt5.call_method1("symbol_info", (symbol,)).map_err(MT5Error::PythonError)?;
            
            if result.is_none() {
                return Ok(None);
            }
            
            Ok(Some(self.parse_symbol_info(result)?))
        })
    }

    pub fn symbol_info_tick(&self, symbol: &str) -> MT5Result<Option<Tick>> {
        Python::with_gil(|py| {
            let mt5 = self.get_mt5_module(py)?;
            let result = mt5.call_method1("symbol_info_tick", (symbol,)).map_err(MT5Error::PythonError)?;
            
            if result.is_none() {
                return Ok(None);
            }
            
            Ok(Some(self.parse_tick(result)?))
        })
    }

    pub fn symbol_select(&self, symbol: &str, enable: bool) -> MT5Result<bool> {
        Python::with_gil(|py| {
            let mt5 = self.get_mt5_module(py)?;
            let result = mt5.call_method1("symbol_select", (symbol, enable)).map_err(MT5Error::PythonError)?;
            result.extract().map_err(MT5Error::PythonError)
        })
    }

    pub fn symbols_total(&self) -> MT5Result<i32> {
        Python::with_gil(|py| {
            let mt5 = self.get_mt5_module(py)?;
            let result = mt5.call_method0("symbols_total").map_err(MT5Error::PythonError)?;
            result.extract().map_err(MT5Error::PythonError)
        })
    }

    pub fn symbols_get(&self, group: Option<&str>) -> MT5Result<Vec<SymbolInfo>> {
        Python::with_gil(|py| {
            let mt5 = self.get_mt5_module(py)?;
            
            let result = if let Some(group) = group {
                mt5.call_method1("symbols_get", (group,)).map_err(MT5Error::PythonError)?
            } else {
                mt5.call_method0("symbols_get").map_err(MT5Error::PythonError)?
            };
            
            if result.is_none() {
                return Ok(Vec::new());
            }
            
            let symbols_tuple = result.downcast::<pyo3::types::PyTuple>().map_err(|e| MT5Error::DowncastError(e.to_string()))?;
            let mut symbols = Vec::new();
            
            let len = symbols_tuple.len().map_err(MT5Error::PythonError)?;
            for i in 0..len {
                let symbol_obj = symbols_tuple.get_item(i).map_err(MT5Error::PythonError)?;
                symbols.push(self.parse_symbol_info(symbol_obj)?);
            }
            
            Ok(symbols)
        })
    }

    pub fn copy_rates_from(&self, symbol: &str, timeframe: i32, date_from: DateTime<Utc>, count: i32) -> MT5Result<Vec<Rate>> {
        Python::with_gil(|py| {
            let mt5 = self.get_mt5_module(py)?;
            let datetime_module = py.import_bound("datetime").map_err(MT5Error::PythonError)?;
            let pytz_module = py.import_bound("pytz").map_err(MT5Error::PythonError)?;
            
            let timezone = pytz_module.call_method1("timezone", ("Etc/UTC",)).map_err(MT5Error::PythonError)?;
            
            let kwargs = PyDict::new_bound(py);
            kwargs.set_item("tzinfo", timezone).map_err(MT5Error::PythonError)?;
            
            let dt = datetime_module.call_method("datetime", (
                date_from.year(),
                date_from.month(),
                date_from.day(),
                date_from.hour(),
                date_from.minute(),
                date_from.second(),
            ), Some(&kwargs)).map_err(MT5Error::PythonError)?;
            
            let result = mt5.call_method("copy_rates_from", (symbol, timeframe, dt, count), None).map_err(MT5Error::PythonError)?;
            
            if result.is_none() {
                return Err(MT5Error::DataError { 
                    message: format!("Failed to get rates for symbol {}", symbol) 
                });
            }
            
            self.parse_rates_array(result)
        })
    }

    pub fn copy_rates_from_pos(&self, symbol: &str, timeframe: i32, start_pos: i32, count: i32) -> MT5Result<Vec<Rate>> {
        Python::with_gil(|py| {
            let mt5 = self.get_mt5_module(py)?;
            let pytz_module = py.import_bound("pytz").map_err(MT5Error::PythonError)?;
            
            let timezone = pytz_module.call_method1("timezone", ("Etc/UTC",)).map_err(MT5Error::PythonError)?;
            let kwargs = PyDict::new_bound(py);
            kwargs.set_item("timezone", timezone).map_err(MT5Error::PythonError)?;
            
            let result = mt5.call_method("copy_rates_from_pos", (symbol, timeframe, start_pos, count), Some(&kwargs)).map_err(MT5Error::PythonError)?;
            
            if result.is_none() {
                return Err(MT5Error::DataError { 
                    message: format!("Failed to get rates for symbol {}", symbol) 
                });
            }
            
            self.parse_rates_array(result)
        })
    }

    pub fn copy_rates_range(&self, symbol: &str, timeframe: i32, date_from: DateTime<Utc>, date_to: DateTime<Utc>) -> MT5Result<Vec<Rate>> {
        Python::with_gil(|py| {
            let mt5 = self.get_mt5_module(py)?;
            let datetime_module = py.import_bound("datetime").map_err(MT5Error::PythonError)?;
            let pytz_module = py.import_bound("pytz").map_err(MT5Error::PythonError)?;
            
            let timezone = pytz_module.call_method1("timezone", ("Etc/UTC",)).map_err(MT5Error::PythonError)?;
            let kwargs = PyDict::new_bound(py);
            kwargs.set_item("tzinfo", timezone).map_err(MT5Error::PythonError)?;
            
            let dt_from = datetime_module.call_method("datetime", (
                date_from.year(),
                date_from.month(),
                date_from.day(),
                date_from.hour(),
                date_from.minute(),
                date_from.second(),
            ), Some(&kwargs)).map_err(MT5Error::PythonError)?;
            
            let dt_to = datetime_module.call_method("datetime", (
                date_to.year(),
                date_to.month(),
                date_to.day(),
                date_to.hour(),
                date_to.minute(),
                date_to.second(),
            ), Some(&kwargs)).map_err(MT5Error::PythonError)?;
            
            let result = mt5.call_method("copy_rates_range", (symbol, timeframe, dt_from, dt_to), None).map_err(MT5Error::PythonError)?;
            
            if result.is_none() {
                return Err(MT5Error::DataError { 
                    message: format!("Failed to get rates for symbol {}", symbol) 
                });
            }
            
            self.parse_rates_array(result)
        })
    }

    pub fn copy_ticks_from(&self, symbol: &str, date_from: DateTime<Utc>, count: i32, flags: u32) -> MT5Result<Vec<Tick>> {
        Python::with_gil(|py| {
            let mt5 = self.get_mt5_module(py)?;
            let datetime_module = py.import_bound("datetime").map_err(MT5Error::PythonError)?;
            let pytz_module = py.import_bound("pytz").map_err(MT5Error::PythonError)?;
            
            let timezone = pytz_module.call_method1("timezone", ("Etc/UTC",)).map_err(MT5Error::PythonError)?;
            let kwargs = PyDict::new_bound(py);
            kwargs.set_item("tzinfo", timezone).map_err(MT5Error::PythonError)?;
            
            let dt = datetime_module.call_method("datetime", (
                date_from.year(),
                date_from.month(),
                date_from.day(),
                date_from.hour(),
                date_from.minute(),
                date_from.second(),
            ), Some(&kwargs)).map_err(MT5Error::PythonError)?;
            
            let result = mt5.call_method("copy_ticks_from", (symbol, dt, count, flags), None).map_err(MT5Error::PythonError)?;
            
            if result.is_none() {
                return Err(MT5Error::DataError { 
                    message: format!("Failed to get ticks for symbol {}", symbol) 
                });
            }
            
            self.parse_ticks_array(result)
        })
    }

    pub fn copy_ticks_range(&self, symbol: &str, date_from: DateTime<Utc>, date_to: DateTime<Utc>, flags: u32) -> MT5Result<Vec<Tick>> {
        Python::with_gil(|py| {
            let mt5 = self.get_mt5_module(py)?;
            let datetime_module = py.import_bound("datetime").map_err(MT5Error::PythonError)?;
            let pytz_module = py.import_bound("pytz").map_err(MT5Error::PythonError)?;
            
            let timezone = pytz_module.call_method1("timezone", ("Etc/UTC",)).map_err(MT5Error::PythonError)?;
            let kwargs = PyDict::new_bound(py);
            kwargs.set_item("tzinfo", timezone).map_err(MT5Error::PythonError)?;
            
            let dt_from = datetime_module.call_method("datetime", (
                date_from.year(),
                date_from.month(),
                date_from.day(),
                date_from.hour(),
                date_from.minute(),
                date_from.second(),
            ), Some(&kwargs)).map_err(MT5Error::PythonError)?;
            
            let dt_to = datetime_module.call_method("datetime", (
                date_to.year(),
                date_to.month(),
                date_to.day(),
                date_to.hour(),
                date_to.minute(),
                date_to.second(),
            ), Some(&kwargs)).map_err(MT5Error::PythonError)?;
            
            let result = mt5.call_method("copy_ticks_range", (symbol, dt_from, dt_to, flags), None).map_err(MT5Error::PythonError)?;
            
            if result.is_none() {
                return Err(MT5Error::DataError { 
                    message: format!("Failed to get ticks for symbol {}", symbol) 
                });
            }
            
            self.parse_ticks_array(result)
        })
    }

    pub fn market_book_add(&self, symbol: &str) -> MT5Result<bool> {
        Python::with_gil(|py| {
            let mt5 = self.get_mt5_module(py)?;
            let result = mt5.call_method1("market_book_add", (symbol,)).map_err(MT5Error::PythonError)?;
            result.extract().map_err(MT5Error::PythonError)
        })
    }

    pub fn market_book_get(&self, symbol: &str) -> MT5Result<Vec<BookInfo>> {
        Python::with_gil(|py| {
            let mt5 = self.get_mt5_module(py)?;
            let result = mt5.call_method1("market_book_get", (symbol,)).map_err(MT5Error::PythonError)?;
            
            if result.is_none() {
                return Ok(Vec::new());
            }
            
            let book_tuple = result.downcast::<pyo3::types::PyTuple>().map_err(|e| MT5Error::DowncastError(e.to_string()))?;
            let mut book_infos = Vec::new();
            
            let len = book_tuple.len().map_err(MT5Error::PythonError)?;
            for i in 0..len {
                let book_obj = book_tuple.get_item(i).map_err(MT5Error::PythonError)?;
                book_infos.push(self.parse_book_info(book_obj)?);
            }
            
            Ok(book_infos)
        })
    }

    pub fn market_book_release(&self, symbol: &str) -> MT5Result<bool> {
        Python::with_gil(|py| {
            let mt5 = self.get_mt5_module(py)?;
            let result = mt5.call_method1("market_book_release", (symbol,)).map_err(MT5Error::PythonError)?;
            result.extract().map_err(MT5Error::PythonError)
        })
    }

    // Helper methods for parsing Python objects
    fn parse_symbol_info(&self, obj: Bound<PyAny>) -> MT5Result<SymbolInfo> {
        Ok(SymbolInfo {
            custom: obj.getattr("custom").map_err(MT5Error::PythonError)?.extract().map_err(MT5Error::PythonError)?,
            chart_mode: obj.getattr("chart_mode").map_err(MT5Error::PythonError)?.extract().map_err(MT5Error::PythonError)?,
            select: obj.getattr("select").map_err(MT5Error::PythonError)?.extract().map_err(MT5Error::PythonError)?,
            visible: obj.getattr("visible").map_err(MT5Error::PythonError)?.extract().map_err(MT5Error::PythonError)?,
            session_deals: obj.getattr("session_deals").map_err(MT5Error::PythonError)?.extract().map_err(MT5Error::PythonError)?,
            session_buy_orders: obj.getattr("session_buy_orders").map_err(MT5Error::PythonError)?.extract().map_err(MT5Error::PythonError)?,
            session_sell_orders: obj.getattr("session_sell_orders").map_err(MT5Error::PythonError)?.extract().map_err(MT5Error::PythonError)?,
            volume: obj.getattr("volume").map_err(MT5Error::PythonError)?.extract().map_err(MT5Error::PythonError)?,
            volumehigh: obj.getattr("volumehigh").map_err(MT5Error::PythonError)?.extract().map_err(MT5Error::PythonError)?,
            volumelow: obj.getattr("volumelow").map_err(MT5Error::PythonError)?.extract().map_err(MT5Error::PythonError)?,
            time: obj.getattr("time").map_err(MT5Error::PythonError)?.extract().map_err(MT5Error::PythonError)?,
            digits: obj.getattr("digits").map_err(MT5Error::PythonError)?.extract().map_err(MT5Error::PythonError)?,
            spread: obj.getattr("spread").map_err(MT5Error::PythonError)?.extract().map_err(MT5Error::PythonError)?,
            spread_float: obj.getattr("spread_float").map_err(MT5Error::PythonError)?.extract().map_err(MT5Error::PythonError)?,
            ticks_bookdepth: obj.getattr("ticks_bookdepth").map_err(MT5Error::PythonError)?.extract().map_err(MT5Error::PythonError)?,
            trade_calc_mode: obj.getattr("trade_calc_mode").map_err(MT5Error::PythonError)?.extract().map_err(MT5Error::PythonError)?,
            trade_mode: obj.getattr("trade_mode").map_err(MT5Error::PythonError)?.extract().map_err(MT5Error::PythonError)?,
            start_time: obj.getattr("start_time").map_err(MT5Error::PythonError)?.extract().map_err(MT5Error::PythonError)?,
            expiration_time: obj.getattr("expiration_time").map_err(MT5Error::PythonError)?.extract().map_err(MT5Error::PythonError)?,
            trade_stops_level: obj.getattr("trade_stops_level").map_err(MT5Error::PythonError)?.extract().map_err(MT5Error::PythonError)?,
            trade_freeze_level: obj.getattr("trade_freeze_level").map_err(MT5Error::PythonError)?.extract().map_err(MT5Error::PythonError)?,
            trade_exemode: obj.getattr("trade_exemode").map_err(MT5Error::PythonError)?.extract().map_err(MT5Error::PythonError)?,
            swap_mode: obj.getattr("swap_mode").map_err(MT5Error::PythonError)?.extract().map_err(MT5Error::PythonError)?,
            swap_rollover3days: obj.getattr("swap_rollover3days").map_err(MT5Error::PythonError)?.extract().map_err(MT5Error::PythonError)?,
            margin_hedged_use_leg: obj.getattr("margin_hedged_use_leg").map_err(MT5Error::PythonError)?.extract().map_err(MT5Error::PythonError)?,
            expiration_mode: obj.getattr("expiration_mode").map_err(MT5Error::PythonError)?.extract().map_err(MT5Error::PythonError)?,
            filling_mode: obj.getattr("filling_mode").map_err(MT5Error::PythonError)?.extract().map_err(MT5Error::PythonError)?,
            order_mode: obj.getattr("order_mode").map_err(MT5Error::PythonError)?.extract().map_err(MT5Error::PythonError)?,
            order_gtc_mode: obj.getattr("order_gtc_mode").map_err(MT5Error::PythonError)?.extract().map_err(MT5Error::PythonError)?,
            option_mode: obj.getattr("option_mode").map_err(MT5Error::PythonError)?.extract().map_err(MT5Error::PythonError)?,
            option_right: obj.getattr("option_right").map_err(MT5Error::PythonError)?.extract().map_err(MT5Error::PythonError)?,
            bid: obj.getattr("bid").map_err(MT5Error::PythonError)?.extract().map_err(MT5Error::PythonError)?,
            bidhigh: obj.getattr("bidhigh").map_err(MT5Error::PythonError)?.extract().map_err(MT5Error::PythonError)?,
            bidlow: obj.getattr("bidlow").map_err(MT5Error::PythonError)?.extract().map_err(MT5Error::PythonError)?,
            ask: obj.getattr("ask").map_err(MT5Error::PythonError)?.extract().map_err(MT5Error::PythonError)?,
            askhigh: obj.getattr("askhigh").map_err(MT5Error::PythonError)?.extract().map_err(MT5Error::PythonError)?,
            asklow: obj.getattr("asklow").map_err(MT5Error::PythonError)?.extract().map_err(MT5Error::PythonError)?,
            last: obj.getattr("last").map_err(MT5Error::PythonError)?.extract().map_err(MT5Error::PythonError)?,
            lasthigh: obj.getattr("lasthigh").map_err(MT5Error::PythonError)?.extract().map_err(MT5Error::PythonError)?,
            lastlow: obj.getattr("lastlow").map_err(MT5Error::PythonError)?.extract().map_err(MT5Error::PythonError)?,
            volume_real: obj.getattr("volume_real").map_err(MT5Error::PythonError)?.extract().map_err(MT5Error::PythonError)?,
            volumehigh_real: obj.getattr("volumehigh_real").map_err(MT5Error::PythonError)?.extract().map_err(MT5Error::PythonError)?,
            volumelow_real: obj.getattr("volumelow_real").map_err(MT5Error::PythonError)?.extract().map_err(MT5Error::PythonError)?,
            option_strike: obj.getattr("option_strike").map_err(MT5Error::PythonError)?.extract().map_err(MT5Error::PythonError)?,
            point: obj.getattr("point").map_err(MT5Error::PythonError)?.extract().map_err(MT5Error::PythonError)?,
            trade_tick_value: obj.getattr("trade_tick_value").map_err(MT5Error::PythonError)?.extract().map_err(MT5Error::PythonError)?,
            trade_tick_value_profit: obj.getattr("trade_tick_value_profit").map_err(MT5Error::PythonError)?.extract().map_err(MT5Error::PythonError)?,
            trade_tick_value_loss: obj.getattr("trade_tick_value_loss").map_err(MT5Error::PythonError)?.extract().map_err(MT5Error::PythonError)?,
            trade_tick_size: obj.getattr("trade_tick_size").map_err(MT5Error::PythonError)?.extract().map_err(MT5Error::PythonError)?,
            trade_contract_size: obj.getattr("trade_contract_size").map_err(MT5Error::PythonError)?.extract().map_err(MT5Error::PythonError)?,
            trade_accrued_interest: obj.getattr("trade_accrued_interest").map_err(MT5Error::PythonError)?.extract().map_err(MT5Error::PythonError)?,
            trade_face_value: obj.getattr("trade_face_value").map_err(MT5Error::PythonError)?.extract().map_err(MT5Error::PythonError)?,
            trade_liquidity_rate: obj.getattr("trade_liquidity_rate").map_err(MT5Error::PythonError)?.extract().map_err(MT5Error::PythonError)?,
            volume_min: obj.getattr("volume_min").map_err(MT5Error::PythonError)?.extract().map_err(MT5Error::PythonError)?,
            volume_max: obj.getattr("volume_max").map_err(MT5Error::PythonError)?.extract().map_err(MT5Error::PythonError)?,
            volume_step: obj.getattr("volume_step").map_err(MT5Error::PythonError)?.extract().map_err(MT5Error::PythonError)?,
            volume_limit: obj.getattr("volume_limit").map_err(MT5Error::PythonError)?.extract().map_err(MT5Error::PythonError)?,
            swap_long: obj.getattr("swap_long").map_err(MT5Error::PythonError)?.extract().map_err(MT5Error::PythonError)?,
            swap_short: obj.getattr("swap_short").map_err(MT5Error::PythonError)?.extract().map_err(MT5Error::PythonError)?,
            margin_initial: obj.getattr("margin_initial").map_err(MT5Error::PythonError)?.extract().map_err(MT5Error::PythonError)?,
            margin_maintenance: obj.getattr("margin_maintenance").map_err(MT5Error::PythonError)?.extract().map_err(MT5Error::PythonError)?,
            session_volume: obj.getattr("session_volume").map_err(MT5Error::PythonError)?.extract().map_err(MT5Error::PythonError)?,
            session_turnover: obj.getattr("session_turnover").map_err(MT5Error::PythonError)?.extract().map_err(MT5Error::PythonError)?,
            session_interest: obj.getattr("session_interest").map_err(MT5Error::PythonError)?.extract().map_err(MT5Error::PythonError)?,
            session_buy_orders_volume: obj.getattr("session_buy_orders_volume").map_err(MT5Error::PythonError)?.extract().map_err(MT5Error::PythonError)?,
            session_sell_orders_volume: obj.getattr("session_sell_orders_volume").map_err(MT5Error::PythonError)?.extract().map_err(MT5Error::PythonError)?,
            session_open: obj.getattr("session_open").map_err(MT5Error::PythonError)?.extract().map_err(MT5Error::PythonError)?,
            session_close: obj.getattr("session_close").map_err(MT5Error::PythonError)?.extract().map_err(MT5Error::PythonError)?,
            session_aw: obj.getattr("session_aw").map_err(MT5Error::PythonError)?.extract().map_err(MT5Error::PythonError)?,
            session_price_settlement: obj.getattr("session_price_settlement").map_err(MT5Error::PythonError)?.extract().map_err(MT5Error::PythonError)?,
            session_price_limit_min: obj.getattr("session_price_limit_min").map_err(MT5Error::PythonError)?.extract().map_err(MT5Error::PythonError)?,
            session_price_limit_max: obj.getattr("session_price_limit_max").map_err(MT5Error::PythonError)?.extract().map_err(MT5Error::PythonError)?,
            margin_hedged: obj.getattr("margin_hedged").map_err(MT5Error::PythonError)?.extract().map_err(MT5Error::PythonError)?,
            price_change: obj.getattr("price_change").map_err(MT5Error::PythonError)?.extract().map_err(MT5Error::PythonError)?,
            price_volatility: obj.getattr("price_volatility").map_err(MT5Error::PythonError)?.extract().map_err(MT5Error::PythonError)?,
            price_theoretical: obj.getattr("price_theoretical").map_err(MT5Error::PythonError)?.extract().map_err(MT5Error::PythonError)?,
            price_greeks_delta: obj.getattr("price_greeks_delta").map_err(MT5Error::PythonError)?.extract().map_err(MT5Error::PythonError)?,
            price_greeks_theta: obj.getattr("price_greeks_theta").map_err(MT5Error::PythonError)?.extract().map_err(MT5Error::PythonError)?,
            price_greeks_gamma: obj.getattr("price_greeks_gamma").map_err(MT5Error::PythonError)?.extract().map_err(MT5Error::PythonError)?,
            price_greeks_vega: obj.getattr("price_greeks_vega").map_err(MT5Error::PythonError)?.extract().map_err(MT5Error::PythonError)?,
            price_greeks_rho: obj.getattr("price_greeks_rho").map_err(MT5Error::PythonError)?.extract().map_err(MT5Error::PythonError)?,
            price_greeks_omega: obj.getattr("price_greeks_omega").map_err(MT5Error::PythonError)?.extract().map_err(MT5Error::PythonError)?,
            price_sensitivity: obj.getattr("price_sensitivity").map_err(MT5Error::PythonError)?.extract().map_err(MT5Error::PythonError)?,
            basis: obj.getattr("basis").map_err(MT5Error::PythonError)?.extract().map_err(MT5Error::PythonError)?,
            category: obj.getattr("category").map_err(MT5Error::PythonError)?.extract().map_err(MT5Error::PythonError)?,
            currency_base: obj.getattr("currency_base").map_err(MT5Error::PythonError)?.extract().map_err(MT5Error::PythonError)?,
            currency_profit: obj.getattr("currency_profit").map_err(MT5Error::PythonError)?.extract().map_err(MT5Error::PythonError)?,
            currency_margin: obj.getattr("currency_margin").map_err(MT5Error::PythonError)?.extract().map_err(MT5Error::PythonError)?,
            bank: obj.getattr("bank").map_err(MT5Error::PythonError)?.extract().map_err(MT5Error::PythonError)?,
            description: obj.getattr("description").map_err(MT5Error::PythonError)?.extract().map_err(MT5Error::PythonError)?,
            exchange: obj.getattr("exchange").map_err(MT5Error::PythonError)?.extract().map_err(MT5Error::PythonError)?,
            formula: obj.getattr("formula").map_err(MT5Error::PythonError)?.extract().map_err(MT5Error::PythonError)?,
            isin: obj.getattr("isin").map_err(MT5Error::PythonError)?.extract().map_err(MT5Error::PythonError)?,
            name: obj.getattr("name").map_err(MT5Error::PythonError)?.extract().map_err(MT5Error::PythonError)?,
            page: obj.getattr("page").map_err(MT5Error::PythonError)?.extract().map_err(MT5Error::PythonError)?,
            path: obj.getattr("path").map_err(MT5Error::PythonError)?.extract().map_err(MT5Error::PythonError)?,
        })
    }

    fn parse_tick(&self, obj: Bound<PyAny>) -> MT5Result<Tick> {
        Ok(Tick {
            time: obj.getattr("time").map_err(MT5Error::PythonError)?.extract().map_err(MT5Error::PythonError)?,
            time_msc: obj.getattr("time_msc").map_err(MT5Error::PythonError)?.extract().map_err(MT5Error::PythonError)?,
            bid: obj.getattr("bid").map_err(MT5Error::PythonError)?.extract().map_err(MT5Error::PythonError)?,
            ask: obj.getattr("ask").map_err(MT5Error::PythonError)?.extract().map_err(MT5Error::PythonError)?,
            last: obj.getattr("last").map_err(MT5Error::PythonError)?.extract().map_err(MT5Error::PythonError)?,
            volume: obj.getattr("volume").map_err(MT5Error::PythonError)?.extract().map_err(MT5Error::PythonError)?,
            flags: obj.getattr("flags").map_err(MT5Error::PythonError)?.extract().map_err(MT5Error::PythonError)?,
            volume_real: obj.getattr("volume_real").map_err(MT5Error::PythonError)?.extract().map_err(MT5Error::PythonError)?,
        })
    }

    fn parse_book_info(&self, obj: Bound<PyAny>) -> MT5Result<BookInfo> {
        Ok(BookInfo {
            type_: obj.getattr("type").map_err(MT5Error::PythonError)?.extract().map_err(MT5Error::PythonError)?,
            price: obj.getattr("price").map_err(MT5Error::PythonError)?.extract().map_err(MT5Error::PythonError)?,
            volume: obj.getattr("volume").map_err(MT5Error::PythonError)?.extract().map_err(MT5Error::PythonError)?,
            volume_real: obj.getattr("volume_real").map_err(MT5Error::PythonError)?.extract().map_err(MT5Error::PythonError)?,
        })
    }

    fn parse_rates_array(&self, obj: Bound<PyAny>) -> MT5Result<Vec<Rate>> {
        // MT5 returns numpy arrays, let's check if it's empty first
        Python::with_gil(|py| {
            let numpy = py.import_bound("numpy").map_err(MT5Error::PythonError)?;
            
            // Check if it's a numpy array
            if obj.hasattr("dtype").map_err(MT5Error::PythonError)? {
                // Get array length
                let len_obj = obj.getattr("size").map_err(MT5Error::PythonError)?;
                let len: usize = len_obj.extract().map_err(MT5Error::PythonError)?;
                
                if len == 0 {
                    return Ok(Vec::new());
                }
                
                // Convert to list of records
                let to_records = obj.call_method0("tolist").map_err(MT5Error::PythonError)?;
                
                if let Ok(list) = to_records.downcast::<pyo3::types::PyList>() {
                    let mut rates = Vec::new();
                    let list_len = list.len().map_err(MT5Error::PythonError)?;
                    
                    for i in 0..list_len {
                        let row = list.get_item(i).map_err(MT5Error::PythonError)?;
                        
                        // MT5 rate array structure: [time, open, high, low, close, tick_volume, spread, real_volume]
                        if let Ok(tuple) = row.downcast::<pyo3::types::PyTuple>() {
                            let tuple_len = tuple.len().map_err(MT5Error::PythonError)?;
                            if tuple_len >= 8 {
                                let rate = Rate {
                                    time: {
                                        let time_val: f64 = tuple.get_item(0).map_err(MT5Error::PythonError)?.extract().map_err(MT5Error::PythonError)?;
                                        time_val as i64
                                    },
                                    open: tuple.get_item(1).map_err(MT5Error::PythonError)?.extract().map_err(MT5Error::PythonError)?,
                                    high: tuple.get_item(2).map_err(MT5Error::PythonError)?.extract().map_err(MT5Error::PythonError)?,
                                    low: tuple.get_item(3).map_err(MT5Error::PythonError)?.extract().map_err(MT5Error::PythonError)?,
                                    close: tuple.get_item(4).map_err(MT5Error::PythonError)?.extract().map_err(MT5Error::PythonError)?,
                                    tick_volume: {
                                        let vol_val: f64 = tuple.get_item(5).map_err(MT5Error::PythonError)?.extract().map_err(MT5Error::PythonError)?;
                                        vol_val as u64
                                    },
                                    spread: {
                                        let spread_val: f64 = tuple.get_item(6).map_err(MT5Error::PythonError)?.extract().map_err(MT5Error::PythonError)?;
                                        spread_val as i32
                                    },
                                    real_volume: {
                                        let real_vol: f64 = tuple.get_item(7).map_err(MT5Error::PythonError)?.extract().map_err(MT5Error::PythonError)?;
                                        real_vol as u64
                                    },
                                };
                                rates.push(rate);
                            }
                        }
                    }
                    return Ok(rates);
                }
            }
            
            // Fallback to original parsing
            Ok(Vec::new())
        })
    }

    fn parse_ticks_array(&self, obj: Bound<PyAny>) -> MT5Result<Vec<Tick>> {
        // MT5 returns numpy arrays, let's check if it's empty first
        Python::with_gil(|py| {
            let numpy = py.import_bound("numpy").map_err(MT5Error::PythonError)?;
            
            // Check if it's a numpy array
            if obj.hasattr("dtype").map_err(MT5Error::PythonError)? {
                // Get array length
                let len_obj = obj.getattr("size").map_err(MT5Error::PythonError)?;
                let len: usize = len_obj.extract().map_err(MT5Error::PythonError)?;
                
                if len == 0 {
                    return Ok(Vec::new());
                }
                
                // Convert to list of records
                let to_records = obj.call_method0("tolist").map_err(MT5Error::PythonError)?;
                
                if let Ok(list) = to_records.downcast::<pyo3::types::PyList>() {
                    let mut ticks = Vec::new();
                    let list_len = list.len().map_err(MT5Error::PythonError)?;
                    
                    for i in 0..list_len {
                        let row = list.get_item(i).map_err(MT5Error::PythonError)?;
                        
                        // MT5 tick array structure: [time, bid, ask, last, volume, time_msc, flags, volume_real]
                        if let Ok(tuple) = row.downcast::<pyo3::types::PyTuple>() {
                            let tuple_len = tuple.len().map_err(MT5Error::PythonError)?;
                            if tuple_len >= 8 {
                                let tick = Tick {
                                    time: {
                                        let time_val: f64 = tuple.get_item(0).map_err(MT5Error::PythonError)?.extract().map_err(MT5Error::PythonError)?;
                                        time_val as i64
                                    },
                                    bid: tuple.get_item(1).map_err(MT5Error::PythonError)?.extract().map_err(MT5Error::PythonError)?,
                                    ask: tuple.get_item(2).map_err(MT5Error::PythonError)?.extract().map_err(MT5Error::PythonError)?,
                                    last: tuple.get_item(3).map_err(MT5Error::PythonError)?.extract().map_err(MT5Error::PythonError)?,
                                    volume: tuple.get_item(4).map_err(MT5Error::PythonError)?.extract().map_err(MT5Error::PythonError)?,
                                    time_msc: {
                                        let time_msc_val: f64 = tuple.get_item(5).map_err(MT5Error::PythonError)?.extract().map_err(MT5Error::PythonError)?;
                                        time_msc_val as i64
                                    },
                                    flags: {
                                        let flags_val: f64 = tuple.get_item(6).map_err(MT5Error::PythonError)?.extract().map_err(MT5Error::PythonError)?;
                                        flags_val as u32
                                    },
                                    volume_real: tuple.get_item(7).map_err(MT5Error::PythonError)?.extract().map_err(MT5Error::PythonError)?,
                                };
                                ticks.push(tick);
                            }
                        }
                    }
                    return Ok(ticks);
                }
            }
            
            // Fallback to original parsing
            Ok(Vec::new())
        })
    }

    fn parse_rate(&self, obj: Bound<PyAny>) -> MT5Result<Rate> {
        Ok(Rate {
            time: obj.getattr("time").map_err(MT5Error::PythonError)?.extract().map_err(MT5Error::PythonError)?,
            open: obj.getattr("open").map_err(MT5Error::PythonError)?.extract().map_err(MT5Error::PythonError)?,
            high: obj.getattr("high").map_err(MT5Error::PythonError)?.extract().map_err(MT5Error::PythonError)?,
            low: obj.getattr("low").map_err(MT5Error::PythonError)?.extract().map_err(MT5Error::PythonError)?,
            close: obj.getattr("close").map_err(MT5Error::PythonError)?.extract().map_err(MT5Error::PythonError)?,
            tick_volume: obj.getattr("tick_volume").map_err(MT5Error::PythonError)?.extract().map_err(MT5Error::PythonError)?,
            spread: obj.getattr("spread").map_err(MT5Error::PythonError)?.extract().map_err(MT5Error::PythonError)?,
            real_volume: obj.getattr("real_volume").map_err(MT5Error::PythonError)?.extract().map_err(MT5Error::PythonError)?,
        })
    }
}