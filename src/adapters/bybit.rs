use tokio::runtime::Runtime;

use crate::{
    config::AdapterConfig,
    models::{Book, BybitMessage, BybitSubscription, Event, Exchange, Market, Pair, Side, Trade},
    traits::Adapter,
    websocket::WebSocket,
};

pub struct BybitAdapter {
    config: AdapterConfig,
    websocket: WebSocket<BybitSubscription>,
}

impl Adapter for BybitAdapter {
    type Sub = BybitSubscription;

    fn connect(config: AdapterConfig, rt: &Runtime) -> anyhow::Result<Self> {
        let websocket = WebSocket::connect(&config.endpoint, rt)?;
        websocket.subscribe_book(&config.pair)?;
        websocket.subscribe_trade(&config.pair)?;

        Ok(Self { config, websocket })
    }

    fn exchange(&self) -> Exchange {
        Exchange::Bybit
    }

    fn market(&self) -> Market {
        self.config.market
    }

    fn pull(&mut self) -> anyhow::Result<Vec<Event>> {
        let mut events = Vec::new();
        for msg in self.websocket.pull() {
            match msg {
                BybitMessage::Trade(trades) => {
                    let trades = trades
                        .data
                        .into_iter()
                        .filter_map(|trade| {
                            let pair = Self::try_convert_symbol(&trade.symbol).ok()?;
                            Some(Event::Trade(Trade {
                                pair,
                                exchange: self.exchange(),
                                market: self.market(),
                                price: trade.price,
                                size: trade.size,
                                timestamp: trade.timestamp,
                                side: match trade.side.as_str() {
                                    "Buy" => Side::Buy,
                                    "Sell" => Side::Sell,
                                    _ => return None,
                                },
                            }))
                        })
                        .collect::<Vec<_>>();
                    events.extend(trades);
                }
                BybitMessage::Book(book_top) => {
                    let [(best_ask, best_ask_size)] = book_top.data.best_ask;
                    let [(best_bid, best_bid_size)] = book_top.data.best_bid;
                    events.push(Event::Book(Book {
                        pair: Self::try_convert_symbol(&book_top.data.symbol)?,
                        exchange: self.exchange(),
                        market: self.market(),
                        best_ask,
                        best_ask_size,
                        best_bid,
                        best_bid_size,
                        timestamp: book_top.timestamp,
                    }));
                }
                BybitMessage::Acknowledge(ack) => {
                    tracing::info!("Subscription acknowledged: {:?}", ack);
                }
            }
        }
        Ok(events)
    }

    fn shutdown(self, rt: &Runtime) {
        rt.spawn(self.websocket.shutdown());
    }
}

impl BybitAdapter {
    fn try_convert_symbol(symbol: &str) -> anyhow::Result<Pair> {
        Pair::try_from_symbol(symbol, None)
    }
}
