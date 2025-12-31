//! 仓库订单聚合根
//!
//! 仓库订单管理的核心聚合。
//! 封装了仓库任务执行的所有业务规则和不变式。
//!
//! # 主要功能
//! - 创建和管理仓库订单
//! - 管理仓库任务
//! - 任务确认
//! - 状态流转

use chrono::{NaiveDateTime, Utc};
use serde::{Deserialize, Serialize};
use thiserror::Error;
use uuid::Uuid;

use crate::domain::value_objects::Quantity;

/// 仓库订单错误
#[derive(Error, Debug)]
pub enum WarehouseOrderError {
    /// 状态无效
    #[error("仓库订单状态无效: {0}")]
    InvalidStatus(String),
    /// 无效的状态转换
    #[error("无效的状态转换: 从 {from:?} 到 {to:?}")]
    InvalidStatusTransition {
        from: WarehouseTaskStatus,
        to: WarehouseTaskStatus,
    },
    /// 任务未找到
    #[error("任务未找到: {0}")]
    TaskNotFound(i32),
    /// 无任务
    #[error("仓库订单必须至少有一个任务")]
    NoTasks,
    /// 任务已确认
    #[error("任务已确认")]
    TaskAlreadyConfirmed,
    /// 任务已取消
    #[error("任务已取消")]
    TaskCancelled,
    /// 版本冲突
    #[error("版本冲突: 期望版本 {expected}，实际版本 {actual}")]
    VersionConflict { expected: i64, actual: i64 },
}

/// 仓库任务状态
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum WarehouseTaskStatus {
    /// 未指定
    Unspecified,
    /// 开放
    Open,
    /// 已确认
    Confirmed,
    /// 已取消
    Canceled,
}

impl Default for WarehouseTaskStatus {
    fn default() -> Self {
        Self::Open
    }
}

impl WarehouseTaskStatus {
    /// 是否可执行
    pub fn is_executable(&self) -> bool {
        matches!(self, Self::Open)
    }

    /// 是否已完成
    pub fn is_completed(&self) -> bool {
        matches!(self, Self::Confirmed | Self::Canceled)
    }
}

/// 仓库任务
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WarehouseTask {
    /// 任务号
    task_number: i32,
    /// 源仓位
    source_bin: Option<String>,
    /// 目标仓位
    destination_bin: String,
    /// 物料ID
    material_id: Uuid,
    /// 数量
    quantity: Quantity,
    /// HU编号
    hu_number: Option<String>,
    /// 任务状态
    status: WarehouseTaskStatus,
    /// 确认时间
    confirmed_at: Option<NaiveDateTime>,
    /// 确认人
    confirmed_by: Option<String>,
}

impl WarehouseTask {
    /// 创建新的仓库任务
    #[allow(clippy::too_many_arguments)]
    pub fn new(
        task_number: i32,
        source_bin: Option<String>,
        destination_bin: impl Into<String>,
        material_id: Uuid,
        quantity: Quantity,
        hu_number: Option<String>,
    ) -> Self {
        Self {
            task_number,
            source_bin,
            destination_bin: destination_bin.into(),
            material_id,
            quantity,
            hu_number,
            status: WarehouseTaskStatus::Open,
            confirmed_at: None,
            confirmed_by: None,
        }
    }

    pub fn task_number(&self) -> i32 {
        self.task_number
    }

    pub fn source_bin(&self) -> Option<&str> {
        self.source_bin.as_deref()
    }

    pub fn destination_bin(&self) -> &str {
        &self.destination_bin
    }

    pub fn material_id(&self) -> Uuid {
        self.material_id
    }

    pub fn quantity(&self) -> &Quantity {
        &self.quantity
    }

    pub fn hu_number(&self) -> Option<&str> {
        self.hu_number.as_deref()
    }

    pub fn status(&self) -> WarehouseTaskStatus {
        self.status
    }

    pub fn confirmed_at(&self) -> Option<NaiveDateTime> {
        self.confirmed_at
    }

    pub fn confirmed_by(&self) -> Option<&str> {
        self.confirmed_by.as_deref()
    }

    /// 确认任务
    pub fn confirm(&mut self, confirmed_by: impl Into<String>) -> Result<(), WarehouseOrderError> {
        if self.status != WarehouseTaskStatus::Open {
            return Err(WarehouseOrderError::InvalidStatusTransition {
                from: self.status,
                to: WarehouseTaskStatus::Confirmed,
            });
        }

        self.status = WarehouseTaskStatus::Confirmed;
        self.confirmed_at = Some(Utc::now().naive_utc());
        self.confirmed_by = Some(confirmed_by.into());
        Ok(())
    }

    /// 取消任务
    pub fn cancel(&mut self) -> Result<(), WarehouseOrderError> {
        if self.status == WarehouseTaskStatus::Confirmed {
            return Err(WarehouseOrderError::TaskAlreadyConfirmed);
        }
        if self.status == WarehouseTaskStatus::Canceled {
            return Ok(()); // 已取消，忽略
        }

        self.status = WarehouseTaskStatus::Canceled;
        Ok(())
    }

