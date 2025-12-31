-- Materials Service 初始化迁移
-- 创建时间: 2025-01-01

-- 物料主数据表
CREATE TABLE IF NOT EXISTS materials (
    id UUID PRIMARY KEY,
    tenant_id VARCHAR(50) NOT NULL,
    material_number VARCHAR(40) NOT NULL,
    description VARCHAR(200) NOT NULL,
    description_en VARCHAR(200),
    material_type VARCHAR(20) NOT NULL,
    base_unit_of_measure VARCHAR(10) NOT NULL,
    material_group VARCHAR(20),
    gross_weight NUMERIC(15,3),
    net_weight NUMERIC(15,3),
    weight_unit VARCHAR(10),
    batch_management_required BOOLEAN DEFAULT false,
    serial_number_required BOOLEAN DEFAULT false,
    is_active BOOLEAN DEFAULT true,
    created_at TIMESTAMP NOT NULL DEFAULT NOW(),
    created_by VARCHAR(50),
    updated_at TIMESTAMP,
    updated_by VARCHAR(50),
    version INTEGER NOT NULL DEFAULT 1,
    UNIQUE(tenant_id, material_number)
);

-- 供应商主数据表
CREATE TABLE IF NOT EXISTS vendors (
    id UUID PRIMARY KEY,
    tenant_id VARCHAR(50) NOT NULL,
    vendor_number VARCHAR(20) NOT NULL,
    name VARCHAR(100) NOT NULL,
    name2 VARCHAR(100),
    country VARCHAR(2),
    city VARCHAR(50),
    postal_code VARCHAR(20),
    street VARCHAR(100),
    tax_number VARCHAR(50),
    payment_terms VARCHAR(10),
    recon_account VARCHAR(20),
    is_active BOOLEAN DEFAULT true,
    created_at TIMESTAMP NOT NULL DEFAULT NOW(),
    created_by VARCHAR(50),
    updated_at TIMESTAMP,
    updated_by VARCHAR(50),
    version INTEGER NOT NULL DEFAULT 1,
    UNIQUE(tenant_id, vendor_number)
);

-- 采购订单表
CREATE TABLE IF NOT EXISTS purchase_orders (
    id UUID PRIMARY KEY,
    tenant_id VARCHAR(50) NOT NULL,
    po_number VARCHAR(20) NOT NULL,
    po_type VARCHAR(4) NOT NULL,
    vendor_id UUID NOT NULL REFERENCES vendors(id),
    purch_org VARCHAR(10),
    purch_group VARCHAR(10),
    status VARCHAR(20) NOT NULL DEFAULT 'CREATED',
    created_at TIMESTAMP NOT NULL DEFAULT NOW(),
    created_by VARCHAR(50),
    updated_at TIMESTAMP,
    updated_by VARCHAR(50),
    version INTEGER NOT NULL DEFAULT 1,
    UNIQUE(tenant_id, po_number)
);

-- 采购订单行项目表
CREATE TABLE IF NOT EXISTS po_items (
    id UUID PRIMARY KEY,
    po_id UUID NOT NULL REFERENCES purchase_orders(id) ON DELETE CASCADE,
    item_number INTEGER NOT NULL,
    material_id UUID NOT NULL REFERENCES materials(id),
    quantity NUMERIC(15,3) NOT NULL,
    unit VARCHAR(10) NOT NULL,
    net_price_value NUMERIC(19,2),
    net_price_currency VARCHAR(3),
    delivery_date TIMESTAMP,
    plant_code VARCHAR(10),
    storage_location VARCHAR(10),
    received_quantity NUMERIC(15,3) DEFAULT 0,
    UNIQUE(po_id, item_number)
);

CREATE INDEX idx_materials_tenant ON materials(tenant_id);
CREATE INDEX idx_materials_type ON materials(material_type);
CREATE INDEX idx_materials_group ON materials(material_group);
CREATE INDEX idx_vendors_tenant ON vendors(tenant_id);
CREATE INDEX idx_purchase_orders_tenant ON purchase_orders(tenant_id);
CREATE INDEX idx_purchase_orders_vendor ON purchase_orders(vendor_id);
CREATE INDEX idx_purchase_orders_status ON purchase_orders(status);

