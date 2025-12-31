-- SCM Service 初始化迁移
-- 创建时间: 2025-01-01

-- 需求预测表
CREATE TABLE IF NOT EXISTS demand_forecasts (
    id UUID PRIMARY KEY,
    tenant_id VARCHAR(50) NOT NULL,
    product_id VARCHAR(50) NOT NULL,
    location_id VARCHAR(50) NOT NULL,
    forecast_model VARCHAR(30) NOT NULL,
    planning_horizon VARCHAR(20) NOT NULL,
    start_date DATE NOT NULL,
    end_date DATE NOT NULL,
    time_bucket VARCHAR(20) NOT NULL,
    baseline_history JSONB,
    forecast_values JSONB NOT NULL,
    accuracy_metrics JSONB,
    is_active BOOLEAN DEFAULT true,
    created_at TIMESTAMP NOT NULL DEFAULT NOW(),
    created_by VARCHAR(50),
    updated_at TIMESTAMP,
    updated_by VARCHAR(50),
    version INTEGER NOT NULL DEFAULT 1,
    UNIQUE(tenant_id, product_id, location_id, start_date)
);

-- S&OP 计划表
CREATE TABLE IF NOT EXISTS sop_plans (
    id UUID PRIMARY KEY,
    tenant_id VARCHAR(50) NOT NULL,
    plan_version VARCHAR(50) NOT NULL,
    planning_horizon VARCHAR(20) NOT NULL,
    start_period DATE NOT NULL,
    end_period DATE NOT NULL,
    key_figures JSONB NOT NULL,
    constraints JSONB,
    status VARCHAR(20) NOT NULL DEFAULT 'DRAFT',
    created_at TIMESTAMP NOT NULL DEFAULT NOW(),
    created_by VARCHAR(50),
    updated_at TIMESTAMP,
    updated_by VARCHAR(50),
    approved_at TIMESTAMP,
    approved_by VARCHAR(50),
    version INTEGER NOT NULL DEFAULT 1,
    UNIQUE(tenant_id, plan_version)
);

-- 库存策略表
CREATE TABLE IF NOT EXISTS inventory_policies (
    id UUID PRIMARY KEY,
    tenant_id VARCHAR(50) NOT NULL,
    product_id VARCHAR(50) NOT NULL,
    location_id VARCHAR(50) NOT NULL,
    policy_type VARCHAR(30) NOT NULL,
    safety_stock NUMERIC(15,3),
    reorder_point NUMERIC(15,3),
    min_stock NUMERIC(15,3),
    max_stock NUMERIC(15,3),
    lead_time_days INTEGER,
    service_level_percent NUMERIC(5,2),
    multi_echelon_params JSONB,
    created_at TIMESTAMP NOT NULL DEFAULT NOW(),
    created_by VARCHAR(50),
    updated_at TIMESTAMP,
    updated_by VARCHAR(50),
    version INTEGER NOT NULL DEFAULT 1,
    UNIQUE(tenant_id, product_id, location_id)
);

-- 计划订单表
CREATE TABLE IF NOT EXISTS planned_orders (
    id UUID PRIMARY KEY,
    tenant_id VARCHAR(50) NOT NULL,
    order_number VARCHAR(30) NOT NULL,
    order_type VARCHAR(20) NOT NULL,
    product_id VARCHAR(50) NOT NULL,
    quantity NUMERIC(15,3) NOT NULL,
    unit_of_measure VARCHAR(10) NOT NULL,
    plant_code VARCHAR(10) NOT NULL,
    planned_start_date DATE,
    planned_finish_date DATE,
    source_location VARCHAR(50),
    destination_location VARCHAR(50),
    status VARCHAR(20) NOT NULL DEFAULT 'PLANNED',
    created_at TIMESTAMP NOT NULL DEFAULT NOW(),
    created_by VARCHAR(50),
    updated_at TIMESTAMP,
    updated_by VARCHAR(50),
    confirmed_at TIMESTAMP,
    converted_at TIMESTAMP,
    version INTEGER NOT NULL DEFAULT 1,
    UNIQUE(tenant_id, order_number)
);

-- 供应链预警表
CREATE TABLE IF NOT EXISTS supply_chain_alerts (
    id UUID PRIMARY KEY,
    tenant_id VARCHAR(50) NOT NULL,
    alert_type VARCHAR(30) NOT NULL,
    severity VARCHAR(20) NOT NULL,
    title VARCHAR(200) NOT NULL,
    description TEXT,
    product_id VARCHAR(50),
    location_id VARCHAR(50),
    impact JSONB,
    is_resolved BOOLEAN DEFAULT false,
    resolved_at TIMESTAMP,
    resolved_by VARCHAR(50),
    resolution_notes TEXT,
    created_at TIMESTAMP NOT NULL DEFAULT NOW(),
    created_by VARCHAR(50),
    updated_at TIMESTAMP,
    updated_by VARCHAR(50),
    version INTEGER NOT NULL DEFAULT 1
);

-- 索引
CREATE INDEX idx_demand_forecasts_tenant ON demand_forecasts(tenant_id);
CREATE INDEX idx_demand_forecasts_product ON demand_forecasts(product_id);
CREATE INDEX idx_demand_forecasts_location ON demand_forecasts(location_id);
CREATE INDEX idx_demand_forecasts_active ON demand_forecasts(is_active);

CREATE INDEX idx_sop_plans_tenant ON sop_plans(tenant_id);
CREATE INDEX idx_sop_plans_status ON sop_plans(status);
CREATE INDEX idx_sop_plans_period ON sop_plans(start_period, end_period);

CREATE INDEX idx_inventory_policies_tenant ON inventory_policies(tenant_id);
CREATE INDEX idx_inventory_policies_product ON inventory_policies(product_id);
CREATE INDEX idx_inventory_policies_location ON inventory_policies(location_id);

CREATE INDEX idx_planned_orders_tenant ON planned_orders(tenant_id);
CREATE INDEX idx_planned_orders_product ON planned_orders(product_id);
CREATE INDEX idx_planned_orders_plant ON planned_orders(plant_code);
CREATE INDEX idx_planned_orders_status ON planned_orders(status);
CREATE INDEX idx_planned_orders_dates ON planned_orders(planned_start_date, planned_finish_date);

CREATE INDEX idx_supply_chain_alerts_tenant ON supply_chain_alerts(tenant_id);
CREATE INDEX idx_supply_chain_alerts_type ON supply_chain_alerts(alert_type);
CREATE INDEX idx_supply_chain_alerts_severity ON supply_chain_alerts(severity);
CREATE INDEX idx_supply_chain_alerts_resolved ON supply_chain_alerts(is_resolved);
CREATE INDEX idx_supply_chain_alerts_product ON supply_chain_alerts(product_id);
CREATE INDEX idx_supply_chain_alerts_location ON supply_chain_alerts(location_id);
