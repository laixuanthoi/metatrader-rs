use thiserror::Error;
use pyo3::{PyErr, DowncastError};

#[derive(Error, Debug)]
pub enum MT5Error {
    #[error("MT5 not initialized")]
    NotInitialized,
    
    #[error("Python error: {0}")]
    PythonError(#[from] PyErr),
    
    #[error("Downcast error: {0}")]
    DowncastError(String),
    
    #[error("Symbol not found: {symbol}")]
    SymbolNotFound { symbol: String },
    
    #[error("Invalid timeframe: {timeframe}")]
    InvalidTimeframe { timeframe: i32 },
    
    #[error("Trading error: {code} - {description}")]
    TradingError { code: i32, description: String },
    
    #[error("Connection error: {message}")]
    ConnectionError { message: String },
    
    #[error("Data error: {message}")]
    DataError { message: String },
    
    #[error("Invalid parameter: {message}")]
    InvalidParameter { message: String },
}

pub type MT5Result<T> = Result<T, MT5Error>;