// Trading constants
pub const TRADE_ACTION_DEAL: i32 = 1;
pub const TRADE_ACTION_PENDING: i32 = 5;
pub const TRADE_ACTION_SLTP: i32 = 6;
pub const TRADE_ACTION_MODIFY: i32 = 7;
pub const TRADE_ACTION_REMOVE: i32 = 8;
pub const TRADE_ACTION_CLOSE_BY: i32 = 10;

// Order types
pub const ORDER_TYPE_BUY: i32 = 0;
pub const ORDER_TYPE_SELL: i32 = 1;
pub const ORDER_TYPE_BUY_LIMIT: i32 = 2;
pub const ORDER_TYPE_SELL_LIMIT: i32 = 3;
pub const ORDER_TYPE_BUY_STOP: i32 = 4;
pub const ORDER_TYPE_SELL_STOP: i32 = 5;
pub const ORDER_TYPE_BUY_STOP_LIMIT: i32 = 6;
pub const ORDER_TYPE_SELL_STOP_LIMIT: i32 = 7;
pub const ORDER_TYPE_CLOSE_BY: i32 = 8;

// Order time types
pub const ORDER_TIME_GTC: i32 = 0;
pub const ORDER_TIME_DAY: i32 = 1;
pub const ORDER_TIME_SPECIFIED: i32 = 2;
pub const ORDER_TIME_SPECIFIED_DAY: i32 = 3;

// Order filling types
pub const ORDER_FILLING_FOK: i32 = 0;
pub const ORDER_FILLING_IOC: i32 = 1;
pub const ORDER_FILLING_RETURN: i32 = 2;

// Symbol filling mode flags
pub const SYMBOL_FILLING_FOK: i32 = 1;      // Fill or Kill
pub const SYMBOL_FILLING_IOC: i32 = 2;      // Immediate or Cancel  
pub const SYMBOL_FILLING_RETURN: i32 = 4;   // Return (partial fills allowed)

// Order states
pub const ORDER_STATE_STARTED: i32 = 0;
pub const ORDER_STATE_PLACED: i32 = 1;
pub const ORDER_STATE_CANCELED: i32 = 2;
pub const ORDER_STATE_PARTIAL: i32 = 3;
pub const ORDER_STATE_FILLED: i32 = 4;
pub const ORDER_STATE_REJECTED: i32 = 5;
pub const ORDER_STATE_EXPIRED: i32 = 6;
pub const ORDER_STATE_REQUEST_ADD: i32 = 7;
pub const ORDER_STATE_REQUEST_MODIFY: i32 = 8;
pub const ORDER_STATE_REQUEST_CANCEL: i32 = 9;

// Deal types
pub const DEAL_TYPE_BUY: i32 = 0;
pub const DEAL_TYPE_SELL: i32 = 1;
pub const DEAL_TYPE_BALANCE: i32 = 2;
pub const DEAL_TYPE_CREDIT: i32 = 3;
pub const DEAL_TYPE_CHARGE: i32 = 4;
pub const DEAL_TYPE_CORRECTION: i32 = 5;
pub const DEAL_TYPE_BONUS: i32 = 6;
pub const DEAL_TYPE_COMMISSION: i32 = 7;
pub const DEAL_TYPE_COMMISSION_DAILY: i32 = 8;
pub const DEAL_TYPE_COMMISSION_MONTHLY: i32 = 9;
pub const DEAL_TYPE_COMMISSION_AGENT_DAILY: i32 = 10;
pub const DEAL_TYPE_COMMISSION_AGENT_MONTHLY: i32 = 11;
pub const DEAL_TYPE_INTEREST: i32 = 12;
pub const DEAL_TYPE_BUY_CANCELED: i32 = 13;
pub const DEAL_TYPE_SELL_CANCELED: i32 = 14;
pub const DEAL_DIVIDEND: i32 = 15;
pub const DEAL_DIVIDEND_FRANKED: i32 = 16;
pub const DEAL_TAX: i32 = 17;

// Position types
pub const POSITION_TYPE_BUY: i32 = 0;
pub const POSITION_TYPE_SELL: i32 = 1;

