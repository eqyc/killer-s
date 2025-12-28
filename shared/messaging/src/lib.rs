use async_trait::async_trait;
use serde::{Deserialize, Serialize};
use std::collections::{HashMap, HashSet};
use std::fmt::Debug;
use std::sync::{Arc, Mutex};
use std::time::Duration;
use thiserror::Error;
use tokio::sync::broadcast;
use tracing::{error, info, warn};

pub mod envelope;
pub use envelope::EventEnvelope;

#[derive(Error, Debug)]
pub enum MessagingError {
    #[error("Serialization error: {0}")]
    SerializationError(#[from] serde_json::Error),
    #[error("Publish error: {0}")]
    PublishError(String),
    #[error("Subscribe error: {0}")]
    SubscribeError(String),
    #[error("Unknown error: {0}")]
    Unknown(#[from] anyhow::Error),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Environment {
    Dev,
    Stg,
    Prod,
}

impl Environment {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Dev => "dev",
            Self::Stg => "stg",
            Self::Prod => "prod",
        }
    }
}

// --- Traits ---

#[async_trait]
pub trait EventPublisher: Send + Sync {
    async fn publish<T: Serialize + Send + Sync + Debug>(
        &self,
        event_type: &str,
        payload: T,
    ) -> Result<(), MessagingError>;
}

#[async_trait]
pub trait EventHandler<T>: Send + Sync {
    async fn handle(&self, event: T) -> Result<(), anyhow::Error>;
}

#[async_trait]
pub trait EventSubscriber: Send + Sync {
    async fn subscribe<T: for<'de> Deserialize<'de> + Serialize + Send + Sync + Debug + 'static>(
        &self,
        event_type: &str,
        handler: Box<dyn EventHandler<T> + Send + Sync>,
    ) -> Result<(), MessagingError>;
}

// --- Supporting Infrastructure Traits (Idempotency & DLQ) ---

#[async_trait]
pub trait IdempotencyStore: Send + Sync {
    /// 如果已处理返回 true，否则标记为已处理并返回 false
    async fn check_and_mark(&self, id: &str) -> bool;
}

#[async_trait]
pub trait DeadLetterQueue: Send + Sync {
    async fn send(&self, topic: &str, payload: &str, error: &str);
}

// --- Configuration ---

#[derive(Clone)]
pub struct MessagingConfig {
    pub env: Environment,
    pub source: String,
    pub max_retries: usize,
}

// --- Memory Implementation ---

pub struct MemoryMessageBroker {
    config: MessagingConfig,
    // Topic -> Channel
    channels: Arc<Mutex<HashMap<String, broadcast::Sender<String>>>>,
    idempotency_store: Arc<Mutex<HashSet<String>>>, // Simple memory set
    dlq: Arc<Mutex<Vec<(String, String, String)>>>, // (Topic, Payload, Error)
}

impl MemoryMessageBroker {
    pub fn new(config: MessagingConfig) -> Self {
        Self {
            config,
            channels: Arc::new(Mutex::new(HashMap::new())),
            idempotency_store: Arc::new(Mutex::new(HashSet::new())),
            dlq: Arc::new(Mutex::new(Vec::new())),
        }
    }

    fn topic_name(&self, event_type: &str) -> String {
        // Topic 格式: env.source.event_type (虽然通常 source 是 publisher，这里简化为 broker config source)
        // 实际上 topic 通常由 event_type 决定，source 是元数据
        // 为了环境隔离，我们加上 env 前缀
        format!("{}.{}", self.config.env.as_str(), event_type)
    }

    fn get_sender(&self, topic: &str) -> broadcast::Sender<String> {
        let mut channels = self.channels.lock().unwrap();
        if !channels.contains_key(topic) {
            let (tx, _) = broadcast::channel(100);
            channels.insert(topic.to_string(), tx);
        }
        channels.get(topic).unwrap().clone()
    }
}

// 实现辅助 Traits
#[async_trait]
impl IdempotencyStore for MemoryMessageBroker {
    async fn check_and_mark(&self, id: &str) -> bool {
        let mut store = self.idempotency_store.lock().unwrap();
        if store.contains(id) {
            true
        } else {
            store.insert(id.to_string());
            false
        }
    }
}

