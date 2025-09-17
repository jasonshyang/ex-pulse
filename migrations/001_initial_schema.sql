CREATE EXTENSION IF NOT EXISTS "uuid-ossp";

CREATE TYPE exchange_type AS ENUM ('Binance', 'Bybit', 'Coinbase', 'Backpack', 'Hyperliquid', 'Kraken', 'Drift');
CREATE TYPE market_type AS ENUM ('Spot', 'Perpetual');
CREATE TYPE asset_type AS ENUM ('USD', 'BTC', 'ETH', 'SOL', 'USDT', 'USDC', 'DOGE', 'HYPE');
CREATE TYPE side_type AS ENUM ('Buy', 'Sell');

CREATE TABLE trades (
    id UUID PRIMARY KEY DEFAULT uuid_generate_v4(),
    base_asset asset_type NOT NULL,
    quote_asset asset_type NOT NULL,
    exchange exchange_type NOT NULL,
    market market_type NOT NULL,
    price NUMERIC NOT NULL,
    size NUMERIC NOT NULL,
    side side_type NOT NULL,
    ts BIGINT NOT NULL,
    created_at TIMESTAMPTZ DEFAULT NOW()
);

CREATE TABLE books (
    id UUID PRIMARY KEY DEFAULT uuid_generate_v4(),
    base_asset asset_type NOT NULL,
    quote_asset asset_type NOT NULL,
    exchange exchange_type NOT NULL,
    market market_type NOT NULL,
    best_bid NUMERIC NOT NULL,
    best_ask NUMERIC NOT NULL,
    best_bid_size NUMERIC NOT NULL,
    best_ask_size NUMERIC NOT NULL,
    ts BIGINT NOT NULL,
    created_at TIMESTAMPTZ DEFAULT NOW()
);

CREATE INDEX idx_trades_pair_exchange_market ON trades (base_asset, quote_asset, exchange, market);
CREATE INDEX idx_trades_timestamp ON trades (ts);
CREATE INDEX idx_trades_exchange_timestamp ON trades (exchange, ts);
CREATE INDEX idx_trades_pair_timestamp ON trades (base_asset, quote_asset, ts);

CREATE INDEX idx_books_pair_exchange_market ON books (base_asset, quote_asset, exchange, market);
CREATE INDEX idx_books_timestamp ON books (ts);
CREATE INDEX idx_books_exchange_timestamp ON books (exchange, ts);
CREATE INDEX idx_books_pair_timestamp ON books (base_asset, quote_asset, ts);