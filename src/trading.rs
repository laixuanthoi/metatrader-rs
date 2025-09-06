use pyo3::{Python, types::{PyDict, PyDictMethods, PyAnyMethods}, Bound, PyAny};
use crate::{MT5, MT5Error, MT5Result, TradeRequest, TradeResult, Position, Order};

impl MT5 {
    pub fn order_send(&self, request: &TradeRequest) -> MT5Result<TradeResult> {
        Python::with_gil(|py| {
            let mt5 = self.get_mt5_module(py)?;
            
            // Create request dictionary
            let request_dict = PyDict::new_bound(py);
            request_dict.set_item("action", request.action).map_err(MT5Error::PythonError)?;
            request_dict.set_item("magic", request.magic).map_err(MT5Error::PythonError)?;
            request_dict.set_item("order", request.order).map_err(MT5Error::PythonError)?;
            request_dict.set_item("symbol", &request.symbol).map_err(MT5Error::PythonError)?;
            request_dict.set_item("volume", request.volume).map_err(MT5Error::PythonError)?;
            request_dict.set_item("price", request.price).map_err(MT5Error::PythonError)?;
            request_dict.set_item("stoplimit", request.stoplimit).map_err(MT5Error::PythonError)?;
            request_dict.set_item("sl", request.sl).map_err(MT5Error::PythonError)?;
            request_dict.set_item("tp", request.tp).map_err(MT5Error::PythonError)?;
            request_dict.set_item("deviation", request.deviation).map_err(MT5Error::PythonError)?;
            request_dict.set_item("type", request.type_).map_err(MT5Error::PythonError)?;
            request_dict.set_item("type_filling", request.type_filling).map_err(MT5Error::PythonError)?;
            request_dict.set_item("type_time", request.type_time).map_err(MT5Error::PythonError)?;
            request_dict.set_item("expiration", request.expiration).map_err(MT5Error::PythonError)?;
            request_dict.set_item("comment", &request.comment).map_err(MT5Error::PythonError)?;
            request_dict.set_item("position", request.position).map_err(MT5Error::PythonError)?;
            request_dict.set_item("position_by", request.position_by).map_err(MT5Error::PythonError)?;
            
            let result = mt5.call_method1("order_send", (request_dict,)).map_err(MT5Error::PythonError)?;
            
            // Check if result is None
            if result.is_none() {
                return Err(MT5Error::TradingError { 
                    code: -1, 
                    description: "MT5 order_send returned None - order failed completely".to_string() 
                });
            }
            
            self.parse_trade_result(result)
        })
    }

    pub fn order_calc_margin(&self, action: i32, symbol: &str, volume: f64, price: f64) -> MT5Result<f64> {
        Python::with_gil(|py| {
            let mt5 = self.get_mt5_module(py)?;
            let result = mt5.call_method("order_calc_margin", (action, symbol, volume, price), None).map_err(MT5Error::PythonError)?;
            
            if result.is_none() {
                return Err(MT5Error::DataError { 
                    message: "Failed to calculate margin".to_string() 
                });
            }
            
            result.extract().map_err(MT5Error::PythonError)
        })
    }

    pub fn order_calc_profit(&self, action: i32, symbol: &str, volume: f64, price_open: f64, price_close: f64) -> MT5Result<f64> {
        Python::with_gil(|py| {
            let mt5 = self.get_mt5_module(py)?;
            let result = mt5.call_method("order_calc_profit", (action, symbol, volume, price_open, price_close), None).map_err(MT5Error::PythonError)?;
            
            if result.is_none() {
                return Err(MT5Error::DataError { 
                    message: "Failed to calculate profit".to_string() 
                });
            }
            
            result.extract().map_err(MT5Error::PythonError)
        })
    }

