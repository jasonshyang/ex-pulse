use anyhow::Result;
use futures_util::{SinkExt as _, StreamExt as _};
use tokio::{runtime::Runtime, sync::mpsc, task::JoinHandle};
use tokio_tungstenite::tungstenite;
use tokio_util::sync::CancellationToken;
use tracing::{debug, error, info};

use crate::{models::Pair, traits::Subscription};

pub struct WebSocket<S: Subscription> {
    request_tx: mpsc::UnboundedSender<S::Request>,
    message_rx: mpsc::UnboundedReceiver<S::Response>,
    handle: JoinHandle<()>,
    shutdown: CancellationToken,
}

impl<S: Subscription> WebSocket<S> {
    pub fn connect(endpoint: impl Into<String>, rt: &Runtime) -> anyhow::Result<Self> {
        let (req_tx, req_rx) = mpsc::unbounded_channel();
        let (msg_tx, msg_rx) = mpsc::unbounded_channel();
        let shutdown = CancellationToken::new();
        let endpoint = endpoint.into();

        let shutdown_signal = shutdown.clone();
        let handle = rt.spawn(async move {
            if let Err(e) = connect_ws::<S>(endpoint, req_rx, msg_tx, shutdown_signal).await {
                tracing::error!("WebSocket connection error: {}", e);
            }
        });

        Ok(Self {
            request_tx: req_tx,
            message_rx: msg_rx,
            shutdown,
            handle,
        })
    }

    pub fn pull(&mut self) -> Vec<S::Response> {
        let mut events = Vec::new();
        while let Ok(msg) = self.message_rx.try_recv() {
            events.push(msg);
        }
        events
    }

    pub fn subscribe_trade(&self, pair: &Pair) -> anyhow::Result<()> {
        let request = S::subscribe_trades(pair);

        self.request_tx.send(request).map_err(|_| {
            anyhow::anyhow!("Failed to send trade subscription request, channel closed")
        })?;

        Ok(())
    }

    pub fn subscribe_book(&self, pair: &Pair) -> anyhow::Result<()> {
        let request = S::subscribe_book(pair);

        self.request_tx.send(request).map_err(|_| {
            anyhow::anyhow!("Failed to send trade subscription request, channel closed")
        })?;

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
}

pub async fn connect_ws<S: Subscription>(
    url: impl Into<String>,
    mut request_rx: mpsc::UnboundedReceiver<S::Request>,
    message_tx: mpsc::UnboundedSender<S::Response>,
    shutdown: CancellationToken,
) -> Result<()> {
    let url = url.into();
    info!("Connecting to WebSocket at {}", url);

    let (socket, _) = tokio_tungstenite::connect_async(url).await?;

    info!("WebSocket connection established");

    let (mut ws_write, mut ws_read) = socket.split();
    let (ws_tx, mut ws_rx) = mpsc::unbounded_channel::<tungstenite::Message>();

    let writer_shutdown = shutdown.clone();
    tokio::spawn(async move {
        loop {
            tokio::select! {
                biased;
                _ = writer_shutdown.cancelled() => {
                    info!("WebSocket write task shutting down");
                    break;
                },
                Some(msg) = ws_rx.recv() => {
                    if let Err(e) = ws_write.send(msg).await {
                        error!("WebSocket send error: {}", e);
                        break;
                    }
                },
            }
        }

        info!("WebSocket write task exited");
        writer_shutdown.cancel();
    });

    loop {
        tokio::select! {
            biased;
            _ = shutdown.cancelled() => {
                info!("WebSocket connection task shutting down");
                break;
            },
            Some(req) = request_rx.recv() => {
                let msg = serde_json::to_string(&req).unwrap();
                let _ = ws_tx.send(tungstenite::Message::Text(msg.into()));

            },
            incoming_msg = ws_read.next() => match incoming_msg {
                Some(Ok(tungstenite::Message::Text(text))) => {
                    let msg: S::Response = match serde_json::from_str(&text) {
                        Ok(msg) => msg,
                        Err(e) => {
                            error!("Failed to deserialize message: {}", e);
                            error!("Original Message: {}", text);
                            continue;
                        }
                    };

                    match message_tx.send(msg) {
                        Ok(_) => {},
                        Err(e) => {
                            error!("Failed to send message to channel: {}", e);
                            break;
                        }
                    }
                },
                Some(Ok(tungstenite::Message::Ping(ping))) => {
                    debug!("Received Ping, sending Pong");
                    let _ = ws_tx.send(tungstenite::Message::Pong(ping));
                },
                Some(Ok(tungstenite::Message::Pong(_))) => {},
                Some(Ok(tungstenite::Message::Close(_))) => {
                    error!("WebSocket closed by server");
                    break;
                }
                Some(Ok(msg)) => {
                    error!("Received unexpected WebSocket message: {:?}", msg);
                }
                Some(Err(e)) => {
                    error!("WebSocket receive error: {}", e);
                    break;
                }
                None => {
                    error!("WebSocket stream ended");
                    break;
                }
            }

        }
    }
    shutdown.cancel();

    info!("WebSocket connection task exited");
    Ok(())
}

#[cfg(test)]
mod test_websocket {
    use super::*;
    use crate::models::{Asset, BinanceMessage, BinanceSubscription};
    use tokio::runtime::Runtime;

    #[test]
    fn test_binance_websocket_connection() {
        let rt = Runtime::new().unwrap();
        let mut websocket =
            WebSocket::<BinanceSubscription>::connect("wss://stream.binance.com:9443/ws", &rt)
                .unwrap();

        websocket
            .subscribe_book(&Pair::new(Asset::BTC, Asset::USDT))
            .unwrap();
        websocket
            .subscribe_trade(&Pair::new(Asset::BTC, Asset::USDT))
            .unwrap();

        let message_count = 10;
        let mut received_messages = 0;
        while received_messages < message_count {
            let messages = websocket.pull();
            for msg in messages {
                match msg {
                    BinanceMessage::Trade(trade) => {
                        println!("Trade: {:?}", trade);
                    }
                    BinanceMessage::Book(book) => {
                        println!("Book: {:?}", book);
                    }
                    BinanceMessage::Acknowledge(ack) => {
                        println!("Ack: {:?}", ack);
                    }
                }
                received_messages += 1;
            }
            std::thread::sleep(std::time::Duration::from_millis(100));
        }
    }
}
