use pyo3::{Python, types::PyAnyMethods, Bound, PyAny};
use crate::{MT5, MT5Error, MT5Result, AccountInfo};

impl MT5 {
    pub fn account_info(&self) -> MT5Result<Option<AccountInfo>> {
        Python::with_gil(|py| {
            let mt5 = self.get_mt5_module(py)?;
            let result = mt5.call_method0("account_info").map_err(MT5Error::PythonError)?;
            
            if result.is_none() {
                return Ok(None);
            }
            
            Ok(Some(self.parse_account_info(result)?))
        })
    }

    // Helper method for parsing account info
    fn parse_account_info(&self, obj: Bound<PyAny>) -> MT5Result<AccountInfo> {
        Ok(AccountInfo {
            login: obj.getattr("login").map_err(MT5Error::PythonError)?.extract().map_err(MT5Error::PythonError)?,
            trade_mode: obj.getattr("trade_mode").map_err(MT5Error::PythonError)?.extract().map_err(MT5Error::PythonError)?,
            leverage: obj.getattr("leverage").map_err(MT5Error::PythonError)?.extract().map_err(MT5Error::PythonError)?,
            limit_orders: obj.getattr("limit_orders").map_err(MT5Error::PythonError)?.extract().map_err(MT5Error::PythonError)?,
            margin_so_mode: obj.getattr("margin_so_mode").map_err(MT5Error::PythonError)?.extract().map_err(MT5Error::PythonError)?,
            trade_allowed: obj.getattr("trade_allowed").map_err(MT5Error::PythonError)?.extract().map_err(MT5Error::PythonError)?,
            trade_expert: obj.getattr("trade_expert").map_err(MT5Error::PythonError)?.extract().map_err(MT5Error::PythonError)?,
            margin_mode: obj.getattr("margin_mode").map_err(MT5Error::PythonError)?.extract().map_err(MT5Error::PythonError)?,
            currency_digits: obj.getattr("currency_digits").map_err(MT5Error::PythonError)?.extract().map_err(MT5Error::PythonError)?,
            fifo_close: obj.getattr("fifo_close").map_err(MT5Error::PythonError)?.extract().map_err(MT5Error::PythonError)?,
            balance: obj.getattr("balance").map_err(MT5Error::PythonError)?.extract().map_err(MT5Error::PythonError)?,
            credit: obj.getattr("credit").map_err(MT5Error::PythonError)?.extract().map_err(MT5Error::PythonError)?,
            profit: obj.getattr("profit").map_err(MT5Error::PythonError)?.extract().map_err(MT5Error::PythonError)?,
            equity: obj.getattr("equity").map_err(MT5Error::PythonError)?.extract().map_err(MT5Error::PythonError)?,
            margin: obj.getattr("margin").map_err(MT5Error::PythonError)?.extract().map_err(MT5Error::PythonError)?,
            margin_free: obj.getattr("margin_free").map_err(MT5Error::PythonError)?.extract().map_err(MT5Error::PythonError)?,
            margin_level: obj.getattr("margin_level").map_err(MT5Error::PythonError)?.extract().map_err(MT5Error::PythonError)?,
            margin_so_call: obj.getattr("margin_so_call").map_err(MT5Error::PythonError)?.extract().map_err(MT5Error::PythonError)?,
            margin_so_so: obj.getattr("margin_so_so").map_err(MT5Error::PythonError)?.extract().map_err(MT5Error::PythonError)?,
            margin_initial: obj.getattr("margin_initial").map_err(MT5Error::PythonError)?.extract().map_err(MT5Error::PythonError)?,
            margin_maintenance: obj.getattr("margin_maintenance").map_err(MT5Error::PythonError)?.extract().map_err(MT5Error::PythonError)?,
            assets: obj.getattr("assets").map_err(MT5Error::PythonError)?.extract().map_err(MT5Error::PythonError)?,
            liabilities: obj.getattr("liabilities").map_err(MT5Error::PythonError)?.extract().map_err(MT5Error::PythonError)?,
            commission_blocked: obj.getattr("commission_blocked").map_err(MT5Error::PythonError)?.extract().map_err(MT5Error::PythonError)?,
            name: obj.getattr("name").map_err(MT5Error::PythonError)?.extract().map_err(MT5Error::PythonError)?,
            server: obj.getattr("server").map_err(MT5Error::PythonError)?.extract().map_err(MT5Error::PythonError)?,
            currency: obj.getattr("currency").map_err(MT5Error::PythonError)?.extract().map_err(MT5Error::PythonError)?,
            company: obj.getattr("company").map_err(MT5Error::PythonError)?.extract().map_err(MT5Error::PythonError)?,
        })
    }
}