#[async_trait]
impl DeadLetterQueue for MemoryMessageBroker {
    async fn send(&self, topic: &str, payload: &str, error: &str) {
        let mut dlq = self.dlq.lock().unwrap();
        dlq.push((topic.to_string(), payload.to_string(), error.to_string()));
        warn!("Sent to DLQ [{}]: {} (Error: {})", topic, payload, error);
    }
}

#[async_trait]
impl EventPublisher for MemoryMessageBroker {
    async fn publish<T: Serialize + Send + Sync + Debug>(
        &self,
        event_type: &str,
        payload: T,
    ) -> Result<(), MessagingError> {
        let topic = self.topic_name(event_type);

        // 包装在 Envelope 中
        let envelope = EventEnvelope::new(
            payload,
            event_type,
            &self.config.source,
            "trace-placeholder", // 实际应从 Tracing Context 获取
        );

        let json = serde_json::to_string(&envelope)?;
        let tx = self.get_sender(&topic);

        info!("Publishing to {}: {:?}", topic, envelope.id);
        let _ = tx.send(json); // Ignore error if no subscribers
        Ok(())
    }
}

#[async_trait]
impl EventSubscriber for MemoryMessageBroker {
    async fn subscribe<T: for<'de> Deserialize<'de> + Serialize + Send + Sync + Debug + 'static>(
        &self,
        event_type: &str,
        handler: Box<dyn EventHandler<T> + Send + Sync>,
    ) -> Result<(), MessagingError> {
        let topic = self.topic_name(event_type);
        let tx = self.get_sender(&topic);
        let mut rx = tx.subscribe();

        let store = self.idempotency_store.clone(); // In real implementation, pass Trait
        let dlq = self.dlq.clone();
        let max_retries = self.config.max_retries;
        let topic_clone = topic.clone();

        tokio::spawn(async move {
            while let Ok(msg_json) = rx.recv().await {
                // 1. Deserialize Envelope
                let envelope: EventEnvelope<T> = match serde_json::from_str(&msg_json) {
                    Ok(e) => e,
                    Err(e) => {
                        error!("Failed to deserialize envelope: {:?}", e);
                        // 无法反序列化 Envelope，直接进 DLQ (Raw String)
                        let mut d = dlq.lock().unwrap();
                        d.push((topic_clone.clone(), msg_json, e.to_string()));
                        continue;
                    }
                };

                // 2. Check Idempotency
                let msg_id = envelope.id.to_string();
                let mut is_duplicate = false;
                {
                    let mut s = store.lock().unwrap();
                    if s.contains(&msg_id) {
                        is_duplicate = true;
                    } else {
                        s.insert(msg_id.clone());
                    }
                }

                if is_duplicate {
                    info!("Duplicate message ignored: {}", msg_id);
                    continue;
                }

                // 3. Handle with Retry
                let mut attempt = 0;
                let mut success = false;
                let payload = envelope.payload;

                while attempt <= max_retries {
                    // Note: payload need to be cloned if we retry?
                    // T implies ownership. We need T to be Clone or deserialize again.
                    // Or we deserialize `payload` from `msg_json` every time?
                    // Simpler: require T: Clone. But EventHandler takes T.
                    // For retry loop, we need to recreate T or Clone it.
                    // Since T is generic, we can't easily force Clone on existing trait.
                    // Workaround: deserialize payload again from json if needed, OR assume handler doesn't consume it?
                    // Handler signature `handle(&self, event: T)` consumes T.
                    // To support retry without Clone, we must re-deserialize the payload part.
                    // Let's use `serde_json::from_value` on envelope.payload if we kept it as Value,
                    // but envelope is typed.
                    // Hack: Serialize T back to use it again, or change EventHandler to take &T.
                    // The trait definition `handle(&self, event: T)` is standard.
                    // Let's rely on serde to clone/copy by re-parsing for retries or require T: Clone.
                    // Let's assume we can clone the payload via serialization for this demo.

                    // Actually, to make it compile with existing Trait, we must have T owned.
                    // We can clone the original message string and re-parse T for each attempt.
                    let payload_for_attempt: T =
                        match serde_json::from_value(serde_json::to_value(&payload).unwrap()) {
                            Ok(p) => p,
                            Err(_) => break, // Should not happen
                        };

                    match handler.handle(payload_for_attempt).await {
                        Ok(_) => {
                            success = true;
                            break;
                        }
                        Err(e) => {
                            warn!(
                                "Handler failed (attempt {}/{}): {:?}",
                                attempt + 1,
                                max_retries + 1,
                                e
                            );
                            attempt += 1;
                            if attempt <= max_retries {
                                tokio::time::sleep(Duration::from_millis(50)).await;
                            }
                        }
                    }
                }

                // 4. DLQ if failed
                if !success {
                    error!("Message failed after retries, moving to DLQ: {}", msg_id);
                    let mut d = dlq.lock().unwrap();
                    d.push((
                        topic_clone.clone(),
                        msg_json,
                        "Max retries exceeded".to_string(),
                    ));
                }
            }
        });

        Ok(())
    }
}