    pub fn order_check(&self, request: &TradeRequest) -> MT5Result<TradeResult> {
        Python::with_gil(|py| {
            let mt5 = self.get_mt5_module(py)?;
            
            // Create request dictionary
            let request_dict = PyDict::new_bound(py);
            request_dict.set_item("action", request.action).map_err(MT5Error::PythonError)?;
            request_dict.set_item("magic", request.magic).map_err(MT5Error::PythonError)?;
            request_dict.set_item("order", request.order).map_err(MT5Error::PythonError)?;
            request_dict.set_item("symbol", &request.symbol).map_err(MT5Error::PythonError)?;
            request_dict.set_item("volume", request.volume).map_err(MT5Error::PythonError)?;
            request_dict.set_item("price", request.price).map_err(MT5Error::PythonError)?;
            request_dict.set_item("type", request.type_).map_err(MT5Error::PythonError)?;
            
            let result = mt5.call_method1("order_check", (request_dict,)).map_err(MT5Error::PythonError)?;
            
            // Check if result is None
            if result.is_none() {
                return Err(MT5Error::TradingError { 
                    code: -1, 
                    description: "MT5 order_check returned None - check failed completely".to_string() 
                });
            }
            
            self.parse_trade_result(result)
        })
    }

    pub fn positions_total(&self) -> MT5Result<i32> {
        Python::with_gil(|py| {
            let mt5 = self.get_mt5_module(py)?;
            let result = mt5.call_method0("positions_total").map_err(MT5Error::PythonError)?;
            result.extract().map_err(MT5Error::PythonError)
        })
    }

    pub fn positions_get(&self, symbol: Option<&str>, group: Option<&str>, ticket: Option<u64>) -> MT5Result<Vec<Position>> {
        Python::with_gil(|py| {
            let mt5 = self.get_mt5_module(py)?;
            
            let result = match (symbol, group, ticket) {
                (Some(sym), None, None) => {
                    mt5.call_method1("positions_get", (sym,)).map_err(MT5Error::PythonError)?
                },
                (None, Some(grp), None) => {
                    let kwargs = PyDict::new_bound(py);
                    kwargs.set_item("group", grp).map_err(MT5Error::PythonError)?;
                    mt5.call_method("positions_get", (), Some(&kwargs)).map_err(MT5Error::PythonError)?
                },
                (None, None, Some(tkt)) => {
                    let kwargs = PyDict::new_bound(py);
                    kwargs.set_item("ticket", tkt).map_err(MT5Error::PythonError)?;
                    mt5.call_method("positions_get", (), Some(&kwargs)).map_err(MT5Error::PythonError)?
                },
                (None, None, None) => {
                    mt5.call_method0("positions_get").map_err(MT5Error::PythonError)?
                },
                _ => return Err(MT5Error::InvalidParameter { 
                    message: "Invalid parameter combination for positions_get".to_string() 
                }),
            };
            
            if result.is_none() {
                return Ok(Vec::new());
            }
            
            let positions_tuple = result.downcast::<pyo3::types::PyTuple>().map_err(|e| MT5Error::DowncastError(e.to_string()))?;
            let mut positions = Vec::new();
            
            let len = positions_tuple.len().map_err(MT5Error::PythonError)?;
            for i in 0..len {
                let pos_obj = positions_tuple.get_item(i).map_err(MT5Error::PythonError)?;
                positions.push(self.parse_position(pos_obj)?);
            }
            
            Ok(positions)
        })
    }

    pub fn orders_total(&self) -> MT5Result<i32> {
        Python::with_gil(|py| {
            let mt5 = self.get_mt5_module(py)?;
            let result = mt5.call_method0("orders_total").map_err(MT5Error::PythonError)?;
            result.extract().map_err(MT5Error::PythonError)
        })
    }

    pub fn orders_get(&self, symbol: Option<&str>, group: Option<&str>, ticket: Option<u64>) -> MT5Result<Vec<Order>> {
        Python::with_gil(|py| {
            let mt5 = self.get_mt5_module(py)?;
            
            let result = match (symbol, group, ticket) {
                (Some(sym), None, None) => {
                    mt5.call_method1("orders_get", (sym,)).map_err(MT5Error::PythonError)?
                },
                (None, Some(grp), None) => {
                    let kwargs = PyDict::new_bound(py);
                    kwargs.set_item("group", grp).map_err(MT5Error::PythonError)?;
                    mt5.call_method("orders_get", (), Some(&kwargs)).map_err(MT5Error::PythonError)?
                },
                (None, None, Some(tkt)) => {
                    let kwargs = PyDict::new_bound(py);
                    kwargs.set_item("ticket", tkt).map_err(MT5Error::PythonError)?;
                    mt5.call_method("orders_get", (), Some(&kwargs)).map_err(MT5Error::PythonError)?
                },
                (None, None, None) => {
                    mt5.call_method0("orders_get").map_err(MT5Error::PythonError)?
                },
                _ => return Err(MT5Error::InvalidParameter { 
                    message: "Invalid parameter combination for orders_get".to_string() 
                }),
            };
            
            if result.is_none() {
                return Ok(Vec::new());
            }
            
            let orders_tuple = result.downcast::<pyo3::types::PyTuple>().map_err(|e| MT5Error::DowncastError(e.to_string()))?;
            let mut orders = Vec::new();
            
            let len = orders_tuple.len().map_err(MT5Error::PythonError)?;
            for i in 0..len {
                let order_obj = orders_tuple.get_item(i).map_err(MT5Error::PythonError)?;
                orders.push(self.parse_order(order_obj)?);
            }
            
            Ok(orders)
        })
    }

