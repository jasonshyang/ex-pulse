# Ex-Pulse

Collect and persist market data from multiple exchanges for analytical and research purposes.

Currently supports Hyperliquid, Binance, Bybit. 

## Quickstart

Requirements
- PostgreSQL (local or remote)
- sqlx-cli (for migrations)

Install sqlx-cli:
```bash
cargo install sqlx-cli --features postgres
```

Setup environment
- Copy and edit `.env`:
```env
DATABASE_URL=postgresql://<user>:<password>@localhost:5432/<database>
``

Create DB and run migrations:
```bash
createdb <database>
sqlx migrate run
```

Setup config at `config/config.json`, see [example](/config/config.example.json).

Run the app:
```bash
cargo run --release
```