//! 需求预测聚合根
//!
//! 需求预测是供应链计划的基础，用于预测未来的产品需求。

use chrono::{NaiveDateTime, Utc};
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use thiserror::Error;

use crate::domain::value_objects::{ForecastId, LocationId, PlanningHorizon, ProductId, Quantity};

/// 需求预测错误
#[derive(Error, Debug)]
pub enum DemandForecastError {
    /// 预测模型无效
    #[error("预测模型无效")]
    InvalidForecastModel,
    /// 预测值为空
    #[error("预测值不能为空")]
    EmptyForecastValues,
    /// 预测值无效
    #[error("预测值无效: {0}")]
    InvalidForecastValue(String),
    /// 版本冲突
    #[error("版本冲突: 期望版本 {expected}，实际版本 {actual}")]
    VersionConflict { expected: i64, actual: i64 },
    /// 准确度指标无效
    #[error("准确度指标无效: {0}")]
    InvalidAccuracyMetric(String),
}

/// 预测模型
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum ForecastModel {
    /// 移动平均
    MovingAverage,
    /// 指数平滑
    ExponentialSmoothing,
    /// Holt-Winters
    HoltWinters,
    /// ARIMA
    Arima,
    /// 基于机器学习
    MlBased,
}

impl ForecastModel {
    /// 获取模型描述
    pub fn description(&self) -> &'static str {
        match self {
            Self::MovingAverage => "移动平均",
            Self::ExponentialSmoothing => "指数平滑",
            Self::HoltWinters => "Holt-Winters",
            Self::Arima => "ARIMA",
            Self::MlBased => "机器学习",
        }
    }
}

/// 时间序列值
///
/// 表示某个时间段的预测数据。
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TimeSeriesValue {
    /// 期间开始时间
    period_start: NaiveDateTime,
    /// 预测数量
    forecast_quantity: Quantity,
    /// 下界（置信区间）
    lower_bound: Option<Quantity>,
    /// 上界（置信区间）
    upper_bound: Option<Quantity>,
    /// 手动调整后的数量
    adjusted_quantity: Option<Quantity>,
}

impl TimeSeriesValue {
    /// 创建新的时间序列值
    pub fn new(
        period_start: NaiveDateTime,
        forecast_quantity: Quantity,
    ) -> Result<Self, DemandForecastError> {
        forecast_quantity
            .ensure_non_negative()
            .map_err(|e| DemandForecastError::InvalidForecastValue(e.to_string()))?;

        Ok(Self {
            period_start,
            forecast_quantity,
            lower_bound: None,
            upper_bound: None,
            adjusted_quantity: None,
        })
    }

    /// 设置置信区间
    pub fn with_confidence_interval(
        mut self,
        lower_bound: Quantity,
        upper_bound: Quantity,
    ) -> Result<Self, DemandForecastError> {
        lower_bound
            .ensure_non_negative()
            .map_err(|e| DemandForecastError::InvalidForecastValue(e.to_string()))?;
        upper_bound
            .ensure_non_negative()
            .map_err(|e| DemandForecastError::InvalidForecastValue(e.to_string()))?;

        self.lower_bound = Some(lower_bound);
        self.upper_bound = Some(upper_bound);
        Ok(self)
    }

    /// 手动调整预测值
    pub fn adjust(&mut self, adjusted_quantity: Quantity) -> Result<(), DemandForecastError> {
        adjusted_quantity
            .ensure_non_negative()
            .map_err(|e| DemandForecastError::InvalidForecastValue(e.to_string()))?;

        self.adjusted_quantity = Some(adjusted_quantity);
        Ok(())
    }

    /// 获取有效的预测数量（优先使用调整后的值）
    pub fn effective_quantity(&self) -> &Quantity {
        self.adjusted_quantity
            .as_ref()
            .unwrap_or(&self.forecast_quantity)
    }

    // Getters
    pub fn period_start(&self) -> NaiveDateTime {
        self.period_start
    }

    pub fn forecast_quantity(&self) -> &Quantity {
        &self.forecast_quantity
    }

    pub fn lower_bound(&self) -> Option<&Quantity> {
        self.lower_bound.as_ref()
    }

    pub fn upper_bound(&self) -> Option<&Quantity> {
        self.upper_bound.as_ref()
    }

    pub fn adjusted_quantity(&self) -> Option<&Quantity> {
        self.adjusted_quantity.as_ref()
    }
}