    // Helper methods for parsing trading objects
    fn parse_trade_result(&self, obj: Bound<PyAny>) -> MT5Result<TradeResult> {
        // Handle both OrderSendResult and OrderCheckResult which have different attributes
        let retcode: i32 = obj.getattr("retcode").map_err(MT5Error::PythonError)?.extract().map_err(MT5Error::PythonError)?;
        
        Ok(TradeResult {
            retcode,
            deal: obj.getattr("deal").ok().and_then(|attr| attr.extract().ok()).unwrap_or(0),
            order: obj.getattr("order").ok().and_then(|attr| attr.extract().ok()).unwrap_or(0),
            volume: obj.getattr("volume").ok().and_then(|attr| attr.extract().ok()).unwrap_or(0.0),
            price: obj.getattr("price").ok().and_then(|attr| attr.extract().ok()).unwrap_or(0.0),
            bid: obj.getattr("bid").ok().and_then(|attr| attr.extract().ok()).unwrap_or(0.0),
            ask: obj.getattr("ask").ok().and_then(|attr| attr.extract().ok()).unwrap_or(0.0),
            comment: obj.getattr("comment").ok().and_then(|attr| attr.extract().ok()).unwrap_or_default(),
            request_id: obj.getattr("request_id").ok().and_then(|attr| attr.extract().ok()).unwrap_or(0),
            retcode_external: obj.getattr("retcode_external").ok().and_then(|attr| attr.extract().ok()).unwrap_or(0),
        })
    }

    fn parse_position(&self, obj: Bound<PyAny>) -> MT5Result<Position> {
        Ok(Position {
            ticket: obj.getattr("ticket").map_err(MT5Error::PythonError)?.extract().map_err(MT5Error::PythonError)?,
            time: obj.getattr("time").map_err(MT5Error::PythonError)?.extract().map_err(MT5Error::PythonError)?,
            time_msc: obj.getattr("time_msc").map_err(MT5Error::PythonError)?.extract().map_err(MT5Error::PythonError)?,
            time_update: obj.getattr("time_update").map_err(MT5Error::PythonError)?.extract().map_err(MT5Error::PythonError)?,
            time_update_msc: obj.getattr("time_update_msc").map_err(MT5Error::PythonError)?.extract().map_err(MT5Error::PythonError)?,
            type_: obj.getattr("type").map_err(MT5Error::PythonError)?.extract().map_err(MT5Error::PythonError)?,
            magic: obj.getattr("magic").map_err(MT5Error::PythonError)?.extract().map_err(MT5Error::PythonError)?,
            identifier: obj.getattr("identifier").map_err(MT5Error::PythonError)?.extract().map_err(MT5Error::PythonError)?,
            reason: obj.getattr("reason").map_err(MT5Error::PythonError)?.extract().map_err(MT5Error::PythonError)?,
            volume: obj.getattr("volume").map_err(MT5Error::PythonError)?.extract().map_err(MT5Error::PythonError)?,
            price_open: obj.getattr("price_open").map_err(MT5Error::PythonError)?.extract().map_err(MT5Error::PythonError)?,
            sl: obj.getattr("sl").map_err(MT5Error::PythonError)?.extract().map_err(MT5Error::PythonError)?,
            tp: obj.getattr("tp").map_err(MT5Error::PythonError)?.extract().map_err(MT5Error::PythonError)?,
            price_current: obj.getattr("price_current").map_err(MT5Error::PythonError)?.extract().map_err(MT5Error::PythonError)?,
            swap: obj.getattr("swap").map_err(MT5Error::PythonError)?.extract().map_err(MT5Error::PythonError)?,
            profit: obj.getattr("profit").map_err(MT5Error::PythonError)?.extract().map_err(MT5Error::PythonError)?,
            symbol: obj.getattr("symbol").map_err(MT5Error::PythonError)?.extract().map_err(MT5Error::PythonError)?,
            comment: obj.getattr("comment").map_err(MT5Error::PythonError)?.extract().map_err(MT5Error::PythonError)?,
            external_id: obj.getattr("external_id").map_err(MT5Error::PythonError)?.extract().map_err(MT5Error::PythonError)?,
        })
    }

