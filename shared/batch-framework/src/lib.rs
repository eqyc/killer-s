use anyhow::Result;
use async_trait::async_trait;
use tokio_cron_scheduler::{Job, JobScheduler};
use tracing::{error, info};

#[async_trait]
pub trait BatchJob: Send + Sync {
    fn name(&self) -> &str;
    async fn execute(&self) -> Result<()>;
}

pub struct BatchScheduler {
    scheduler: JobScheduler,
}

impl BatchScheduler {
    pub async fn new() -> Result<Self> {
        let scheduler = JobScheduler::new().await?;
        Ok(Self { scheduler })
    }

    pub async fn register_job<J: BatchJob + 'static + Clone>(
        &self,
        schedule: &str,
        job: J,
    ) -> Result<()> {
        let job_name = job.name().to_string();
        let job_clone = job.clone();

        // 创建定时任务
        let job_instance = Job::new_async(schedule, move |_uuid, _l| {
            let job = job_clone.clone();
            let name = job_name.clone();
            Box::pin(async move {
                info!("Starting batch job: {}", name);
                match job.execute().await {
                    Ok(_) => info!("Batch job finished successfully: {}", name),
                    Err(e) => error!("Batch job failed: {}: {:?}", name, e),
                }
            })
        })?;

        self.scheduler.add(job_instance).await?;

        // 保存引用（可选，如果需要管理）
        // self.jobs.lock().await.push(Box::new(job));
        Ok(())
    }

    pub async fn start(&self) -> Result<()> {
        self.scheduler.start().await?;
        Ok(())
    }

    // 手动运行一次，用于测试或触发
    pub async fn run_once(&self, job: &dyn BatchJob) -> Result<()> {
        info!("Manually running batch job: {}", job.name());
        job.execute().await
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::Arc;
    use std::sync::atomic::{AtomicI32, Ordering};

    #[derive(Clone)]
    struct TestJob {
        counter: Arc<AtomicI32>,
    }

    #[async_trait]
    impl BatchJob for TestJob {
        fn name(&self) -> &str {
            "TestJob"
        }
        async fn execute(&self) -> Result<()> {
            self.counter.fetch_add(1, Ordering::SeqCst);
            Ok(())
        }
    }

    #[tokio::test]
    async fn test_scheduler_run_once() {
        let counter = Arc::new(AtomicI32::new(0));
        let job = TestJob {
            counter: counter.clone(),
        };
        let scheduler = BatchScheduler::new().await.unwrap();

        scheduler.run_once(&job).await.unwrap();

        assert_eq!(counter.load(Ordering::SeqCst), 1);
    }

    // 集成测试：注册并等待调度执行比较慢，通常在单元测试中只测 execute 逻辑，或用 run_once
}
