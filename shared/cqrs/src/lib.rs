use anyhow::Result;
use async_trait::async_trait;
use std::any::Any;
use std::collections::HashMap;
use std::sync::{Arc, Mutex};

// --- Command ---

pub trait Command: Send + Sync + 'static {}

#[async_trait]
pub trait CommandHandler<C: Command>: Send + Sync {
    async fn handle(&self, command: C) -> Result<()>;
}

// --- Query ---

pub trait Query: Send + Sync + 'static {}

#[async_trait]
pub trait QueryHandler<Q: Query, R>: Send + Sync {
    async fn handle(&self, query: Q) -> Result<R>;
}

// --- Bus ---

#[async_trait]
pub trait CommandBus: Send + Sync {
    async fn dispatch<C: Command>(&self, command: C) -> Result<()>;
}

// --- Memory Implementation ---

// 内部辅助 Trait，用于擦除具体 Command 类型
#[async_trait]
trait HandlerWrapper: Send + Sync {
    async fn handle_boxed(&self, command: Box<dyn Any + Send>) -> Result<()>;
}

struct ConcreteHandlerWrapper<C, H> {
    handler: H,
    _phantom: std::marker::PhantomData<C>,
}

#[async_trait]
impl<C: Command, H: CommandHandler<C> + Send + Sync> HandlerWrapper
    for ConcreteHandlerWrapper<C, H>
{
    async fn handle_boxed(&self, command: Box<dyn Any + Send>) -> Result<()> {
        let command = *command
            .downcast::<C>()
            .map_err(|_| anyhow::anyhow!("Invalid command type"))?;
        self.handler.handle(command).await
    }
}

pub struct InMemoryCommandBus {
    // 使用 Arc<dyn HandlerWrapper> 允许克隆并跨越 await 边界
    handlers: Arc<Mutex<HashMap<std::any::TypeId, Arc<dyn HandlerWrapper>>>>,
}

impl Default for InMemoryCommandBus {
    fn default() -> Self {
        Self {
            handlers: Arc::new(Mutex::new(HashMap::new())),
        }
    }
}

impl InMemoryCommandBus {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn register<C: Command, H: CommandHandler<C> + 'static>(&self, handler: H) {
        let mut map = self.handlers.lock().unwrap();
        map.insert(
            std::any::TypeId::of::<C>(),
            Arc::new(ConcreteHandlerWrapper {
                handler,
                _phantom: std::marker::PhantomData,
            }),
        );
    }
}

#[async_trait]
impl CommandBus for InMemoryCommandBus {
    async fn dispatch<C: Command>(&self, command: C) -> Result<()> {
        let handler = {
            let map = self.handlers.lock().unwrap();
            map.get(&std::any::TypeId::of::<C>()).cloned() // 克隆 Arc，增加引用计数，释放锁
        };

        let handler =
            handler.ok_or_else(|| anyhow::anyhow!("Handler not found for command type"))?;

        // 在锁外执行
        handler.handle_boxed(Box::new(command)).await
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicI32, Ordering};

    struct TestCommand {
        val: i32,
    }
    impl Command for TestCommand {}

    struct TestHandler {
        counter: Arc<AtomicI32>,
    }

    #[async_trait]
    impl CommandHandler<TestCommand> for TestHandler {
        async fn handle(&self, cmd: TestCommand) -> Result<()> {
            self.counter.fetch_add(cmd.val, Ordering::SeqCst);
            Ok(())
        }
    }

    #[tokio::test]
    async fn test_bus_dispatch() {
        let counter = Arc::new(AtomicI32::new(0));
        let bus = InMemoryCommandBus::new();

        bus.register(TestHandler {
            counter: counter.clone(),
        });

        bus.dispatch(TestCommand { val: 10 }).await.unwrap();
        bus.dispatch(TestCommand { val: 5 }).await.unwrap();

        assert_eq!(counter.load(Ordering::SeqCst), 15);
    }
}
