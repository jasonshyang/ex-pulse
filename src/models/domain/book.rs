use bigdecimal::BigDecimal;

use crate::models::{Exchange, Market, Pair, Timestamp};

/// A domain representation of an exchange order book top snapshot.
#[derive(Debug)]
pub struct Book {
    /// The trading pair
    pub pair: Pair,
    /// The exchange where the book snapshot was taken
    pub exchange: Exchange,
    /// The market type, e.g. Spot or Perpetual
    pub market: Market,
    /// Best bid price
    pub best_bid: BigDecimal,
    /// Best ask price
    pub best_ask: BigDecimal,
    /// Size available at best bid price
    pub best_bid_size: BigDecimal,
    /// Size available at best ask price
    pub best_ask_size: BigDecimal,
    /// Timestamp of the book snapshot in milliseconds
    pub timestamp: Timestamp,
}