// Trade return codes
pub const TRADE_RETCODE_REQUOTE: i32 = 10004;
pub const TRADE_RETCODE_REJECT: i32 = 10006;
pub const TRADE_RETCODE_CANCEL: i32 = 10007;
pub const TRADE_RETCODE_PLACED: i32 = 10008;
pub const TRADE_RETCODE_DONE: i32 = 10009;
pub const TRADE_RETCODE_DONE_PARTIAL: i32 = 10010;
pub const TRADE_RETCODE_ERROR: i32 = 10011;
pub const TRADE_RETCODE_TIMEOUT: i32 = 10012;
pub const TRADE_RETCODE_INVALID: i32 = 10013;
pub const TRADE_RETCODE_INVALID_VOLUME: i32 = 10014;
pub const TRADE_RETCODE_INVALID_PRICE: i32 = 10015;
pub const TRADE_RETCODE_INVALID_STOPS: i32 = 10016;
pub const TRADE_RETCODE_TRADE_DISABLED: i32 = 10017;
pub const TRADE_RETCODE_MARKET_CLOSED: i32 = 10018;
pub const TRADE_RETCODE_NO_MONEY: i32 = 10019;
pub const TRADE_RETCODE_PRICE_CHANGED: i32 = 10020;
pub const TRADE_RETCODE_PRICE_OFF: i32 = 10021;
pub const TRADE_RETCODE_INVALID_EXPIRATION: i32 = 10022;
pub const TRADE_RETCODE_ORDER_CHANGED: i32 = 10023;
pub const TRADE_RETCODE_TOO_MANY_REQUESTS: i32 = 10024;
pub const TRADE_RETCODE_NO_CHANGES: i32 = 10025;
pub const TRADE_RETCODE_SERVER_DISABLES_AT: i32 = 10026;
pub const TRADE_RETCODE_CLIENT_DISABLES_AT: i32 = 10027;
pub const TRADE_RETCODE_LOCKED: i32 = 10028;
pub const TRADE_RETCODE_FROZEN: i32 = 10029;
pub const TRADE_RETCODE_INVALID_FILL: i32 = 10030;
pub const TRADE_RETCODE_CONNECTION: i32 = 10031;
pub const TRADE_RETCODE_ONLY_REAL: i32 = 10032;
pub const TRADE_RETCODE_LIMIT_ORDERS: i32 = 10033;
pub const TRADE_RETCODE_LIMIT_VOLUME: i32 = 10034;
pub const TRADE_RETCODE_INVALID_ORDER: i32 = 10035;
pub const TRADE_RETCODE_POSITION_CLOSED: i32 = 10036;
pub const TRADE_RETCODE_INVALID_CLOSE_VOLUME: i32 = 10038;
pub const TRADE_RETCODE_CLOSE_ORDER_EXIST: i32 = 10039;
pub const TRADE_RETCODE_LIMIT_POSITIONS: i32 = 10040;
pub const TRADE_RETCODE_REJECT_CANCEL: i32 = 10041;
pub const TRADE_RETCODE_LONG_ONLY: i32 = 10042;
pub const TRADE_RETCODE_SHORT_ONLY: i32 = 10043;
pub const TRADE_RETCODE_CLOSE_ONLY: i32 = 10044;
pub const TRADE_RETCODE_FIFO_CLOSE: i32 = 10045;

// Copy ticks flags
pub const COPY_TICKS_ALL: u32 = 0;
pub const COPY_TICKS_INFO: u32 = 1;
pub const COPY_TICKS_TRADE: u32 = 2;

// Timeframes
pub const TIMEFRAME_M1: i32 = 1;
pub const TIMEFRAME_M2: i32 = 2;
pub const TIMEFRAME_M3: i32 = 3;
pub const TIMEFRAME_M4: i32 = 4;
pub const TIMEFRAME_M5: i32 = 5;
pub const TIMEFRAME_M6: i32 = 6;
pub const TIMEFRAME_M10: i32 = 10;
pub const TIMEFRAME_M12: i32 = 12;
pub const TIMEFRAME_M15: i32 = 15;
pub const TIMEFRAME_M20: i32 = 20;
pub const TIMEFRAME_M30: i32 = 30;
pub const TIMEFRAME_H1: i32 = 16385;
pub const TIMEFRAME_H2: i32 = 16386;
pub const TIMEFRAME_H3: i32 = 16387;
pub const TIMEFRAME_H4: i32 = 16388;
pub const TIMEFRAME_H6: i32 = 16390;
pub const TIMEFRAME_H8: i32 = 16392;
pub const TIMEFRAME_H12: i32 = 16396;
pub const TIMEFRAME_D1: i32 = 16408;
pub const TIMEFRAME_W1: i32 = 32769;
pub const TIMEFRAME_MN1: i32 = 49153;