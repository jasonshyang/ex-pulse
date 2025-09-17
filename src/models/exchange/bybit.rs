use bigdecimal::BigDecimal;
use serde::{Deserialize, Serialize};

use crate::{
    models::{Pair, Timestamp},
    traits::Subscription,
};

#[derive(Serialize, Debug, Clone)]
pub struct BybitRequest {
    #[serde(rename = "op")]
    pub method: String,
    #[serde(rename = "args")]
    pub params: Vec<String>,
    #[serde(rename = "req_id")]
    pub id: Option<u64>,
}

#[derive(Deserialize, Debug)]
#[serde(untagged)]
pub enum BybitMessage {
    Acknowledge(BybitAcknowledge),
    Book(BybitBookTop),
    Trade(BybitTrade),
}

#[derive(Deserialize, Debug, Clone)]
pub struct BybitAcknowledge {
    pub success: bool,
    #[serde(rename = "ret_msg")]
    pub message: String,
    #[serde(rename = "conn_id")]
    pub connection_id: String,
    #[serde(rename = "req_id")]
    pub request_id: Option<String>,
    #[serde(rename = "op")]
    pub operation: String,
}

#[derive(Deserialize, Debug)]
pub struct BybitTrade {
    /// Topic name
    pub topic: String,
    /// The timestamp (ms) that the system generates the data
    #[serde(rename = "ts")]
    pub timestamp: Timestamp,
    /// Trade data
    pub data: Vec<BybitTradeData>,
}

#[derive(Deserialize, Debug)]
pub struct BybitBookTop {
    /// Topic name
    pub topic: String,
    /// The timestamp (ms) that the system generates the data
    #[serde(rename = "ts")]
    pub timestamp: Timestamp,
    /// Book data
    pub data: BybitBookTopData,
}

#[derive(Deserialize, Debug)]
#[serde(rename_all = "camelCase")]
pub struct BybitTradeData {
    /// The timestamp (ms) that the order is filled
    #[serde(rename = "T")]
    pub timestamp: Timestamp,
    /// Symbol name, e.g. SOLUSDT_SOL/USDT
    #[serde(rename = "s")]
    pub symbol: String,
    /// Side of taker
    #[serde(rename = "S")]
    pub side: String,
    /// Trade size
    #[serde(rename = "v")]
    pub size: BigDecimal,
    /// Price
    #[serde(rename = "p")]
    pub price: BigDecimal,
    /// Trade ID
    #[serde(rename = "i")]
    pub trade_id: String,
    #[serde(rename = "seq")]
    pub sequence: i64,
}

#[derive(Deserialize, Debug)]
#[serde(rename_all = "camelCase")]
pub struct BybitBookTopData {
    /// Symbol name, e.g. SOLUSDT_SOL/USDT
    #[serde(rename = "s")]
    pub symbol: String,
    /// Best bid
    #[serde(rename = "b")]
    pub best_bid: [(BigDecimal, BigDecimal); 1],
    /// Best ask
    #[serde(rename = "a")]
    pub best_ask: [(BigDecimal, BigDecimal); 1],
    #[serde(rename = "u")]
    pub update_id: u64,
    #[serde(rename = "seq")]
    pub sequence: u64,
}

pub struct BybitSubscription;

impl Subscription for BybitSubscription {
    type Request = BybitRequest;
    type Response = BybitMessage;

    fn subscribe_trades(pair: &Pair) -> BybitRequest {
        let symbol = format!("{}{}", pair.base.to_str(), pair.quote.to_str());

        BybitRequest {
            method: "subscribe".to_string(),
            params: vec![format!("publicTrade.{}", symbol.to_uppercase())],
            id: None,
        }
    }

    fn subscribe_book(pair: &Pair) -> BybitRequest {
        let symbol = format!("{}{}", pair.base.to_str(), pair.quote.to_str());

        BybitRequest {
            method: "subscribe".to_string(),
            params: vec![format!("orderbook.1.{}", symbol.to_uppercase())],
            id: None,
        }
    }
}
