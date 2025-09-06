use pyo3::{Python, types::PyAnyMethods, Bound, PyAny};
use crate::{MT5, MT5Error, MT5Result, TerminalInfo};

impl MT5 {
    pub fn terminal_info(&self) -> MT5Result<Option<TerminalInfo>> {
        Python::with_gil(|py| {
            let mt5 = self.get_mt5_module(py)?;
            let result = mt5.call_method0("terminal_info").map_err(MT5Error::PythonError)?;
            
            if result.is_none() {
                return Ok(None);
            }
            
            Ok(Some(self.parse_terminal_info(result)?))
        })
    }

    // Helper method for parsing terminal info
    fn parse_terminal_info(&self, obj: Bound<PyAny>) -> MT5Result<TerminalInfo> {
        Ok(TerminalInfo {
            community_account: obj.getattr("community_account").map_err(MT5Error::PythonError)?.extract().map_err(MT5Error::PythonError)?,
            community_connection: obj.getattr("community_connection").map_err(MT5Error::PythonError)?.extract().map_err(MT5Error::PythonError)?,
            connected: obj.getattr("connected").map_err(MT5Error::PythonError)?.extract().map_err(MT5Error::PythonError)?,
            dlls_allowed: obj.getattr("dlls_allowed").map_err(MT5Error::PythonError)?.extract().map_err(MT5Error::PythonError)?,
            trade_allowed: obj.getattr("trade_allowed").map_err(MT5Error::PythonError)?.extract().map_err(MT5Error::PythonError)?,
            tradeapi_disabled: obj.getattr("tradeapi_disabled").map_err(MT5Error::PythonError)?.extract().map_err(MT5Error::PythonError)?,
            email_enabled: obj.getattr("email_enabled").map_err(MT5Error::PythonError)?.extract().map_err(MT5Error::PythonError)?,
            ftp_enabled: obj.getattr("ftp_enabled").map_err(MT5Error::PythonError)?.extract().map_err(MT5Error::PythonError)?,
            notifications_enabled: obj.getattr("notifications_enabled").map_err(MT5Error::PythonError)?.extract().map_err(MT5Error::PythonError)?,
            mqid: obj.getattr("mqid").map_err(MT5Error::PythonError)?.extract().map_err(MT5Error::PythonError)?,
            build: obj.getattr("build").map_err(MT5Error::PythonError)?.extract().map_err(MT5Error::PythonError)?,
            maxbars: obj.getattr("maxbars").map_err(MT5Error::PythonError)?.extract().map_err(MT5Error::PythonError)?,
            codepage: obj.getattr("codepage").map_err(MT5Error::PythonError)?.extract().map_err(MT5Error::PythonError)?,
            ping_last: obj.getattr("ping_last").map_err(MT5Error::PythonError)?.extract().map_err(MT5Error::PythonError)?,
            community_balance: obj.getattr("community_balance").map_err(MT5Error::PythonError)?.extract().map_err(MT5Error::PythonError)?,
            retransmission: obj.getattr("retransmission").map_err(MT5Error::PythonError)?.extract().map_err(MT5Error::PythonError)?,
            company: obj.getattr("company").map_err(MT5Error::PythonError)?.extract().map_err(MT5Error::PythonError)?,
            name: obj.getattr("name").map_err(MT5Error::PythonError)?.extract().map_err(MT5Error::PythonError)?,
            language: obj.getattr("language").map_err(MT5Error::PythonError)?.extract().map_err(MT5Error::PythonError)?,
            path: obj.getattr("path").map_err(MT5Error::PythonError)?.extract().map_err(MT5Error::PythonError)?,
            data_path: obj.getattr("data_path").map_err(MT5Error::PythonError)?.extract().map_err(MT5Error::PythonError)?,
            commondata_path: obj.getattr("commondata_path").map_err(MT5Error::PythonError)?.extract().map_err(MT5Error::PythonError)?,
        })
    }
}