/// 预测准确度指标
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ForecastAccuracy {
    /// 平均绝对百分比误差 (MAPE)
    mape: Option<Decimal>,
    /// 偏差
    bias: Option<Decimal>,
    /// 准确度百分比
    accuracy_percent: Option<Decimal>,
}

impl ForecastAccuracy {
    /// 创建新的准确度指标
    pub fn new() -> Self {
        Self {
            mape: None,
            bias: None,
            accuracy_percent: None,
        }
    }

    /// 设置 MAPE
    pub fn with_mape(mut self, mape: Decimal) -> Self {
        self.mape = Some(mape);
        self
    }

    /// 设置偏差
    pub fn with_bias(mut self, bias: Decimal) -> Self {
        self.bias = Some(bias);
        self
    }

    /// 设置准确度
    pub fn with_accuracy(mut self, accuracy: Decimal) -> Self {
        self.accuracy_percent = Some(accuracy);
        self
    }

    // Getters
    pub fn mape(&self) -> Option<Decimal> {
        self.mape
    }

    pub fn bias(&self) -> Option<Decimal> {
        self.bias
    }

    pub fn accuracy_percent(&self) -> Option<Decimal> {
        self.accuracy_percent
    }
}

impl Default for ForecastAccuracy {
    fn default() -> Self {
        Self::new()
    }
}

/// 需求预测聚合根
///
/// 表示对特定产品在特定地点的需求预测。
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DemandForecast {
    /// 预测 ID
    id: ForecastId,
    /// 租户 ID
    tenant_id: String,
    /// 产品 ID
    product_id: ProductId,
    /// 地点 ID
    location_id: LocationId,
    /// 预测模型
    forecast_model: ForecastModel,
    /// 计划期间
    planning_horizon: PlanningHorizon,
    /// 时间序列预测值
    forecast_values: Vec<TimeSeriesValue>,
    /// 准确度指标
    accuracy: ForecastAccuracy,

    // 元数据
    /// 是否启用
    is_active: bool,
    /// 创建时间
    created_at: NaiveDateTime,
    /// 创建人
    created_by: String,
    /// 最后更新时间
    updated_at: NaiveDateTime,
    /// 最后更新人
    updated_by: String,
    /// 乐观锁版本号
    version: i64,
}

impl DemandForecast {
    /// 创建新的需求预测
    #[allow(clippy::too_many_arguments)]
    pub fn new(
        tenant_id: impl Into<String>,
        product_id: ProductId,
        location_id: LocationId,
        forecast_model: ForecastModel,
        planning_horizon: PlanningHorizon,
        forecast_values: Vec<TimeSeriesValue>,
        created_by: impl Into<String>,
    ) -> Result<Self, DemandForecastError> {
        if forecast_values.is_empty() {
            return Err(DemandForecastError::EmptyForecastValues);
        }

        let now = Utc::now().naive_utc();
        let created_by = created_by.into();

        Ok(Self {
            id: ForecastId::new(),
            tenant_id: tenant_id.into(),
            product_id,
            location_id,
            forecast_model,
            planning_horizon,
            forecast_values,
            accuracy: ForecastAccuracy::new(),
            is_active: true,
            created_at: now,
            created_by: created_by.clone(),
            updated_at: now,
            updated_by: created_by,
            version: 1,
        })
    }

    /// 从持久化数据重建需求预测（用于仓储层）
    #[allow(clippy::too_many_arguments)]
    pub fn reconstruct(
        id: ForecastId,
        tenant_id: String,
        product_id: ProductId,
        location_id: LocationId,
        forecast_model: ForecastModel,
        planning_horizon: PlanningHorizon,
        forecast_values: Vec<TimeSeriesValue>,
        accuracy: ForecastAccuracy,
        is_active: bool,
        created_at: NaiveDateTime,
        created_by: String,
        updated_at: NaiveDateTime,
        updated_by: String,
        version: i64,
    ) -> Self {
        Self {
            id,
            tenant_id,
            product_id,
            location_id,
            forecast_model,
            planning_horizon,
            forecast_values,
            accuracy,
            is_active,
            created_at,
            created_by,
            updated_at,
            updated_by,
            version,
        }
    }

    /// 更新预测值
    pub fn update_forecast_values(
        &mut self,
        forecast_values: Vec<TimeSeriesValue>,
        updated_by: impl Into<String>,
    ) -> Result<(), DemandForecastError> {
        if forecast_values.is_empty() {
            return Err(DemandForecastError::EmptyForecastValues);
        }

        self.forecast_values = forecast_values;
        self.mark_updated(updated_by);
        Ok(())
    }

