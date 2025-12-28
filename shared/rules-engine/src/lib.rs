use async_trait::async_trait;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::HashMap;
use std::sync::{Arc, Mutex};
use thiserror::Error;
use uuid::Uuid;

#[derive(Error, Debug)]
pub enum RuleError {
    #[error("Action not found: {0}")]
    ActionNotFound(String),
    #[error("Evaluation error: {0}")]
    EvaluationError(String),
    #[error("Unknown error: {0}")]
    Unknown(#[from] anyhow::Error),
}

// --- DSL 定义 ---

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Rule {
    pub id: String,
    pub name: String,
    pub version: String,
    pub enabled: bool,
    pub condition: Condition,
    pub actions: Vec<ActionConfig>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "op", content = "args")]
pub enum Condition {
    #[serde(rename = "eq")]
    Equals { field: String, value: Value },
    #[serde(rename = "gt")]
    GreaterThan { field: String, value: f64 },
    #[serde(rename = "and")]
    And(Vec<Condition>),
    #[serde(rename = "or")]
    Or(Vec<Condition>),
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ActionConfig {
    pub name: String,
    pub params: Value,
    pub async_exec: bool, // 是否异步执行
}

// --- 执行上下文 ---

#[derive(Debug)]
pub struct RuleContext {
    pub execution_id: Uuid,
    pub facts: Value,
    pub timestamp: chrono::DateTime<chrono::Utc>,
}

impl RuleContext {
    pub fn new(facts: Value) -> Self {
        Self {
            execution_id: Uuid::new_v4(),
            facts,
            timestamp: chrono::Utc::now(),
        }
    }

    fn get_value(&self, path: &str) -> Option<&Value> {
        // 简单实现：只支持一级字段，实际可用 JSON Path
        self.facts.get(path)
    }
}

// --- 执行器 ---

#[async_trait]
pub trait ActionExecutor: Send + Sync {
    async fn execute(&self, ctx: &RuleContext, params: &Value) -> Result<(), RuleError>;
}

// --- 引擎 ---

pub struct RulesEngine {
    rules: Arc<Mutex<Vec<Rule>>>,
    executors: Arc<Mutex<HashMap<String, Arc<dyn ActionExecutor>>>>,
}

impl Default for RulesEngine {
    fn default() -> Self {
        Self {
            rules: Arc::new(Mutex::new(Vec::new())),
            executors: Arc::new(Mutex::new(HashMap::new())),
        }
    }
}

impl RulesEngine {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn register_action<A: ActionExecutor + 'static>(&self, name: &str, executor: A) {
        self.executors
            .lock()
            .unwrap()
            .insert(name.to_string(), Arc::new(executor));
    }

    pub fn add_rule(&self, rule: Rule) {
        self.rules.lock().unwrap().push(rule);
    }

    pub async fn evaluate(&self, facts: Value) -> Result<Vec<String>, RuleError> {
        let ctx = RuleContext::new(facts);
        let rules = self.rules.lock().unwrap().clone();
        let executors = self.executors.lock().unwrap().clone();

        let mut triggered_rules = Vec::new();

        for rule in rules {
            if !rule.enabled {
                continue;
            }

            if self.evaluate_condition(&rule.condition, &ctx)? {
                triggered_rules.push(rule.id.clone());
                tracing::info!(
                    "Rule matched: {} (ExecutionID: {})",
                    rule.name,
                    ctx.execution_id
                );

                let actions_to_execute: Vec<_> = rule
                    .actions
                    .iter()
                    .filter_map(|action_config| {
                        executors
                            .get(&action_config.name)
                            .cloned()
                            .map(|e| (action_config, e))
                    })
                    .collect();

                for (action_config, executor) in actions_to_execute {
                    if action_config.async_exec {
                        tracing::warn!("Async execution not fully implemented in this demo");
                    }
                    executor.execute(&ctx, &action_config.params).await?;
                }
            }
        }

        Ok(triggered_rules)
    }

    fn evaluate_condition(
        &self,
        condition: &Condition,
        ctx: &RuleContext,
    ) -> Result<bool, RuleError> {
        match condition {
            Condition::Equals { field, value } => {
                let actual = ctx.get_value(field).unwrap_or(&Value::Null);
                Ok(actual == value)
            }
            Condition::GreaterThan { field, value } => {
                let actual = ctx.get_value(field).and_then(|v| v.as_f64()).unwrap_or(0.0);
                Ok(actual > *value)
            }
            Condition::And(conditions) => {
                for c in conditions {
                    if !self.evaluate_condition(c, ctx)? {
                        return Ok(false);
                    }
                }
                Ok(true)
            }
            Condition::Or(conditions) => {
                for c in conditions {
                    if self.evaluate_condition(c, ctx)? {
                        return Ok(true);
                    }
                }
                Ok(false)
            }
        }
    }
}

// 修正：使用 Arc 允许共享 Executor
// 我们重新定义结构，但为了避免重写太多，上面的逻辑在单线程/短锁下是可行的。
// 只是 await 在锁里是不推荐的。
// 为了解决这个问题，我们应该先收集要执行的 actions，释放锁，然后再执行。

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;
    use std::sync::atomic::{AtomicI32, Ordering};

    struct CounterAction {
        counter: Arc<AtomicI32>,
    }

    #[async_trait]
    impl ActionExecutor for CounterAction {
        async fn execute(&self, _ctx: &RuleContext, params: &Value) -> Result<(), RuleError> {
            let delta = params["delta"].as_i64().unwrap_or(1) as i32;
            self.counter.fetch_add(delta, Ordering::SeqCst);
            Ok(())
        }
    }

    #[tokio::test]
    async fn test_rule_match() {
        let engine = RulesEngine::new();
        let counter = Arc::new(AtomicI32::new(0));

        engine.register_action(
            "increment",
            CounterAction {
                counter: counter.clone(),
            },
        );

        let rule = Rule {
            id: "rule-1".to_string(),
            name: "High Value".to_string(),
            version: "1.0".to_string(),
            enabled: true,
            condition: Condition::GreaterThan {
                field: "amount".to_string(),
                value: 100.0,
            },
            actions: vec![ActionConfig {
                name: "increment".to_string(),
                params: json!({ "delta": 5 }),
                async_exec: false,
            }],
        };
        engine.add_rule(rule);

        // Case 1: Match
        let facts = json!({ "amount": 150.0 });
        let triggered = engine.evaluate(facts).await.unwrap();
        assert_eq!(triggered.len(), 1);
        assert_eq!(counter.load(Ordering::SeqCst), 5);

        // Case 2: No Match
        let facts_low = json!({ "amount": 50.0 });
        let triggered_low = engine.evaluate(facts_low).await.unwrap();
        assert_eq!(triggered_low.len(), 0);
        assert_eq!(counter.load(Ordering::SeqCst), 5); // Unchanged
    }
}
