-- Warehouse Service 初始化迁移
-- 创建时间: 2025-01-01

-- 仓库表
CREATE TABLE IF NOT EXISTS warehouses (
    id UUID PRIMARY KEY,
    tenant_id VARCHAR(50) NOT NULL,
    warehouse_number VARCHAR(10) NOT NULL,
    name VARCHAR(200) NOT NULL,
    warehouse_type VARCHAR(30) NOT NULL,
    plant_code VARCHAR(10) NOT NULL,
    address JSONB,
    created_at TIMESTAMP NOT NULL DEFAULT NOW(),
    created_by VARCHAR(50),
    updated_at TIMESTAMP,
    updated_by VARCHAR(50),
    version INTEGER NOT NULL DEFAULT 1,
    UNIQUE(tenant_id, warehouse_number)
);

-- 存储类型表
CREATE TABLE IF NOT EXISTS storage_types (
    id UUID PRIMARY KEY,
    tenant_id VARCHAR(50) NOT NULL,
    warehouse_number VARCHAR(10) NOT NULL,
    storage_type_code VARCHAR(30) NOT NULL,
    description VARCHAR(200),
    putaway_control BOOLEAN DEFAULT false,
    stock_removal_control BOOLEAN DEFAULT false,
    created_at TIMESTAMP NOT NULL DEFAULT NOW(),
    created_by VARCHAR(50),
    updated_at TIMESTAMP,
    updated_by VARCHAR(50),
    version INTEGER NOT NULL DEFAULT 1,
    UNIQUE(tenant_id, warehouse_number, storage_type_code)
);

-- 存储区域表
CREATE TABLE IF NOT EXISTS storage_sections (
    id UUID PRIMARY KEY,
    tenant_id VARCHAR(50) NOT NULL,
    warehouse_number VARCHAR(10) NOT NULL,
    storage_type_code VARCHAR(30) NOT NULL,
    section_code VARCHAR(20) NOT NULL,
    description VARCHAR(200),
    created_at TIMESTAMP NOT NULL DEFAULT NOW(),
    created_by VARCHAR(50),
    updated_at TIMESTAMP,
    updated_by VARCHAR(50),
    version INTEGER NOT NULL DEFAULT 1,
    UNIQUE(tenant_id, warehouse_number, storage_type_code, section_code)
);

-- 仓位表
CREATE TABLE IF NOT EXISTS storage_bins (
    id UUID PRIMARY KEY,
    tenant_id VARCHAR(50) NOT NULL,
    warehouse_number VARCHAR(10) NOT NULL,
    storage_type_code VARCHAR(30) NOT NULL,
    section_code VARCHAR(20) NOT NULL,
    bin_code VARCHAR(30) NOT NULL,
    description VARCHAR(200),
    max_weight NUMERIC(15,3),
    max_volume NUMERIC(15,3),
    is_blocked BOOLEAN DEFAULT false,
    created_at TIMESTAMP NOT NULL DEFAULT NOW(),
    created_by VARCHAR(50),
    updated_at TIMESTAMP,
    updated_by VARCHAR(50),
    version INTEGER NOT NULL DEFAULT 1,
    UNIQUE(tenant_id, warehouse_number, storage_type_code, section_code, bin_code)
);

-- 处理单元表
CREATE TABLE IF NOT EXISTS handling_units (
    id UUID PRIMARY KEY,
    tenant_id VARCHAR(50) NOT NULL,
    hu_number VARCHAR(30) NOT NULL,
    hu_type VARCHAR(30) NOT NULL,
    warehouse_number VARCHAR(10) NOT NULL,
    packed_items JSONB,
    gross_weight NUMERIC(15,3),
    net_weight NUMERIC(15,3),
    status VARCHAR(20) NOT NULL DEFAULT 'CREATED',
    parent_hu_id UUID,
    created_at TIMESTAMP NOT NULL DEFAULT NOW(),
    created_by VARCHAR(50),
    updated_at TIMESTAMP,
    updated_by VARCHAR(50),
    version INTEGER NOT NULL DEFAULT 1,
    UNIQUE(tenant_id, hu_number)
);

-- 入库交货表
CREATE TABLE IF NOT EXISTS inbound_deliveries (
    id UUID PRIMARY KEY,
    tenant_id VARCHAR(50) NOT NULL,
    delivery_number VARCHAR(30) NOT NULL,
    vendor_id VARCHAR(50) NOT NULL,
    po_number VARCHAR(30),
    items JSONB NOT NULL,
    status VARCHAR(20) NOT NULL DEFAULT 'CREATED',
    planned_arrival TIMESTAMP,
    actual_arrival TIMESTAMP,
    created_at TIMESTAMP NOT NULL DEFAULT NOW(),
    created_by VARCHAR(50),
    updated_at TIMESTAMP,
    updated_by VARCHAR(50),
    version INTEGER NOT NULL DEFAULT 1,
    UNIQUE(tenant_id, delivery_number)
);

-- 出库交货表
CREATE TABLE IF NOT EXISTS outbound_deliveries (
    id UUID PRIMARY KEY,
    tenant_id VARCHAR(50) NOT NULL,
    delivery_number VARCHAR(30) NOT NULL,
    customer_id VARCHAR(50) NOT NULL,
    sales_order_number VARCHAR(30),
    items JSONB NOT NULL,
    status VARCHAR(20) NOT NULL DEFAULT 'CREATED',
    planned_ship TIMESTAMP,
    actual_ship TIMESTAMP,
    created_at TIMESTAMP NOT NULL DEFAULT NOW(),
    created_by VARCHAR(50),
    updated_at TIMESTAMP,
    updated_by VARCHAR(50),
    version INTEGER NOT NULL DEFAULT 1,
    UNIQUE(tenant_id, delivery_number)
);

