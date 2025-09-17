use sqlx::{Pool, Postgres};
use tokio::{sync::mpsc, task::JoinHandle};
use tokio_util::sync::CancellationToken;

use crate::{
    config::StorageConfig,
    models::{Asset, Book, Event, Exchange, Market, Side, Trade},
    traits::Storage,
};

pub struct PostgresStorage {
    event_tx: mpsc::UnboundedSender<Vec<Event>>,
    handle: JoinHandle<anyhow::Result<()>>,
    shutdown: CancellationToken,
}

impl Storage for PostgresStorage {
    fn connect(config: StorageConfig, rt: &tokio::runtime::Runtime) -> anyhow::Result<Self> {
        let (event_tx, mut event_rx) = mpsc::unbounded_channel();
        let shutdown = CancellationToken::new();

        let shutdown_signal = shutdown.clone();
        let handle = rt.spawn(async move {
            let mut buffer = Vec::new();
            let pool = match Pool::<Postgres>::connect(&config.url).await {
                Ok(pool) => pool,
                Err(e) => {
                    tracing::error!("Failed to connect to Postgres: {}", e);
                    anyhow::bail!("Failed to connect to Postgres: {}", e);
                }
            };

            loop {
                tokio::select! {
                    biased;

                    _ = shutdown_signal.cancelled() => {
                        if !buffer.is_empty() {
                            Self::flush(&pool, &mut buffer).await?;
                        }
                        tracing::info!("Shutdown signal received, stopping Postgres backend.");
                        break;
                    }

                    Some(event) = event_rx.recv() => {
                        buffer.extend(event);
                        if buffer.len() >= config.batch_size {
                            Self::flush(&pool, &mut buffer).await?;
                        }
                    }
                }
            }
            Ok(())
        });

        Ok(Self {
            event_tx,
            handle,
            shutdown,
        })
    }

    fn store(&self, events: Vec<Event>) -> anyhow::Result<()> {
        self.event_tx.send(events)?;
        Ok(())
    }
}

impl PostgresStorage {
    async fn flush(pool: &Pool<Postgres>, buffer: &mut Vec<Event>) -> anyhow::Result<()> {
        let mut tx = pool.begin().await?;
        for event in buffer.drain(..) {
            match event {
                Event::Trade(trade) => Self::insert_trade(&mut tx, trade).await?,
                Event::Book(book) => Self::insert_book(&mut tx, book).await?,
            }
        }
        tx.commit().await?;
        Ok(())
    }

    pub async fn shutdown(self) {
        self.shutdown.cancel();
        if let Err(e) = self.handle.await {
            tracing::error!("Adapter task join error: {}", e);
        }
    }

    pub fn shutdown_sync(self) {
        self.shutdown.cancel();
    }

    async fn insert_trade(
        tx: &mut sqlx::Transaction<'_, sqlx::Postgres>,
        trade: Trade,
    ) -> anyhow::Result<()> {
        sqlx::query!(
            r#"
            INSERT INTO trades (
                base_asset, quote_asset, exchange,
                market, price, size, side, ts
            )
            VALUES (
                $1::asset_type, $2::asset_type, $3::exchange_type,
                $4::market_type, $5, $6, $7::side_type, $8
            )
            "#,
            trade.pair.base as Asset,
            trade.pair.quote as Asset,
            trade.exchange as Exchange,
            trade.market as Market,
            trade.price,
            trade.size,
            trade.side as Side,
            trade.timestamp
        )
        .execute(&mut **tx)
        .await?;

        Ok(())
    }

    async fn insert_book(
        tx: &mut sqlx::Transaction<'_, sqlx::Postgres>,
        book: Book,
    ) -> anyhow::Result<()> {
        sqlx::query!(
            r#"
            INSERT INTO books (
                base_asset, quote_asset, exchange,
                market, best_bid, best_ask,
                best_bid_size, best_ask_size, ts
            )
            VALUES (
                $1::asset_type, $2::asset_type, $3::exchange_type,
                $4::market_type, $5, $6,
                $7, $8, $9
            )
            "#,
            book.pair.base as Asset,
            book.pair.quote as Asset,
            book.exchange as Exchange,
            book.market as Market,
            book.best_bid,
            book.best_ask,
            book.best_bid_size,
            book.best_ask_size,
            book.timestamp
        )
        .execute(&mut **tx)
        .await?;

        Ok(())
    }
}