    /// 是否为上架任务
    pub fn is_putaway(&self) -> bool {
        self.source_bin.is_none()
    }

    /// 是否为移库任务
    pub fn is_transfer(&self) -> bool {
        self.source_bin.is_some()
    }
}

/// 仓库订单聚合根
///
/// 仓库订单包含一组仓库任务，用于执行物料移动。
///
/// # 不变式
/// - 订单编号必须唯一
/// - 必须至少有一个任务
/// - 所有任务确认后订单自动完成
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WarehouseOrder {
    // ========== 标识 ==========
    /// 订单唯一ID
    id: Uuid,
    /// 订单编号
    wo_number: String,
    /// 租户ID
    tenant_id: String,

    // ========== 任务 ==========
    /// 仓库任务列表
    tasks: Vec<WarehouseTask>,

    // ========== 业务信息 ==========
    /// 参考单据（如交货单ID）
    reference_document: Option<String>,
    /// 订单状态
    status: WarehouseTaskStatus,

    // ========== 审计 ==========
    /// 创建时间
    created_at: NaiveDateTime,
    /// 创建人
    created_by: String,
    /// 更新时间
    updated_at: NaiveDateTime,
    /// 更新人
    updated_by: String,

    // ========== 版本控制 ==========
    /// 乐观锁版本号
    version: i64,
}

impl WarehouseOrder {
    // =========================================================================
    // 构造函数
    // =========================================================================

    /// 创建新的仓库订单
    ///
    /// # 参数
    /// * `tenant_id` - 租户ID
    /// * `reference_document` - 参考单据
    /// * `tasks` - 任务列表
    /// * `created_by` - 创建人
    pub fn new(
        tenant_id: impl Into<String>,
        reference_document: Option<String>,
        tasks: Vec<WarehouseTask>,
        created_by: impl Into<String>,
    ) -> Result<Self, WarehouseOrderError> {
        if tasks.is_empty() {
            return Err(WarehouseOrderError::NoTasks);
        }

        let now = Utc::now().naive_utc();
        let created_by = created_by.into();

        Ok(Self {
            id: Uuid::new_v4(),
            wo_number: format!("WO{}", now.timestamp()),
            tenant_id: tenant_id.into(),
            tasks,
            reference_document,
            status: WarehouseTaskStatus::Open,
            created_at: now,
            created_by: created_by.clone(),
            updated_at: now,
            updated_by: created_by,
            version: 1,
        })
    }

    // =========================================================================
    // 访问器方法
    // =========================================================================

    pub fn id(&self) -> Uuid {
        self.id
    }

    pub fn wo_number(&self) -> &str {
        &self.wo_number
    }

    pub fn tenant_id(&self) -> &str {
        &self.tenant_id
    }

    pub fn tasks(&self) -> &[WarehouseTask] {
        &self.tasks
    }

    pub fn reference_document(&self) -> Option<&str> {
        self.reference_document.as_deref()
    }

    pub fn status(&self) -> WarehouseTaskStatus {
        self.status
    }

    pub fn version(&self) -> i64 {
        self.version
    }

    pub fn created_at(&self) -> NaiveDateTime {
        self.created_at
    }

    pub fn updated_at(&self) -> NaiveDateTime {
        self.updated_at
    }

    // =========================================================================
    // 任务管理
    // =========================================================================

    /// 查找任务
    pub fn find_task(&self, task_number: i32) -> Option<&WarehouseTask> {
        self.tasks.iter().find(|t| t.task_number() == task_number)
    }

    /// 查找任务（可变）
    pub fn find_task_mut(&mut self, task_number: i32) -> Option<&mut WarehouseTask> {
        self.tasks
            .iter_mut()
            .find(|t| t.task_number() == task_number)
    }

    /// 确认任务
    pub fn confirm_task(
        &mut self,
        task_number: i32,
        confirmed_by: impl Into<String>,
    ) -> Result<(), WarehouseOrderError> {
        let task = self
            .find_task_mut(task_number)
            .ok_or(WarehouseOrderError::TaskNotFound(task_number))?;

        task.confirm(confirmed_by)?;

        // 检查所有任务是否都已确认
        if self.tasks.iter().all(|t| t.status().is_completed()) {
            self.status = WarehouseTaskStatus::Confirmed;
        }

        self.touch("system");
        Ok(())
    }

    /// 取消任务
    pub fn cancel_task(&mut self, task_number: i32) -> Result<(), WarehouseOrderError> {
        let task = self
            .find_task_mut(task_number)
            .ok_or(WarehouseOrderError::TaskNotFound(task_number))?;

        task.cancel()?;
        self.touch("system");
        Ok(())
    }

