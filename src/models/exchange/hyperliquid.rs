use bigdecimal::BigDecimal;
use serde::{Deserialize, Serialize};

use crate::{
    models::{Pair, Timestamp},
    traits::Subscription,
};

#[derive(Serialize, Debug, Clone)]
pub struct HyperlRequest {
    pub method: String,
    pub subscription: HyperlSubscribe,
}

#[derive(Deserialize, Debug, Clone)]
pub struct HyperlMessage {
    pub channel: String,
    #[serde(rename = "data")]
    pub payload: HyperlPayload,
}

#[derive(Deserialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
#[serde(untagged)]
pub enum HyperlPayload {
    Acknowledge {
        method: String,
        subscription: HyperlSubscribe,
    },
    Book(HyperlBookTop),
    #[serde(rename = "trades")]
    Trade(Vec<HyperlTrade>),
}

#[derive(Serialize, Deserialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
#[serde(tag = "type")]
pub enum HyperlSubscribe {
    Trades {
        coin: String,
    },
    #[serde(rename = "bbo")]
    Book {
        coin: String,
    },
}

#[derive(Deserialize, Debug, Clone)]
pub struct HyperlTrade {
    pub coin: String,
    pub side: String,
    #[serde(rename = "px")]
    pub price: BigDecimal,
    #[serde(rename = "sz")]
    pub size: BigDecimal,
    pub hash: String,
    pub time: Timestamp,
    pub tid: u64,
    // [buyer, seller]
    pub users: (String, String),
}

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct HyperlBookTop {
    pub coin: String,
    pub time: Timestamp,
    pub bbo: (Option<HyperlLevel>, Option<HyperlLevel>), // (bids, asks)
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct HyperlLevel {
    #[serde(rename = "px")]
    pub price: BigDecimal,
    #[serde(rename = "sz")]
    pub size: BigDecimal,
    #[serde(rename = "n")]
    pub order_num: u64,
}

pub struct HyperlSubscription;

impl Subscription for HyperlSubscription {
    type Request = HyperlRequest;
    type Response = HyperlMessage;

    fn subscribe_trades(pair: &Pair) -> HyperlRequest {
        HyperlRequest {
            method: "subscribe".to_string(),
            subscription: HyperlSubscribe::Trades {
                coin: pair.base.to_str().to_uppercase(),
            },
        }
    }

    fn subscribe_book(pair: &Pair) -> HyperlRequest {
        HyperlRequest {
            method: "subscribe".to_string(),
            subscription: HyperlSubscribe::Book {
                coin: pair.base.to_str().to_uppercase(),
            },
        }
    }
}

#[cfg(test)]
mod test_hyperliquid_serde {
    use std::str::FromStr as _;

    use super::*;
    use serde_json::json;

    #[test]
    fn test_trade_subscribe_serialization() {
        let pair = Pair::try_from_str("SOL", "USDT").unwrap();
        let req = HyperlSubscription::subscribe_trades(&pair);
        let serialized = serde_json::to_value(&req).unwrap();
        let expected =
            json!({ "method": "subscribe", "subscription": { "type": "trades", "coin": "SOL" } });
        assert_eq!(serialized, expected);
    }

    #[test]
    fn test_book_subscribe_serialization() {
        let pair = Pair::try_from_str("SOL", "USDT").unwrap();
        let req = HyperlSubscription::subscribe_book(&pair);
        let serialized = serde_json::to_value(&req).unwrap();
        let expected =
            json!({ "method": "subscribe", "subscription": { "type": "bbo", "coin": "SOL" } });
        assert_eq!(serialized, expected);
    }

    #[test]
    fn test_trade_message_deserialization() {
        let data = json!({
            "channel": "subscriptionResponse",
            "data": [
                {
                    "coin": "SOL",
                    "side": "buy",
                    "px": "20.5",
                    "sz": "1.0",
                    "hash": "abc123",
                    "time": 1633036800000u64,
                    "tid": 123456,
                    "users": ["buyer_id", "seller_id"]
                }
            ]
        });
        let msg: HyperlMessage = serde_json::from_value(data).unwrap();
        match msg.payload {
            HyperlPayload::Trade(trades) => {
                assert_eq!(trades.len(), 1);
                let trade = &trades[0];
                assert_eq!(trade.coin, "SOL");
                assert_eq!(trade.side, "buy");
                assert_eq!(trade.price, BigDecimal::from_str("20.5").unwrap());
                assert_eq!(trade.size, BigDecimal::from_str("1.0").unwrap());
                assert_eq!(trade.hash, "abc123");
                assert_eq!(trade.time, 1633036800000);
                assert_eq!(trade.tid, 123456);
                assert_eq!(
                    trade.users,
                    ("buyer_id".to_string(), "seller_id".to_string())
                );
            }
            _ => panic!("Expected Trade message"),
        }
    }
}
