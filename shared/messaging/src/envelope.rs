use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EventEnvelope<T> {
    pub id: Uuid,
    pub event_type: String,
    pub occurred_at: DateTime<Utc>,
    pub source: String,
    pub payload: T,
    pub schema_version: String,
    pub trace_id: String,
}

impl<T> EventEnvelope<T> {
    pub fn new(
        payload: T,
        event_type: impl Into<String>,
        source: impl Into<String>,
        trace_id: impl Into<String>,
    ) -> Self {
        Self {
            id: Uuid::new_v4(),
            event_type: event_type.into(),
            occurred_at: Utc::now(),
            source: source.into(),
            payload,
            schema_version: "v1".to_string(), // 默认为 v1，应支持配置
            trace_id: trace_id.into(),
        }
    }
}
