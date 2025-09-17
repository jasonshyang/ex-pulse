use tokio::runtime::Runtime;

use crate::{
    config::AdapterConfig,
    models::{
        BinanceMessage, BinanceSubscription, Book, Event, Exchange, Market, Pair, Side, Trade,
    },
    traits::Adapter,
    websocket::WebSocket,
};

pub struct BinanceAdapter {
    config: AdapterConfig,
    websocket: WebSocket<BinanceSubscription>,
}

impl Adapter for BinanceAdapter {
    type Sub = BinanceSubscription;

    fn connect(config: AdapterConfig, rt: &Runtime) -> anyhow::Result<Self> {
        let websocket = WebSocket::connect(&config.endpoint, rt)?;
        websocket.subscribe_book(&config.pair)?;
        websocket.subscribe_trade(&config.pair)?;

        Ok(Self { config, websocket })
    }

    fn exchange(&self) -> Exchange {
        Exchange::Binance
    }

    fn market(&self) -> Market {
        self.config.market
    }

    fn pull(&mut self) -> anyhow::Result<Vec<Event>> {
        let mut events = Vec::new();
        for msg in self.websocket.pull() {
            match msg {
                BinanceMessage::Trade(trade) => {
                    events.push(Event::Trade(Trade {
                        pair: Self::try_convert_symbol(&trade.symbol)?,
                        exchange: self.exchange(),
                        market: self.market(),
                        price: trade.price,
                        size: trade.size,
                        timestamp: trade.trade_time,
                        side: Self::convert_taker_side(trade.is_buyer_market_maker),
                    }));
                }
                BinanceMessage::Book(book) => {
                    let now = chrono::Utc::now().timestamp_millis();
                    events.push(Event::Book(Book {
                        pair: Self::try_convert_symbol(&book.symbol)?,
                        exchange: self.exchange(),
                        market: self.market(),
                        best_ask: book.best_ask,
                        best_ask_size: book.best_ask_size,
                        best_bid: book.best_bid,
                        best_bid_size: book.best_bid_size,
                        timestamp: now,
                    }));
                }
                BinanceMessage::Acknowledge(ack) => {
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

impl BinanceAdapter {
    fn try_convert_symbol(symbol: &str) -> anyhow::Result<Pair> {
        Pair::try_from_symbol(symbol, None)
    }

    fn convert_taker_side(is_buyer_market_maker: bool) -> Side {
        if is_buyer_market_maker {
            Side::Sell
        } else {
            Side::Buy
        }
    }
}