    /// 取消所有任务
    pub fn cancel_all_tasks(&mut self) -> Result<(), WarehouseOrderError> {
        for task in &mut self.tasks {
            task.cancel()?;
        }
        self.status = WarehouseTaskStatus::Canceled;
        self.touch("system");
        Ok(())
    }

    /// 获取开放任务数量
    pub fn count_open_tasks(&self) -> usize {
        self.tasks
            .iter()
            .filter(|t| t.status() == WarehouseTaskStatus::Open)
            .count()
    }

    /// 获取已确认任务数量
    pub fn count_confirmed_tasks(&self) -> usize {
        self.tasks
            .iter()
            .filter(|t| t.status() == WarehouseTaskStatus::Confirmed)
            .count()
    }

    // =========================================================================
    // 辅助方法
    // =========================================================================

    /// 更新时间戳
    fn touch(&mut self, updated_by: impl Into<String>) {
        self.updated_at = Utc::now().naive_utc();
        self.updated_by = updated_by.into();
        self.version += 1;
    }

    /// 检查乐观锁版本
    pub fn check_version(&self, expected: i64) -> Result<(), WarehouseOrderError> {
        if self.version != expected {
            return Err(WarehouseOrderError::VersionConflict {
                expected,
                actual: self.version,
            });
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use rust_decimal_macros::dec;

    fn create_test_order() -> WarehouseOrder {
        let tasks = vec![
            WarehouseTask::new(
                10,
                Some("A-01-01".to_string()),
                "A-02-01",
                Uuid::new_v4(),
                Quantity::new(dec!(100), "EA"),
                None,
            ),
            WarehouseTask::new(
                20,
                None,
                "A-03-01",
                Uuid::new_v4(),
                Quantity::new(dec!(50), "EA"),
                None,
            ),
        ];

        WarehouseOrder::new("tenant-1", Some("DEL-001".to_string()), tasks, "test-user").unwrap()
    }

    #[test]
    fn test_create_order() {
        let order = create_test_order();
        assert_eq!(order.status(), WarehouseTaskStatus::Open);
        assert_eq!(order.tasks().len(), 2);
        assert_eq!(order.version(), 1);
        assert_eq!(order.count_open_tasks(), 2);
    }

    #[test]
    fn test_create_without_tasks_fails() {
        let result = WarehouseOrder::new("tenant-1", None, vec![], "user");
        assert!(matches!(result, Err(WarehouseOrderError::NoTasks)));
    }

    #[test]
    fn test_confirm_task() {
        let mut order = create_test_order();

        // 确认第一个任务
        order.confirm_task(10, "user").unwrap();

        let task = order.find_task(10).unwrap();
        assert_eq!(task.status(), WarehouseTaskStatus::Confirmed);
        assert!(task.confirmed_by().is_some());

        // 订单状态应该还是 Open，因为还有任务未确认
        assert_eq!(order.status(), WarehouseTaskStatus::Open);
        assert_eq!(order.count_open_tasks(), 1);
        assert_eq!(order.count_confirmed_tasks(), 1);
    }

    #[test]
    fn test_confirm_all_tasks() {
        let mut order = create_test_order();

        // 确认所有任务
        order.confirm_task(10, "user").unwrap();
        order.confirm_task(20, "user").unwrap();

        // 订单应该完成
        assert_eq!(order.status(), WarehouseTaskStatus::Confirmed);
        assert_eq!(order.count_open_tasks(), 0);
        assert_eq!(order.count_confirmed_tasks(), 2);
    }

    #[test]
    fn test_cancel_task() {
        let mut order = create_test_order();

        order.cancel_task(10).unwrap();

        let task = order.find_task(10).unwrap();
        assert_eq!(task.status(), WarehouseTaskStatus::Canceled);
    }

    #[test]
    fn test_cancel_all_tasks() {
        let mut order = create_test_order();

        order.cancel_all_tasks().unwrap();

        assert_eq!(order.status(), WarehouseTaskStatus::Canceled);
        assert!(order.tasks().iter().all(|t| t.status() == WarehouseTaskStatus::Canceled));
    }

    #[test]
    fn test_task_type() {
        let putaway_task = WarehouseTask::new(
            10,
            None,
            "A-01-01",
            Uuid::new_v4(),
            Quantity::new(dec!(100), "EA"),
            None,
        );
        assert!(putaway_task.is_putaway());
        assert!(!putaway_task.is_transfer());

        let transfer_task = WarehouseTask::new(
            20,
            Some("A-01-01".to_string()),
            "A-02-01",
            Uuid::new_v4(),
            Quantity::new(dec!(100), "EA"),
            None,
        );
        assert!(!transfer_task.is_putaway());
        assert!(transfer_task.is_transfer());
    }

    #[test]
    fn test_version_check() {
        let order = create_test_order();
        assert!(order.check_version(1).is_ok());
        assert!(order.check_version(2).is_err());
    }
}