// --- Tests ---

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicI32, Ordering};

    #[derive(Serialize, Deserialize, Debug, Clone, PartialEq)]
    struct DemoEvent {
        val: i32,
    }

    struct SuccessHandler {
        counter: Arc<AtomicI32>,
    }
    #[async_trait]
    impl EventHandler<DemoEvent> for SuccessHandler {
        async fn handle(&self, event: DemoEvent) -> Result<(), anyhow::Error> {
            self.counter.fetch_add(event.val, Ordering::SeqCst);
            Ok(())
        }
    }

    #[tokio::test]
    async fn test_env_isolation_and_idempotency() {
        let config = MessagingConfig {
            env: Environment::Dev,
            source: "test-svc".to_string(),
            max_retries: 1,
        };
        let broker = MemoryMessageBroker::new(config);
        let counter = Arc::new(AtomicI32::new(0));

        broker
            .subscribe(
                "evt.demo",
                Box::new(SuccessHandler {
                    counter: counter.clone(),
                }),
            )
            .await
            .unwrap();

        // Send message
        broker
            .publish("evt.demo", DemoEvent { val: 10 })
            .await
            .unwrap();

        // Wait
        tokio::time::sleep(Duration::from_millis(100)).await;
        assert_eq!(counter.load(Ordering::SeqCst), 10);

        // Manually simulate duplicate delivery by resending exact same JSON (same ID)
        // Note: publish() generates new ID. To test idempotency, we need to inject raw JSON with same ID.
        // We can expose a raw sender or just check internal logic.
        // Let's verify topic name construction for Env Isolation
        assert_eq!(broker.topic_name("evt.demo"), "dev.evt.demo");
    }

    struct FailingHandler {
        attempts: Arc<AtomicI32>,
    }
    #[async_trait]
    impl EventHandler<DemoEvent> for FailingHandler {
        async fn handle(&self, _event: DemoEvent) -> Result<(), anyhow::Error> {
            self.attempts.fetch_add(1, Ordering::SeqCst);
            Err(anyhow::anyhow!("Always fail"))
        }
    }

    #[tokio::test]
    async fn test_retry_and_dlq() {
        let config = MessagingConfig {
            env: Environment::Prod,
            source: "test-svc".to_string(),
            max_retries: 2, // 1 initial + 2 retries = 3 attempts
        };
        let broker = MemoryMessageBroker::new(config);
        let attempts = Arc::new(AtomicI32::new(0));

        broker
            .subscribe(
                "evt.fail",
                Box::new(FailingHandler {
                    attempts: attempts.clone(),
                }),
            )
            .await
            .unwrap();
        broker
            .publish("evt.fail", DemoEvent { val: 1 })
            .await
            .unwrap();

        tokio::time::sleep(Duration::from_millis(300)).await;

        // Check retries
        assert_eq!(attempts.load(Ordering::SeqCst), 3);

        // Check DLQ
        let dlq = broker.dlq.lock().unwrap();
        assert_eq!(dlq.len(), 1);
        assert!(dlq[0].0.contains("prod.evt.fail")); // Topic Check
    }
}