-- 仓库订单表
CREATE TABLE IF NOT EXISTS warehouse_orders (
    id UUID PRIMARY KEY,
    tenant_id VARCHAR(50) NOT NULL,
    wo_number VARCHAR(30) NOT NULL,
    tasks JSONB NOT NULL,
    reference_document VARCHAR(50),
    status VARCHAR(20) NOT NULL DEFAULT 'OPEN',
    created_at TIMESTAMP NOT NULL DEFAULT NOW(),
    created_by VARCHAR(50),
    updated_at TIMESTAMP,
    updated_by VARCHAR(50),
    version INTEGER NOT NULL DEFAULT 1,
    UNIQUE(tenant_id, wo_number)
);

-- 物理盘点表
CREATE TABLE IF NOT EXISTS physical_inventories (
    id UUID PRIMARY KEY,
    tenant_id VARCHAR(50) NOT NULL,
    pi_number VARCHAR(30) NOT NULL,
    warehouse_number VARCHAR(10) NOT NULL,
    items JSONB NOT NULL,
    status VARCHAR(20) NOT NULL DEFAULT 'CREATED',
    count_date TIMESTAMP,
    created_at TIMESTAMP NOT NULL DEFAULT NOW(),
    created_by VARCHAR(50),
    updated_at TIMESTAMP,
    updated_by VARCHAR(50),
    version INTEGER NOT NULL DEFAULT 1,
    UNIQUE(tenant_id, pi_number)
);

-- 波次表
CREATE TABLE IF NOT EXISTS waves (
    id UUID PRIMARY KEY,
    tenant_id VARCHAR(50) NOT NULL,
    wave_number VARCHAR(30) NOT NULL,
    delivery_ids JSONB NOT NULL,
    status VARCHAR(20) NOT NULL DEFAULT 'CREATED',
    release_time TIMESTAMP,
    created_at TIMESTAMP NOT NULL DEFAULT NOW(),
    created_by VARCHAR(50),
    updated_at TIMESTAMP,
    updated_by VARCHAR(50),
    version INTEGER NOT NULL DEFAULT 1,
    UNIQUE(tenant_id, wave_number)
);

-- 资源表
CREATE TABLE IF NOT EXISTS resources (
    id UUID PRIMARY KEY,
    tenant_id VARCHAR(50) NOT NULL,
    resource_number VARCHAR(30) NOT NULL,
    resource_type VARCHAR(30) NOT NULL,
    description VARCHAR(200),
    warehouse_number VARCHAR(10) NOT NULL,
    status VARCHAR(20) NOT NULL DEFAULT 'AVAILABLE',
    created_at TIMESTAMP NOT NULL DEFAULT NOW(),
    created_by VARCHAR(50),
    updated_at TIMESTAMP,
    updated_by VARCHAR(50),
    version INTEGER NOT NULL DEFAULT 1,
    UNIQUE(tenant_id, resource_number)
);

-- 索引
CREATE INDEX idx_warehouses_tenant ON warehouses(tenant_id);
CREATE INDEX idx_warehouses_plant ON warehouses(plant_code);

CREATE INDEX idx_storage_types_tenant ON storage_types(tenant_id);
CREATE INDEX idx_storage_types_warehouse ON storage_types(warehouse_number);

CREATE INDEX idx_storage_sections_tenant ON storage_sections(tenant_id);
CREATE INDEX idx_storage_sections_warehouse ON storage_sections(warehouse_number);

CREATE INDEX idx_storage_bins_tenant ON storage_bins(tenant_id);
CREATE INDEX idx_storage_bins_warehouse ON storage_bins(warehouse_number);
CREATE INDEX idx_storage_bins_blocked ON storage_bins(is_blocked);

CREATE INDEX idx_handling_units_tenant ON handling_units(tenant_id);
CREATE INDEX idx_handling_units_warehouse ON handling_units(warehouse_number);
CREATE INDEX idx_handling_units_status ON handling_units(status);
CREATE INDEX idx_handling_units_parent ON handling_units(parent_hu_id);

CREATE INDEX idx_inbound_deliveries_tenant ON inbound_deliveries(tenant_id);
CREATE INDEX idx_inbound_deliveries_vendor ON inbound_deliveries(vendor_id);
CREATE INDEX idx_inbound_deliveries_po ON inbound_deliveries(po_number);
CREATE INDEX idx_inbound_deliveries_status ON inbound_deliveries(status);

CREATE INDEX idx_outbound_deliveries_tenant ON outbound_deliveries(tenant_id);
CREATE INDEX idx_outbound_deliveries_customer ON outbound_deliveries(customer_id);
CREATE INDEX idx_outbound_deliveries_so ON outbound_deliveries(sales_order_number);
CREATE INDEX idx_outbound_deliveries_status ON outbound_deliveries(status);

CREATE INDEX idx_warehouse_orders_tenant ON warehouse_orders(tenant_id);
CREATE INDEX idx_warehouse_orders_status ON warehouse_orders(status);
CREATE INDEX idx_warehouse_orders_reference ON warehouse_orders(reference_document);

CREATE INDEX idx_physical_inventories_tenant ON physical_inventories(tenant_id);
CREATE INDEX idx_physical_inventories_warehouse ON physical_inventories(warehouse_number);
CREATE INDEX idx_physical_inventories_status ON physical_inventories(status);

CREATE INDEX idx_waves_tenant ON waves(tenant_id);
CREATE INDEX idx_waves_status ON waves(status);

CREATE INDEX idx_resources_tenant ON resources(tenant_id);
CREATE INDEX idx_resources_warehouse ON resources(warehouse_number);
CREATE INDEX idx_resources_type ON resources(resource_type);
CREATE INDEX idx_resources_status ON resources(status);
