use pyo3::{Python, types::{PyDict, PyDictMethods, PyAnyMethods}, Bound, PyAny};
use chrono::{DateTime, Utc, Datelike, Timelike};
use crate::{MT5, MT5Error, MT5Result, Deal, Order};

impl MT5 {
    pub fn history_orders_total(&self, date_from: DateTime<Utc>, date_to: DateTime<Utc>) -> MT5Result<i32> {
        Python::with_gil(|py| {
            let mt5 = self.get_mt5_module(py)?;
            let datetime_module = py.import_bound("datetime").map_err(MT5Error::PythonError)?;
            
            let dt_from = datetime_module.call_method1("datetime", (
                date_from.year(),
                date_from.month(),
                date_from.day(),
                date_from.hour(),
                date_from.minute(),
                date_from.second(),
            )).map_err(MT5Error::PythonError)?;
            
            let dt_to = datetime_module.call_method1("datetime", (
                date_to.year(),
                date_to.month(),
                date_to.day(),
                date_to.hour(),
                date_to.minute(),
                date_to.second(),
            )).map_err(MT5Error::PythonError)?;
            
            let result = mt5.call_method("history_orders_total", (dt_from, dt_to), None).map_err(MT5Error::PythonError)?;
            result.extract().map_err(MT5Error::PythonError)
        })
    }

