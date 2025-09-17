use bigdecimal::BigDecimal;
use serde::{Deserialize, Serialize};

use crate::{
    models::{Pair, Timestamp},
    traits::Subscription,
};

#[derive(Serialize, Debug, Clone)]
pub struct BinanceRequest {
    pub method: String,
    pub params: Vec<String>,
    pub id: Option<u64>,
}

#[derive(Deserialize, Debug, Clone)]
#[serde(untagged)]
pub enum BinanceMessage {
    Acknowledge(BinanceAcknowledge),
    Book(BinanceBookTick),
    Trade(BinanceTrade),
}

#[derive(Deserialize, Debug, Clone)]
#[serde(deny_unknown_fields)]
pub struct BinanceAcknowledge {
    pub result: Option<bool>,
    pub id: Option<u64>,
}

#[derive(Deserialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
pub struct BinanceBookTick {
    #[serde(rename = "u")]
    pub update_id: i64,
    #[serde(rename = "s")]
    pub symbol: String,
    #[serde(rename = "b")]
    pub best_bid: BigDecimal,
    #[serde(rename = "B")]
    pub best_bid_size: BigDecimal,
    #[serde(rename = "a")]
    pub best_ask: BigDecimal,
    #[serde(rename = "A")]
    pub best_ask_size: BigDecimal,
}

#[derive(Deserialize, Debug, Clone)]
pub struct BinanceTrade {
    #[serde(rename = "e")]
    pub event_type: String,
    #[serde(rename = "E")]
    pub event_time: Timestamp,
    #[serde(rename = "s")]
    pub symbol: String,
    #[serde(rename = "t")]
    pub trade_id: i64,
    #[serde(rename = "p")]
    pub price: BigDecimal,
    #[serde(rename = "q")]
    pub size: BigDecimal,
    #[serde(rename = "T")]
    pub trade_time: Timestamp,
    #[serde(rename = "m")]
    pub is_buyer_market_maker: bool,
}

pub struct BinanceSubscription;

impl Subscription for BinanceSubscription {
    type Request = BinanceRequest;
    type Response = BinanceMessage;

    fn subscribe_book(pair: &Pair) -> BinanceRequest {
        let symbol = format!("{}{}", pair.base.to_str(), pair.quote.to_str());

        BinanceRequest {
            method: "SUBSCRIBE".to_string(),
            params: vec![format!("{}@bookTicker", symbol.to_lowercase())],
            id: None,
        }
    }

    fn subscribe_trades(pair: &Pair) -> BinanceRequest {
        let symbol = format!("{}{}", pair.base.to_str(), pair.quote.to_str());

        BinanceRequest {
            method: "SUBSCRIBE".to_string(),
            params: vec![format!("{}@trade", symbol.to_lowercase())],
            id: None,
        }
    }
}
