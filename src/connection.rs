use pyo3::{Python, types::{PyDict, PyDictMethods, PyAnyMethods}};
use crate::{MT5Error, MT5Result, LastError};

pub struct MT5 {
    initialized: bool,
}

impl MT5 {
    pub fn new() -> Self {
        Self { initialized: false }
    }

    pub fn initialize(&mut self, login: Option<i64>, password: Option<&str>, server: Option<&str>, timeout: Option<u32>, portable: Option<bool>) -> MT5Result<bool> {
        Python::with_gil(|py| {
            let mt5 = py.import_bound("MetaTrader5").map_err(MT5Error::PythonError)?;
            
            let result = if let (Some(login), Some(password), Some(server)) = (login, password, server) {
                let kwargs = PyDict::new_bound(py);
                kwargs.set_item("login", login).map_err(MT5Error::PythonError)?;
                kwargs.set_item("password", password).map_err(MT5Error::PythonError)?;
                kwargs.set_item("server", server).map_err(MT5Error::PythonError)?;
                
                if let Some(timeout) = timeout {
                    kwargs.set_item("timeout", timeout).map_err(MT5Error::PythonError)?;
                }
                if let Some(portable) = portable {
                    kwargs.set_item("portable", portable).map_err(MT5Error::PythonError)?;
                }
                
                mt5.call_method("initialize", (), Some(&kwargs)).map_err(MT5Error::PythonError)?
            } else {
                mt5.call_method0("initialize").map_err(MT5Error::PythonError)?
            };
            
            let success: bool = result.extract().map_err(MT5Error::PythonError)?;
            self.initialized = success;
            
            if !success {
                let error = self.last_error_internal(py)?;
                return Err(MT5Error::ConnectionError { 
                    message: format!("MT5 initialization failed: {} - {}", error.code, error.description)
                });
            }
            
            Ok(success)
        })
    }

    pub fn shutdown(&mut self) -> MT5Result<()> {
        if self.initialized {
            Python::with_gil(|py| {
                let mt5 = py.import_bound("MetaTrader5").map_err(MT5Error::PythonError)?;
                mt5.call_method0("shutdown").map_err(MT5Error::PythonError)?;
                self.initialized = false;
                Ok(())
            })
        } else {
            Ok(())
        }
    }

    pub fn is_initialized(&self) -> bool {
        self.initialized
    }

    pub fn version(&self) -> MT5Result<(i32, i32, String)> {
        Python::with_gil(|py| {
            let mt5 = py.import_bound("MetaTrader5").map_err(MT5Error::PythonError)?;
            let version = mt5.call_method0("version").map_err(MT5Error::PythonError)?;
            
            if version.is_none() {
                return Ok((0, 0, "Unknown".to_string()));
            }
            
            let version_tuple = version.downcast::<pyo3::types::PyTuple>().map_err(|e| MT5Error::DowncastError(e.to_string()))?;
            let major: i32 = version_tuple.get_item(0).map_err(MT5Error::PythonError)?.extract().map_err(MT5Error::PythonError)?;
            let minor: i32 = version_tuple.get_item(1).map_err(MT5Error::PythonError)?.extract().map_err(MT5Error::PythonError)?;
            let build: String = version_tuple.get_item(2).map_err(MT5Error::PythonError)?.extract().map_err(MT5Error::PythonError)?;
            
            Ok((major, minor, build))
        })
    }

    pub fn last_error(&self) -> MT5Result<LastError> {
        Python::with_gil(|py| {
            self.last_error_internal(py)
        })
    }

    fn last_error_internal(&self, py: Python) -> MT5Result<LastError> {
        let mt5 = py.import_bound("MetaTrader5").map_err(MT5Error::PythonError)?;
        let error = mt5.call_method0("last_error").map_err(MT5Error::PythonError)?;
        
        if error.is_none() {
            return Ok(LastError {
                code: 0,
                description: "No error".to_string(),
            });
        }
        
        let error_tuple = error.downcast::<pyo3::types::PyTuple>().map_err(|e| MT5Error::DowncastError(e.to_string()))?;
        let code: i32 = error_tuple.get_item(0).map_err(MT5Error::PythonError)?.extract().map_err(MT5Error::PythonError)?;
        let description: String = error_tuple.get_item(1).map_err(MT5Error::PythonError)?.extract().map_err(MT5Error::PythonError)?;
        
        Ok(LastError { code, description })
    }

    fn ensure_initialized(&self) -> MT5Result<()> {
        if !self.initialized {
            Err(MT5Error::NotInitialized)
        } else {
            Ok(())
        }
    }

    pub(crate) fn get_mt5_module<'py>(&self, py: Python<'py>) -> MT5Result<pyo3::Bound<'py, pyo3::types::PyModule>> {
        self.ensure_initialized()?;
        py.import_bound("MetaTrader5").map_err(MT5Error::PythonError)
    }
}

impl Drop for MT5 {
    fn drop(&mut self) {
        let _ = self.shutdown();
    }
}