use std::sync::{atomic::{AtomicBool, Ordering}, Arc};

use tokio::runtime::Runtime;

use crate::{adapters::ExchangeAdapter, config::Config, traits::Storage};

pub struct Runner {
    config: Config,
    runtime: Runtime,
    running: Arc<AtomicBool>,
}

impl Runner {
    pub fn new(config: Config) -> Self {
        let runtime = tokio::runtime::Builder::new_multi_thread()
            .worker_threads(config.threads)
            .enable_all()
            .build()
            .expect("Failed to create Tokio runtime");

        Self {
            config,
            runtime,
            running: Arc::new(AtomicBool::new(false)),
        }
    }

    pub fn is_running(&self) -> bool {
        self.running.load(Ordering::SeqCst)
    }

    pub fn shutdown(&self) {
        self.running.store(false, Ordering::SeqCst);
    }

    pub fn shutdown_handle(&self) -> Arc<AtomicBool> {
        Arc::clone(&self.running)
    }

    pub fn run<S: Storage>(&self) -> anyhow::Result<()> {
        let storage = S::connect(self.config.storage.clone(), &self.runtime)?;

        let mut adapters = self.config.adapters
            .iter()
            .map(|adapter_config| ExchangeAdapter::connect(adapter_config.clone(), &self.runtime))
            .collect::<anyhow::Result<Vec<ExchangeAdapter>>>()?;

        self.running.store(true, Ordering::SeqCst);
        while self.is_running() {
            for adapter in &mut adapters {
                let events = match adapter.pull() {
                    Ok(events) => events,
                    Err(e) => {
                        tracing::error!(
                            "Error pulling events from adapter {:?}: {:?}",
                            adapter.exchange(),
                            e
                        );
                        anyhow::bail!("Adapter pull error");
                    }
                };

                if let Err(e) = storage.store(events) {
                    tracing::error!(
                        "Error storing events from adapter {:?}: {:?}",
                        adapter.exchange(),
                        e
                    );
                    anyhow::bail!("Storage error");
                }
            }

            std::thread::sleep(std::time::Duration::from_millis(self.config.interval));
        }

        for adapter in adapters {
            adapter.shutdown(&self.runtime);
        }

        Ok(())
    }
}