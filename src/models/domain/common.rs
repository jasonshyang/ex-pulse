use std::{
    fmt::{Display, Formatter},
    str::FromStr,
};

pub type Timestamp = i64;

/// A domain representation of a trading exchange.
#[derive(serde::Deserialize, Debug, Clone, Copy, PartialEq, Eq, Hash, sqlx::Type)]
#[serde(rename_all = "snake_case")]
#[sqlx(type_name = "exchange_type")]
pub enum Exchange {
    Binance,
    Bybit,
    Coinbase,
    Backpack,
    Hyperliquid,
    Kraken,
    Drift,
}

/// A domain representation of a trading market type.
#[derive(serde::Deserialize, Debug, Clone, Copy, PartialEq, Eq, Hash, sqlx::Type)]
#[serde(rename_all = "snake_case")]
#[sqlx(type_name = "market_type")]
pub enum Market {
    Spot,
    Perpetual,
}

/// A domain representation of a trading pair.
#[derive(serde::Deserialize, Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[serde(rename_all = "snake_case")]
pub struct Pair {
    pub base: Asset,
    pub quote: Asset,
}

/// A domain representation of a trading asset.
#[derive(serde::Deserialize, Debug, Clone, Copy, PartialEq, Eq, Hash, sqlx::Type)]
#[serde(rename_all = "lowercase")]
#[sqlx(type_name = "asset_type")]
pub enum Asset {
    USD,
    BTC,
    ETH,
    SOL,
    USDT,
    USDC,
    DOGE,
    HYPE,
}

/// A domain representation of a trade side.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, sqlx::Type)]
#[sqlx(type_name = "side_type")]
pub enum Side {
    Buy,
    Sell,
}

impl Asset {
    pub fn to_str(&self) -> &'static str {
        match self {
            Asset::USD => "USD",
            Asset::BTC => "BTC",
            Asset::ETH => "ETH",
            Asset::SOL => "SOL",
            Asset::USDT => "USDT",
            Asset::USDC => "USDC",
            Asset::DOGE => "DOGE",
            Asset::HYPE => "HYPE",
        }
    }
}

impl Pair {
    const KNOWN: &'static [(Asset, Asset)] = &[
        (Asset::BTC, Asset::USD),
        (Asset::BTC, Asset::USDT),
        (Asset::BTC, Asset::USDC),
        (Asset::ETH, Asset::USD),
        (Asset::ETH, Asset::USDT),
        (Asset::ETH, Asset::USDC),
        (Asset::SOL, Asset::USD),
        (Asset::SOL, Asset::USDT),
        (Asset::SOL, Asset::USDC),
        (Asset::DOGE, Asset::USD),
        (Asset::DOGE, Asset::USDT),
        (Asset::DOGE, Asset::USDC),
        (Asset::HYPE, Asset::USD),
        (Asset::HYPE, Asset::USDT),
        (Asset::HYPE, Asset::USDC),
    ];

    pub fn new(base: Asset, quote: Asset) -> Self {
        Pair { base, quote }
    }

    pub fn try_from_str(base: &str, quote: &str) -> anyhow::Result<Self> {
        let base =
            Asset::from_str(base).map_err(|_| anyhow::anyhow!("Unknown base asset: {}", base))?;
        let quote = Asset::from_str(quote)
            .map_err(|_| anyhow::anyhow!("Unknown quote asset: {}", quote))?;
        Ok(Pair { base, quote })
    }

    pub fn try_from_symbol(symbol: &str, separator: Option<&str>) -> anyhow::Result<Self> {
        let symbol = symbol.to_uppercase();

        let parts: Vec<&str> = if let Some(sep) = separator {
            symbol.split(sep).collect()
        } else {
            let mut found = None;
            for (base, quote) in Self::KNOWN {
                let base_str = base.to_str();
                let quote_str = quote.to_str();
                if symbol.starts_with(base_str) && symbol.ends_with(quote_str) {
                    found = Some((base_str.len(), quote_str.len()));
                    break;
                }
            }

            if let Some((base_len, quote_len)) = found {
                vec![&symbol[..base_len], &symbol[symbol.len() - quote_len..]]
            } else {
                return Err(anyhow::anyhow!("Unknown symbol format: {}", symbol));
            }
        };

        if parts.len() != 2 {
            return Err(anyhow::anyhow!("Invalid symbol format: {}", symbol));
        }

        let base = Asset::from_str(parts[0])
            .map_err(|_| anyhow::anyhow!("Unknown base asset: {}", parts[0]))?;
        let quote = Asset::from_str(parts[1])
            .map_err(|_| anyhow::anyhow!("Unknown quote asset: {}", parts[1]))?;

        Ok(Pair { base, quote })
    }

    pub fn symbol(&self) -> String {
        format!("{:?}-{:?}", self.base, self.quote)
    }
}

impl FromStr for Asset {
    type Err = anyhow::Error;

    fn from_str(input: &str) -> Result<Asset, Self::Err> {
        match input {
            "USD" => Ok(Asset::USD),
            "BTC" => Ok(Asset::BTC),
            "ETH" => Ok(Asset::ETH),
            "SOL" => Ok(Asset::SOL),
            "USDT" => Ok(Asset::USDT),
            "USDC" => Ok(Asset::USDC),
            "DOGE" => Ok(Asset::DOGE),
            "HYPE" => Ok(Asset::HYPE),
            _ => Err(anyhow::anyhow!("Unknown asset: {}", input)),
        }
    }
}

impl Display for Pair {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}/{}", self.base, self.quote)
    }
}

impl Display for Asset {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        write!(f, "{:?}", self)
    }
}

#[cfg(test)]
mod symbol_tests {
    use super::*;

    #[test]
    fn test_from_symbol_with_separator() {
        let pair = Pair::try_from_symbol("BTC-USD", Some("-")).unwrap();
        assert_eq!(pair.base, Asset::BTC);
        assert_eq!(pair.quote, Asset::USD);

        let pair = Pair::try_from_symbol("ETH/USDT", Some("/")).unwrap();
        assert_eq!(pair.base, Asset::ETH);
        assert_eq!(pair.quote, Asset::USDT);
    }

    #[test]
    fn test_from_symbol_without_separator() {
        let pair = Pair::try_from_symbol("BTCUSD", None).unwrap();
        assert_eq!(pair.base, Asset::BTC);
        assert_eq!(pair.quote, Asset::USD);

        let pair = Pair::try_from_symbol("ETHUSDT", None).unwrap();
        assert_eq!(pair.base, Asset::ETH);
        assert_eq!(pair.quote, Asset::USDT);

        let pair = Pair::try_from_symbol("SOLUSDC", None).unwrap();
        assert_eq!(pair.base, Asset::SOL);
        assert_eq!(pair.quote, Asset::USDC);
    }

    #[test]
    fn test_from_symbol_with_lowercase() {
        let pair = Pair::try_from_symbol("btcusd", None).unwrap();
        assert_eq!(pair.base, Asset::BTC);
        assert_eq!(pair.quote, Asset::USD);

        let pair = Pair::try_from_symbol("EthUsdt", None).unwrap();
        assert_eq!(pair.base, Asset::ETH);
        assert_eq!(pair.quote, Asset::USDT);
    }

    #[test]
    fn test_from_symbol_invalid() {
        assert!(Pair::try_from_symbol("INVALID", None).is_err());
        assert!(Pair::try_from_symbol("BTC-INVALID", Some("-")).is_err());
        assert!(Pair::try_from_symbol("INVALID-USD", Some("-")).is_err());
    }
}