    pub(crate) fn parse_order(&self, obj: Bound<PyAny>) -> MT5Result<Order> {
        Ok(Order {
            ticket: obj.getattr("ticket").map_err(MT5Error::PythonError)?.extract().map_err(MT5Error::PythonError)?,
            time_setup: obj.getattr("time_setup").map_err(MT5Error::PythonError)?.extract().map_err(MT5Error::PythonError)?,
            time_setup_msc: obj.getattr("time_setup_msc").map_err(MT5Error::PythonError)?.extract().map_err(MT5Error::PythonError)?,
            time_done: obj.getattr("time_done").map_err(MT5Error::PythonError)?.extract().map_err(MT5Error::PythonError)?,
            time_done_msc: obj.getattr("time_done_msc").map_err(MT5Error::PythonError)?.extract().map_err(MT5Error::PythonError)?,
            time_expiration: obj.getattr("time_expiration").map_err(MT5Error::PythonError)?.extract().map_err(MT5Error::PythonError)?,
            type_: obj.getattr("type").map_err(MT5Error::PythonError)?.extract().map_err(MT5Error::PythonError)?,
            type_time: obj.getattr("type_time").map_err(MT5Error::PythonError)?.extract().map_err(MT5Error::PythonError)?,
            type_filling: obj.getattr("type_filling").map_err(MT5Error::PythonError)?.extract().map_err(MT5Error::PythonError)?,
            state: obj.getattr("state").map_err(MT5Error::PythonError)?.extract().map_err(MT5Error::PythonError)?,
            magic: obj.getattr("magic").map_err(MT5Error::PythonError)?.extract().map_err(MT5Error::PythonError)?,
            position_id: obj.getattr("position_id").map_err(MT5Error::PythonError)?.extract().map_err(MT5Error::PythonError)?,
            position_by_id: obj.getattr("position_by_id").map_err(MT5Error::PythonError)?.extract().map_err(MT5Error::PythonError)?,
            reason: obj.getattr("reason").map_err(MT5Error::PythonError)?.extract().map_err(MT5Error::PythonError)?,
            volume_initial: obj.getattr("volume_initial").map_err(MT5Error::PythonError)?.extract().map_err(MT5Error::PythonError)?,
            volume_current: obj.getattr("volume_current").map_err(MT5Error::PythonError)?.extract().map_err(MT5Error::PythonError)?,
            price_open: obj.getattr("price_open").map_err(MT5Error::PythonError)?.extract().map_err(MT5Error::PythonError)?,
            sl: obj.getattr("sl").map_err(MT5Error::PythonError)?.extract().map_err(MT5Error::PythonError)?,
            tp: obj.getattr("tp").map_err(MT5Error::PythonError)?.extract().map_err(MT5Error::PythonError)?,
            price_current: obj.getattr("price_current").map_err(MT5Error::PythonError)?.extract().map_err(MT5Error::PythonError)?,
            price_stoplimit: obj.getattr("price_stoplimit").map_err(MT5Error::PythonError)?.extract().map_err(MT5Error::PythonError)?,
            symbol: obj.getattr("symbol").map_err(MT5Error::PythonError)?.extract().map_err(MT5Error::PythonError)?,
            comment: obj.getattr("comment").map_err(MT5Error::PythonError)?.extract().map_err(MT5Error::PythonError)?,
            external_id: obj.getattr("external_id").map_err(MT5Error::PythonError)?.extract().map_err(MT5Error::PythonError)?,
        })
    }
}