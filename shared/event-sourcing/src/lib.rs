use async_trait::async_trait;
use serde::Serialize;
use std::fmt::Debug;
use thiserror::Error;

#[derive(Error, Debug)]
pub enum EventStoreError {
    #[error("Optimistic concurrency control error: expected version {expected}, got {actual}")]
    ConcurrencyError { expected: i64, actual: i64 },
    #[error("Serialization error: {0}")]
    SerializationError(#[from] serde_json::Error),
    #[error("Unknown error: {0}")]
    Unknown(#[from] anyhow::Error),
}

// 移除了 Serialize/Deserialize 约束，使其更灵活，但在 append 时会加上 Serialize 约束
pub trait DomainEvent: Send + Sync + Debug + 'static {
    fn event_type(&self) -> &'static str;
}

#[derive(Debug, Clone)]
pub struct RecordedEvent {
    pub stream_id: String,
    pub stream_version: i64,
    pub event_type: String,
    pub payload: Vec<u8>,
    pub created_at: chrono::DateTime<chrono::Utc>,
}

#[async_trait]
pub trait EventStore: Send + Sync {
    async fn load(&self, stream_id: &str) -> Result<Vec<RecordedEvent>, EventStoreError>;

    // 使用泛型 E，要求实现 Serialize
    async fn append<E: DomainEvent + Serialize + Send + Sync>(
        &self,
        stream_id: &str,
        events: Vec<&E>,
        expected_version: i64,
    ) -> Result<(), EventStoreError>;
}

// --- Memory Implementation ---

use std::collections::HashMap;
use std::sync::{Arc, Mutex};

type EventStream = (i64, Vec<RecordedEvent>);
type EventStreams = HashMap<String, EventStream>;

#[derive(Default)]
pub struct MemoryEventStore {
    // StreamID -> (CurrentVersion, Events)
    streams: Arc<Mutex<EventStreams>>,
}

impl MemoryEventStore {
    pub fn new() -> Self {
        Self::default()
    }
}

#[async_trait]
impl EventStore for MemoryEventStore {
    async fn load(&self, stream_id: &str) -> Result<Vec<RecordedEvent>, EventStoreError> {
        let streams = self.streams.lock().unwrap();
        if let Some((_, events)) = streams.get(stream_id) {
            Ok(events.clone())
        } else {
            Ok(Vec::new())
        }
    }

    async fn append<E: DomainEvent + Serialize + Send + Sync>(
        &self,
        stream_id: &str,
        events: Vec<&E>,
        expected_version: i64,
    ) -> Result<(), EventStoreError> {
        let mut streams = self.streams.lock().unwrap();

        let entry = streams
            .entry(stream_id.to_string())
            .or_insert((0, Vec::new()));
        let (current_version, stream_events) = entry;

        if *current_version != expected_version {
            return Err(EventStoreError::ConcurrencyError {
                expected: expected_version,
                actual: *current_version,
            });
        }

        let mut new_version = *current_version;
        for event in events {
            new_version += 1;
            let payload = serde_json::to_vec(event)?;
            stream_events.push(RecordedEvent {
                stream_id: stream_id.to_string(),
                stream_version: new_version,
                event_type: event.event_type().to_string(),
                payload,
                created_at: chrono::Utc::now(),
            });
        }

        *current_version = new_version;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde::Deserialize;

    #[derive(Serialize, Deserialize, Debug, PartialEq)]
    struct UserCreated {
        name: String,
    }
    impl DomainEvent for UserCreated {
        fn event_type(&self) -> &'static str {
            "UserCreated"
        }
    }

    #[derive(Serialize, Deserialize, Debug, PartialEq)]
    struct UserRenamed {
        new_name: String,
    }
    impl DomainEvent for UserRenamed {
        fn event_type(&self) -> &'static str {
            "UserRenamed"
        }
    }

    #[tokio::test]
    async fn test_append_and_load() {
        let store = MemoryEventStore::new();
        let stream_id = "user-1";

        let event1 = UserCreated {
            name: "Alice".to_string(),
        };
        store.append(stream_id, vec![&event1], 0).await.unwrap();

        let loaded = store.load(stream_id).await.unwrap();
        assert_eq!(loaded.len(), 1);

        let loaded_event: UserCreated = serde_json::from_slice(&loaded[0].payload).unwrap();
        assert_eq!(loaded_event, event1);
    }

    #[tokio::test]
    async fn test_concurrency_error() {
        let store = MemoryEventStore::new();
        let stream_id = "user-concurrency";

        let event1 = UserCreated {
            name: "Bob".to_string(),
        };
        store.append(stream_id, vec![&event1], 0).await.unwrap();

        // 使用 UserRenamed 消除警告
        let event2 = UserRenamed {
            new_name: "Bobby".to_string(),
        };
        let result = store.append(stream_id, vec![&event2], 0).await;

        assert!(matches!(
            result,
            Err(EventStoreError::ConcurrencyError {
                expected: 0,
                actual: 1
            })
        ));

        // Correct append (expecting 1 -> 2)
        store.append(stream_id, vec![&event2], 1).await.unwrap();
        let loaded = store.load(stream_id).await.unwrap();
        assert_eq!(loaded.len(), 2);
    }
}
