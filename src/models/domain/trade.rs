use bigdecimal::BigDecimal;

use crate::models::{Exchange, Market, Pair, Side, Timestamp};

/// A domain representation of an exchange trade.
#[derive(Debug)]
pub struct Trade {
    /// The trading pair
    pub pair: Pair,
    /// The exchange where the trade occurred
    pub exchange: Exchange,
    /// The market type, e.g. Spot or Perpetual
    pub market: Market,
    /// Price of the trade
    pub price: BigDecimal,
    /// Size of the trade
    pub size: BigDecimal,
    /// Taker side
    pub side: Side,
    /// Timestamp of the trade in milliseconds
    pub timestamp: Timestamp,
}