    pub fn history_orders_get(&self, date_from: DateTime<Utc>, date_to: DateTime<Utc>, group: Option<&str>, ticket: Option<u64>, position: Option<u64>) -> MT5Result<Vec<Order>> {
        Python::with_gil(|py| {
            let mt5 = self.get_mt5_module(py)?;
            let datetime_module = py.import_bound("datetime").map_err(MT5Error::PythonError)?;
            
            let dt_from = datetime_module.call_method1("datetime", (
                date_from.year(),
                date_from.month(),
                date_from.day(),
                date_from.hour(),
                date_from.minute(),
                date_from.second(),
            )).map_err(MT5Error::PythonError)?;
            
            let dt_to = datetime_module.call_method1("datetime", (
                date_to.year(),
                date_to.month(),
                date_to.day(),
                date_to.hour(),
                date_to.minute(),
                date_to.second(),
            )).map_err(MT5Error::PythonError)?;
            
            let kwargs = PyDict::new_bound(py);
            if let Some(group) = group {
                kwargs.set_item("group", group).map_err(MT5Error::PythonError)?;
            }
            if let Some(ticket) = ticket {
                kwargs.set_item("ticket", ticket).map_err(MT5Error::PythonError)?;
            }
            if let Some(position) = position {
                kwargs.set_item("position", position).map_err(MT5Error::PythonError)?;
            }
            
            let result = mt5.call_method("history_orders_get", (dt_from, dt_to), Some(&kwargs)).map_err(MT5Error::PythonError)?;
            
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

    pub fn history_deals_total(&self, date_from: DateTime<Utc>, date_to: DateTime<Utc>) -> MT5Result<i32> {
        Python::with_gil(|py| {
            let mt5 = self.get_mt5_module(py)?;
            let datetime_module = py.import_bound("datetime").map_err(MT5Error::PythonError)?;
            
            let dt_from = datetime_module.call_method1("datetime", (
                date_from.year(),
                date_from.month(),
                date_from.day(),
                date_from.hour(),
                date_from.minute(),
                date_from.second(),
            )).map_err(MT5Error::PythonError)?;
            
            let dt_to = datetime_module.call_method1("datetime", (
                date_to.year(),
                date_to.month(),
                date_to.day(),
                date_to.hour(),
                date_to.minute(),
                date_to.second(),
            )).map_err(MT5Error::PythonError)?;
            
            let result = mt5.call_method("history_deals_total", (dt_from, dt_to), None).map_err(MT5Error::PythonError)?;
            result.extract().map_err(MT5Error::PythonError)
        })
    }

    pub fn history_deals_get(&self, date_from: DateTime<Utc>, date_to: DateTime<Utc>, group: Option<&str>, ticket: Option<u64>, position: Option<u64>) -> MT5Result<Vec<Deal>> {
        Python::with_gil(|py| {
            let mt5 = self.get_mt5_module(py)?;
            let datetime_module = py.import_bound("datetime").map_err(MT5Error::PythonError)?;
            
            let dt_from = datetime_module.call_method1("datetime", (
                date_from.year(),
                date_from.month(),
                date_from.day(),
                date_from.hour(),
                date_from.minute(),
                date_from.second(),
            )).map_err(MT5Error::PythonError)?;
            
            let dt_to = datetime_module.call_method1("datetime", (
                date_to.year(),
                date_to.month(),
                date_to.day(),
                date_to.hour(),
                date_to.minute(),
                date_to.second(),
            )).map_err(MT5Error::PythonError)?;
            
            let kwargs = PyDict::new_bound(py);
            if let Some(group) = group {
                kwargs.set_item("group", group).map_err(MT5Error::PythonError)?;
            }
            if let Some(ticket) = ticket {
                kwargs.set_item("ticket", ticket).map_err(MT5Error::PythonError)?;
            }
            if let Some(position) = position {
                kwargs.set_item("position", position).map_err(MT5Error::PythonError)?;
            }
            
            let result = mt5.call_method("history_deals_get", (dt_from, dt_to), Some(&kwargs)).map_err(MT5Error::PythonError)?;
            
            if result.is_none() {
                return Ok(Vec::new());
            }
            
            let deals_tuple = result.downcast::<pyo3::types::PyTuple>().map_err(|e| MT5Error::DowncastError(e.to_string()))?;
            let mut deals = Vec::new();
            
            let len = deals_tuple.len().map_err(MT5Error::PythonError)?;
            for i in 0..len {
                let deal_obj = deals_tuple.get_item(i).map_err(MT5Error::PythonError)?;
                deals.push(self.parse_deal(deal_obj)?);
            }
            
            Ok(deals)
        })
    }

    // Helper method for parsing deals
    fn parse_deal(&self, obj: Bound<PyAny>) -> MT5Result<Deal> {
        Ok(Deal {
            ticket: obj.getattr("ticket").map_err(MT5Error::PythonError)?.extract().map_err(MT5Error::PythonError)?,
            order: obj.getattr("order").map_err(MT5Error::PythonError)?.extract().map_err(MT5Error::PythonError)?,
            time: obj.getattr("time").map_err(MT5Error::PythonError)?.extract().map_err(MT5Error::PythonError)?,
            time_msc: obj.getattr("time_msc").map_err(MT5Error::PythonError)?.extract().map_err(MT5Error::PythonError)?,
            type_: obj.getattr("type").map_err(MT5Error::PythonError)?.extract().map_err(MT5Error::PythonError)?,
            entry: obj.getattr("entry").map_err(MT5Error::PythonError)?.extract().map_err(MT5Error::PythonError)?,
            magic: obj.getattr("magic").map_err(MT5Error::PythonError)?.extract().map_err(MT5Error::PythonError)?,
            position_id: obj.getattr("position_id").map_err(MT5Error::PythonError)?.extract().map_err(MT5Error::PythonError)?,
            reason: obj.getattr("reason").map_err(MT5Error::PythonError)?.extract().map_err(MT5Error::PythonError)?,
            volume: obj.getattr("volume").map_err(MT5Error::PythonError)?.extract().map_err(MT5Error::PythonError)?,
            price: obj.getattr("price").map_err(MT5Error::PythonError)?.extract().map_err(MT5Error::PythonError)?,
            commission: obj.getattr("commission").map_err(MT5Error::PythonError)?.extract().map_err(MT5Error::PythonError)?,
            swap: obj.getattr("swap").map_err(MT5Error::PythonError)?.extract().map_err(MT5Error::PythonError)?,
            profit: obj.getattr("profit").map_err(MT5Error::PythonError)?.extract().map_err(MT5Error::PythonError)?,
            fee: obj.getattr("fee").map_err(MT5Error::PythonError)?.extract().map_err(MT5Error::PythonError)?,
            symbol: obj.getattr("symbol").map_err(MT5Error::PythonError)?.extract().map_err(MT5Error::PythonError)?,
            comment: obj.getattr("comment").map_err(MT5Error::PythonError)?.extract().map_err(MT5Error::PythonError)?,
            external_id: obj.getattr("external_id").map_err(MT5Error::PythonError)?.extract().map_err(MT5Error::PythonError)?,
        })
    }
}