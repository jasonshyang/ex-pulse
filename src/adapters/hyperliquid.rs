use std::str::FromStr;

use tokio::runtime::Runtime;

use crate::{
    config::AdapterConfig,
    models::{
        Asset, Book, Event, Exchange, HyperlPayload, HyperlSubscription, Market, Pair, Side, Trade,
    },
    traits::Adapter,
    websocket::WebSocket,
};

pub struct HyperlAdapter {
    config: AdapterConfig,
    websocket: WebSocket<HyperlSubscription>,
}

impl Adapter for HyperlAdapter {
    type Sub = HyperlSubscription;

    fn connect(config: AdapterConfig, rt: &Runtime) -> anyhow::Result<Self> {
        let websocket = WebSocket::connect(&config.endpoint, rt)?;
        websocket.subscribe_book(&config.pair)?;
        websocket.subscribe_trade(&config.pair)?;

        Ok(Self { config, websocket })
    }

    fn exchange(&self) -> Exchange {
        Exchange::Hyperliquid
    }

    fn market(&self) -> Market {
        self.config.market
    }

    fn pull(&mut self) -> anyhow::Result<Vec<Event>> {
        let mut events = Vec::new();
        for msg in self.websocket.pull() {
            match msg.payload {
                HyperlPayload::Trade(trades) => {
                    let trades = trades
                        .into_iter()
                        .filter_map(|trade| {
                            let pair = Self::try_convert_symbol(&trade.coin).ok()?;
                            Some(Event::Trade(Trade {
                                pair,
                                exchange: self.exchange(),
                                market: self.market(),
                                price: trade.price,
                                size: trade.size,
                                timestamp: trade.time,
                                side: match trade.side.as_str() {
                                    "B" => Side::Buy,
                                    "A" => Side::Sell,
                                    _ => return None,
                                },
                            }))
                        })
                        .collect::<Vec<_>>();
                    events.extend(trades);
                }
                HyperlPayload::Book(book_top) => {
                    if let (Some(best_bid), Some(best_ask)) = book_top.bbo {
                        let (best_bid, best_bid_size) = (best_bid.price, best_bid.size);
                        let (best_ask, best_ask_size) = (best_ask.price, best_ask.size);

                        events.push(Event::Book(Book {
                            pair: Self::try_convert_symbol(&book_top.coin)?,
                            exchange: self.exchange(),
                            market: self.market(),
                            best_ask,
                            best_ask_size,
                            best_bid,
                            best_bid_size,
                            timestamp: book_top.time,
                        }));
                    };
                }
                HyperlPayload::Acknowledge {
                    method,
                    subscription,
                } => {
                    tracing::info!(
                        "Subscription acknowledged, method: {method}, subscription: {subscription:?}"
                    );
                }
            }
        }
        Ok(events)
    }

    fn shutdown(self, rt: &Runtime) {
        rt.spawn(self.websocket.shutdown());
    }
}

impl HyperlAdapter {
    fn try_convert_symbol(symbol: &str) -> anyhow::Result<Pair> {
        let quote = Asset::USD;
        let base = Asset::from_str(symbol)?;
        Ok(Pair { base, quote })
    }
}