    /// 调整特定期间的预测值
    pub fn adjust_period(
        &mut self,
        period_start: NaiveDateTime,
        adjusted_quantity: Quantity,
        updated_by: impl Into<String>,
    ) -> Result<(), DemandForecastError> {
        let value = self
            .forecast_values
            .iter_mut()
            .find(|v| v.period_start == period_start)
            .ok_or_else(|| {
                DemandForecastError::InvalidForecastValue(format!(
                    "未找到期间: {}",
                    period_start
                ))
            })?;

        value.adjust(adjusted_quantity)?;
        self.mark_updated(updated_by);
        Ok(())
    }

    /// 更新准确度指标
    pub fn update_accuracy(
        &mut self,
        accuracy: ForecastAccuracy,
        updated_by: impl Into<String>,
    ) {
        self.accuracy = accuracy;
        self.mark_updated(updated_by);
    }

    /// 停用预测
    pub fn deactivate(&mut self, updated_by: impl Into<String>) {
        self.is_active = false;
        self.mark_updated(updated_by);
    }

    /// 激活预测
    pub fn activate(&mut self, updated_by: impl Into<String>) {
        self.is_active = true;
        self.mark_updated(updated_by);
    }

    /// 标记为已更新
    fn mark_updated(&mut self, updated_by: impl Into<String>) {
        self.updated_at = Utc::now().naive_utc();
        self.updated_by = updated_by.into();
        self.version += 1;
    }

    /// 检查版本是否匹配（乐观锁）
    pub fn check_version(&self, expected_version: i64) -> Result<(), DemandForecastError> {
        if self.version != expected_version {
            return Err(DemandForecastError::VersionConflict {
                expected: expected_version,
                actual: self.version,
            });
        }
        Ok(())
    }

    // Getters
    pub fn id(&self) -> ForecastId {
        self.id
    }

    pub fn tenant_id(&self) -> &str {
        &self.tenant_id
    }

    pub fn product_id(&self) -> &ProductId {
        &self.product_id
    }

    pub fn location_id(&self) -> &LocationId {
        &self.location_id
    }

    pub fn forecast_model(&self) -> ForecastModel {
        self.forecast_model
    }

    pub fn planning_horizon(&self) -> PlanningHorizon {
        self.planning_horizon
    }

    pub fn forecast_values(&self) -> &[TimeSeriesValue] {
        &self.forecast_values
    }

    pub fn accuracy(&self) -> &ForecastAccuracy {
        &self.accuracy
    }

    pub fn is_active(&self) -> bool {
        self.is_active
    }

    pub fn version(&self) -> i64 {
        self.version
    }

    pub fn created_at(&self) -> NaiveDateTime {
        self.created_at
    }

    pub fn created_by(&self) -> &str {
        &self.created_by
    }

    pub fn updated_at(&self) -> NaiveDateTime {
        self.updated_at
    }

    pub fn updated_by(&self) -> &str {
        &self.updated_by
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use rust_decimal_macros::dec;

    #[test]
    fn test_new_demand_forecast() {
        let product_id = ProductId::new("MAT-001").unwrap();
        let location_id = LocationId::new("PLANT_1000").unwrap();
        let qty = Quantity::new(dec!(100.0), "EA").unwrap();
        let ts_value = TimeSeriesValue::new(Utc::now().naive_utc(), qty).unwrap();

        let forecast = DemandForecast::new(
            "tenant-1",
            product_id,
            location_id,
            ForecastModel::MovingAverage,
            PlanningHorizon::ShortTerm,
            vec![ts_value],
            "admin",
        )
        .unwrap();

        assert!(forecast.is_active());
        assert_eq!(forecast.forecast_values().len(), 1);
    }

    #[test]
    fn test_empty_forecast_values() {
        let product_id = ProductId::new("MAT-001").unwrap();
        let location_id = LocationId::new("PLANT_1000").unwrap();

        let result = DemandForecast::new(
            "tenant-1",
            product_id,
            location_id,
            ForecastModel::MovingAverage,
            PlanningHorizon::ShortTerm,
            vec![],
            "admin",
        );

        assert!(matches!(
            result,
            Err(DemandForecastError::EmptyForecastValues)
        ));
    }
}
