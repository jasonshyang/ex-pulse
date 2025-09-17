use crate::{config::AdapterConfig, traits::Adapter};

pub mod binance;
pub mod bybit;
pub mod hyperliquid;

pub enum ExchangeAdapter {
    Binance(binance::BinanceAdapter),
    Bybit(bybit::BybitAdapter),
    Hyperliquid(hyperliquid::HyperlAdapter),
}

impl ExchangeAdapter {
    pub fn exchange(&self) -> crate::models::Exchange {
        match self {
            ExchangeAdapter::Binance(adapter) => adapter.exchange(),
            ExchangeAdapter::Bybit(adapter) => adapter.exchange(),
            ExchangeAdapter::Hyperliquid(adapter) => adapter.exchange(),
        }
    }

    pub fn connect(
        config: AdapterConfig,
        runtime: &tokio::runtime::Runtime,
    ) -> anyhow::Result<Self> {
        match config.exchange {
            crate::models::Exchange::Binance => {
                let adapter = binance::BinanceAdapter::connect(config, runtime)?;
                Ok(ExchangeAdapter::Binance(adapter))
            }
            crate::models::Exchange::Bybit => {
                let adapter = bybit::BybitAdapter::connect(config, runtime)?;
                Ok(ExchangeAdapter::Bybit(adapter))
            }
            crate::models::Exchange::Hyperliquid => {
                let adapter = hyperliquid::HyperlAdapter::connect(config, runtime)?;
                Ok(ExchangeAdapter::Hyperliquid(adapter))
            }
            crate::models::Exchange::Kraken => {
                unimplemented!()
            }
            crate::models::Exchange::Coinbase => {
                unimplemented!()
            }
            crate::models::Exchange::Backpack => {
                unimplemented!()
            }
            crate::models::Exchange::Drift => {
                unimplemented!()
            }
        }
    }

    pub fn pull(&mut self) -> anyhow::Result<Vec<crate::models::Event>> {
        match self {
            ExchangeAdapter::Binance(adapter) => adapter.pull(),
            ExchangeAdapter::Bybit(adapter) => adapter.pull(),
            ExchangeAdapter::Hyperliquid(adapter) => adapter.pull(),
        }
    }

    pub fn shutdown(self, runtime: &tokio::runtime::Runtime) {
        match self {
            ExchangeAdapter::Binance(adapter) => adapter.shutdown(runtime),
            ExchangeAdapter::Bybit(adapter) => adapter.shutdown(runtime),
            ExchangeAdapter::Hyperliquid(adapter) => adapter.shutdown(runtime),
        }
    }
}

#[cfg(test)]
mod test_adapter {
    use crate::traits::Adapter as _;

    #[test]
    fn test_binance_adapter() {
        let rt = tokio::runtime::Runtime::new().unwrap();
        let config = crate::config::AdapterConfig {
            exchange: crate::models::Exchange::Binance,
            market: crate::models::Market::Spot,
            pair: crate::models::Pair {
                base: crate::models::Asset::BTC,
                quote: crate::models::Asset::USDT,
            },
            endpoint: "wss://stream.binance.com:9443/ws".to_string(),
        };
        let mut adapter = super::binance::BinanceAdapter::connect(config, &rt).unwrap();

        let message_count = 10;
        let mut received_messages = 0;

        while received_messages < message_count {
            let messages = adapter.pull().unwrap();
            received_messages += messages.len();
            for msg in messages {
                println!("{:?}", msg);
            }
        }
    }
}
