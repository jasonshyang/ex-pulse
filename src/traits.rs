use tokio::runtime::Runtime;

use crate::{
    config::{AdapterConfig, StorageConfig},
    models,
};

pub trait Adapter: Sized {
    /// The Subscription type required by the adapter
    type Sub: Subscription;

    fn connect(config: AdapterConfig, rt: &Runtime) -> anyhow::Result<Self>;

    fn exchange(&self) -> models::Exchange;

    fn market(&self) -> models::Market;

    fn pull(&mut self) -> anyhow::Result<Vec<models::Event>>;

    fn shutdown(self, rt: &Runtime);
}

pub trait Storage: Sized {
    fn connect(config: StorageConfig, rt: &Runtime) -> anyhow::Result<Self>;

    fn store(&self, events: Vec<models::Event>) -> anyhow::Result<()>;
}

pub trait Subscription {
    type Request: serde::Serialize + Send + 'static;

    type Response: serde::de::DeserializeOwned + std::fmt::Debug + Send + 'static;

    fn subscribe_trades(pair: &models::Pair) -> Self::Request;

    fn subscribe_book(pair: &models::Pair) -> Self::Request;
}
