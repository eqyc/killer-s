-- Sales Service: Sales Order Tables
-- Migration: 20241231_001_create_sales_orders
-- Description: Create core sales order tables

-- ============================================================================
-- Order Number Sequence Table (for generating sequential order numbers per tenant/year)
-- ============================================================================
CREATE TABLE IF NOT EXISTS sales_order_sequences (
    tenant_id VARCHAR(64) NOT NULL,
    year INTEGER NOT NULL,
    next_sequence BIGINT NOT NULL DEFAULT 1,
    created_at TIMESTAMP NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMP NOT NULL DEFAULT NOW(),
    PRIMARY KEY (tenant_id, year)
);

COMMENT ON TABLE sales_order_sequences IS 'Sales Order: Sequence generator per tenant per year';

-- ============================================================================
-- Sales Orders Table (Main aggregate)
-- ============================================================================
CREATE TABLE IF NOT EXISTS sales_orders (
    id UUID PRIMARY KEY,
    tenant_id VARCHAR(64) NOT NULL,
    order_number VARCHAR(32) NOT NULL,

    -- Order type: 'STANDARD', 'RUSH', 'CASH', 'FREE_OF_CHARGE', 'CONSIGNMENT',
    --             'RETURN', 'CREDIT_MEMO', 'DEBIT_MEMO', 'SCHEDULING_AGREEMENT'
    order_type VARCHAR(30) NOT NULL,

    -- Status: 'DRAFT', 'SUBMITTED', 'PENDING_APPROVAL', 'APPROVED', 'REJECTED',
    --         'PROCESSING', 'PARTIALLY_DELIVERED', 'FULLY_DELIVERED',
    --         'PARTIALLY_INVOICED', 'FULLY_INVOICED', 'COMPLETED', 'CANCELLED'
    status VARCHAR(30) NOT NULL DEFAULT 'DRAFT',

    -- Organization data
    sales_organization VARCHAR(10) NOT NULL,
    distribution_channel VARCHAR(10) NOT NULL,
    division VARCHAR(10) NOT NULL,
    sales_office VARCHAR(10),
    sales_group VARCHAR(10),

    -- Pricing & Currency
    currency_code CHAR(3) NOT NULL,
    payment_terms VARCHAR(10),
    incoterms_code VARCHAR(10),
    incoterms_location VARCHAR(100),

    -- Dates
    order_date TIMESTAMP NOT NULL,
    pricing_date TIMESTAMP NOT NULL,
    requested_delivery_date TIMESTAMP,

    -- Shipping & Billing controls
    shipping_condition VARCHAR(10),
    delivery_block VARCHAR(10),
    billing_block VARCHAR(10),

    -- Reference documents
    quotation_id UUID,
    contract_id UUID,
    customer_reference VARCHAR(100),
    external_reference VARCHAR(100),

    -- Notes
    notes TEXT,

    -- Complex data stored as JSON
    pricing_data JSONB,
    credit_check_data JSONB,

    -- Audit fields
    created_at TIMESTAMP NOT NULL DEFAULT NOW(),
    created_by VARCHAR(128) NOT NULL,
    updated_at TIMESTAMP NOT NULL DEFAULT NOW(),
    updated_by VARCHAR(128) NOT NULL,

    -- Version for optimistic locking
    version BIGINT NOT NULL DEFAULT 1,

    -- Constraints
    CONSTRAINT uq_order_number_tenant UNIQUE (tenant_id, order_number),
    CONSTRAINT chk_order_type CHECK (order_type IN (
        'STANDARD', 'RUSH', 'CASH', 'FREE_OF_CHARGE', 'CONSIGNMENT',
        'RETURN', 'CREDIT_MEMO', 'DEBIT_MEMO', 'SCHEDULING_AGREEMENT'
    )),
    CONSTRAINT chk_order_status CHECK (status IN (
        'DRAFT', 'SUBMITTED', 'PENDING_APPROVAL', 'APPROVED', 'REJECTED',
        'PROCESSING', 'PARTIALLY_DELIVERED', 'FULLY_DELIVERED',
        'PARTIALLY_INVOICED', 'FULLY_INVOICED', 'COMPLETED', 'CANCELLED'
    ))
);

-- Indexes for common queries
CREATE INDEX IF NOT EXISTS idx_so_tenant ON sales_orders(tenant_id);
CREATE INDEX IF NOT EXISTS idx_so_status ON sales_orders(tenant_id, status);
CREATE INDEX IF NOT EXISTS idx_so_order_type ON sales_orders(tenant_id, order_type);
CREATE INDEX IF NOT EXISTS idx_so_sales_org ON sales_orders(tenant_id, sales_organization);
CREATE INDEX IF NOT EXISTS idx_so_order_date ON sales_orders(tenant_id, order_date DESC);
CREATE INDEX IF NOT EXISTS idx_so_customer_ref ON sales_orders(tenant_id, customer_reference);
CREATE INDEX IF NOT EXISTS idx_so_updated ON sales_orders(updated_at DESC);

-- GIN index for JSONB credit check status queries
CREATE INDEX IF NOT EXISTS idx_so_credit_status ON sales_orders
    USING GIN ((credit_check_data->'status'));

COMMENT ON TABLE sales_orders IS 'Sales Order: Main aggregate root table';

-- ============================================================================
-- Sales Order Partners Table
-- ============================================================================
CREATE TABLE IF NOT EXISTS sales_order_partners (
    id UUID PRIMARY KEY,
    order_id UUID NOT NULL REFERENCES sales_orders(id) ON DELETE CASCADE,

    -- Partner function: 'SOLD_TO', 'SHIP_TO', 'BILL_TO', 'PAYER', 'OTHER'
    partner_function VARCHAR(20) NOT NULL,

    -- Partner reference (from MDG Business Partner)
    business_partner_id UUID NOT NULL,
    bp_number VARCHAR(32) NOT NULL,
    name VARCHAR(255) NOT NULL,

    -- Override address (JSON, null if using BP default)
    address_override JSONB,

    -- Audit
    created_at TIMESTAMP NOT NULL DEFAULT NOW(),

    CONSTRAINT chk_partner_function CHECK (partner_function IN (
        'SOLD_TO', 'SHIP_TO', 'BILL_TO', 'PAYER', 'OTHER'
    ))
);

CREATE INDEX IF NOT EXISTS idx_so_partners_order ON sales_order_partners(order_id);
CREATE INDEX IF NOT EXISTS idx_so_partners_bp ON sales_order_partners(business_partner_id);

COMMENT ON TABLE sales_order_partners IS 'Sales Order: Partner functions (Sold-to, Ship-to, Bill-to, Payer)';

-- ============================================================================
-- Sales Order Items Table
-- ============================================================================
CREATE TABLE IF NOT EXISTS sales_order_items (
    id UUID PRIMARY KEY,
    order_id UUID NOT NULL REFERENCES sales_orders(id) ON DELETE CASCADE,

    -- Item identification
    item_number INTEGER NOT NULL,

    -- Item category: 'STANDARD', 'FREE', 'SERVICE', 'TEXT', 'RETURN', 'KIT_HEADER', 'KIT_COMPONENT'
    category VARCHAR(20) NOT NULL DEFAULT 'STANDARD',

    -- Item status: 'OPEN', 'CONFIRMED', 'PARTIALLY_DELIVERED', 'FULLY_DELIVERED',
    --              'PARTIALLY_INVOICED', 'FULLY_INVOICED', 'COMPLETED', 'REJECTED'
    status VARCHAR(30) NOT NULL DEFAULT 'OPEN',

    -- Material reference (from Materials Service)
    material_id UUID NOT NULL,
    material_number VARCHAR(40) NOT NULL,
    material_description VARCHAR(255) NOT NULL,
    customer_material_number VARCHAR(40),

    -- Location
    plant VARCHAR(10) NOT NULL,
    storage_location VARCHAR(10),
    shipping_point VARCHAR(10),

    -- Quantities (stored as string to avoid precision issues)
    ordered_quantity VARCHAR(50) NOT NULL,
    ordered_unit VARCHAR(10) NOT NULL,
    confirmed_quantity VARCHAR(50),
    delivered_quantity VARCHAR(50),
    invoiced_quantity VARCHAR(50),

    -- Pricing (JSON)
    pricing_data JSONB,

    -- Dates
    requested_delivery_date TIMESTAMP,
    confirmed_delivery_date TIMESTAMP,

    -- Rejection
    rejection_reason_code VARCHAR(20),
    rejection_reason_text VARCHAR(255),

    -- Hierarchy
    higher_level_item INTEGER,
    reference_item INTEGER,

    -- Notes
    notes TEXT,

    -- Audit
    created_at TIMESTAMP NOT NULL DEFAULT NOW(),

    CONSTRAINT chk_item_category CHECK (category IN (
        'STANDARD', 'FREE', 'SERVICE', 'TEXT', 'RETURN', 'KIT_HEADER', 'KIT_COMPONENT'
    )),
    CONSTRAINT chk_item_status CHECK (status IN (
        'OPEN', 'CONFIRMED', 'PARTIALLY_DELIVERED', 'FULLY_DELIVERED',
        'PARTIALLY_INVOICED', 'FULLY_INVOICED', 'COMPLETED', 'REJECTED'
    ))
);

CREATE INDEX IF NOT EXISTS idx_so_items_order ON sales_order_items(order_id);
CREATE INDEX IF NOT EXISTS idx_so_items_material ON sales_order_items(material_id);
CREATE INDEX IF NOT EXISTS idx_so_items_plant ON sales_order_items(plant);

COMMENT ON TABLE sales_order_items IS 'Sales Order: Line items (materials, quantities, pricing)';

-- ============================================================================
-- Sales Order Schedule Lines Table
-- ============================================================================
CREATE TABLE IF NOT EXISTS sales_order_schedule_lines (
    id UUID PRIMARY KEY,
    item_id UUID NOT NULL REFERENCES sales_order_items(id) ON DELETE CASCADE,

    -- Schedule line identification
    schedule_line_number INTEGER NOT NULL,

    -- Category: 'DELIVERY', 'RETURN'
    category VARCHAR(20) NOT NULL DEFAULT 'DELIVERY',

    -- Quantities
    quantity VARCHAR(50) NOT NULL,
    unit VARCHAR(10) NOT NULL,
    confirmed_quantity VARCHAR(50),

    -- Dates
    delivery_date TIMESTAMP NOT NULL,
    confirmed_date TIMESTAMP,

    -- ATP check result
    atp_check_date TIMESTAMP,
    atp_category VARCHAR(20),

    -- Audit
    created_at TIMESTAMP NOT NULL DEFAULT NOW(),

    CONSTRAINT chk_schedule_category CHECK (category IN ('DELIVERY', 'RETURN'))
);

CREATE INDEX IF NOT EXISTS idx_so_schedule_item ON sales_order_schedule_lines(item_id);
CREATE INDEX IF NOT EXISTS idx_so_schedule_date ON sales_order_schedule_lines(delivery_date);

COMMENT ON TABLE sales_order_schedule_lines IS 'Sales Order: Item schedule lines for delivery planning';

-- ============================================================================
-- Sales Order Texts Table
-- ============================================================================
CREATE TABLE IF NOT EXISTS sales_order_texts (
    id UUID PRIMARY KEY,
    order_id UUID NOT NULL REFERENCES sales_orders(id) ON DELETE CASCADE,
    item_id UUID REFERENCES sales_order_items(id) ON DELETE CASCADE,

    -- Text type: 'HEADER', 'INTERNAL', 'SHIPPING', 'BILLING', 'PACKING'
    text_type VARCHAR(20) NOT NULL,

    -- Language and content
    language_code CHAR(2) NOT NULL DEFAULT 'zh',
    content TEXT NOT NULL,

    -- Audit
    created_at TIMESTAMP NOT NULL DEFAULT NOW(),

    CONSTRAINT chk_text_type CHECK (text_type IN (
        'HEADER', 'INTERNAL', 'SHIPPING', 'BILLING', 'PACKING'
    ))
);

CREATE INDEX IF NOT EXISTS idx_so_texts_order ON sales_order_texts(order_id);
CREATE INDEX IF NOT EXISTS idx_so_texts_item ON sales_order_texts(item_id) WHERE item_id IS NOT NULL;

COMMENT ON TABLE sales_order_texts IS 'Sales Order: Header and item text notes';

-- ============================================================================
-- Sales Order Attachments Table
-- ============================================================================
CREATE TABLE IF NOT EXISTS sales_order_attachments (
    id UUID PRIMARY KEY,
    order_id UUID NOT NULL REFERENCES sales_orders(id) ON DELETE CASCADE,

    -- File metadata
    file_name VARCHAR(255) NOT NULL,
    mime_type VARCHAR(100) NOT NULL,
    file_size BIGINT NOT NULL,
    storage_url VARCHAR(1024) NOT NULL,

    -- Audit
    uploaded_at TIMESTAMP NOT NULL DEFAULT NOW(),
    uploaded_by VARCHAR(128) NOT NULL
);

CREATE INDEX IF NOT EXISTS idx_so_attachments_order ON sales_order_attachments(order_id);

COMMENT ON TABLE sales_order_attachments IS 'Sales Order: File attachments';

-- ============================================================================
-- Quotations Table (Pre-sales document)
-- ============================================================================
CREATE TABLE IF NOT EXISTS quotations (
    id UUID PRIMARY KEY,
    tenant_id VARCHAR(64) NOT NULL,
    quotation_number VARCHAR(32) NOT NULL,

    -- Status: 'DRAFT', 'SENT', 'ACCEPTED', 'REJECTED', 'EXPIRED', 'CONVERTED'
    status VARCHAR(20) NOT NULL DEFAULT 'DRAFT',

    -- Organization data
    sales_organization VARCHAR(10) NOT NULL,
    distribution_channel VARCHAR(10) NOT NULL,
    division VARCHAR(10) NOT NULL,

    -- Partners
    sold_to_party_id UUID NOT NULL,
    sold_to_bp_number VARCHAR(32) NOT NULL,
    sold_to_name VARCHAR(255) NOT NULL,
    ship_to_party_id UUID,
    ship_to_bp_number VARCHAR(32),
    ship_to_name VARCHAR(255),

    -- Validity
    valid_from TIMESTAMP NOT NULL,
    valid_to TIMESTAMP NOT NULL,

    -- Pricing
    currency_code CHAR(3) NOT NULL,
    pricing_data JSONB,

    -- Reference
    inquiry_id UUID,
    customer_reference VARCHAR(100),

    -- Converted order reference
    converted_order_id UUID,

    -- Audit
    created_at TIMESTAMP NOT NULL DEFAULT NOW(),
    created_by VARCHAR(128) NOT NULL,
    updated_at TIMESTAMP NOT NULL DEFAULT NOW(),
    updated_by VARCHAR(128) NOT NULL,

    -- Version
    version BIGINT NOT NULL DEFAULT 1,

    CONSTRAINT uq_quotation_number_tenant UNIQUE (tenant_id, quotation_number),
    CONSTRAINT chk_quotation_status CHECK (status IN (
        'DRAFT', 'SENT', 'ACCEPTED', 'REJECTED', 'EXPIRED', 'CONVERTED'
    ))
);

CREATE INDEX IF NOT EXISTS idx_quot_tenant ON quotations(tenant_id);
CREATE INDEX IF NOT EXISTS idx_quot_status ON quotations(tenant_id, status);
CREATE INDEX IF NOT EXISTS idx_quot_sold_to ON quotations(sold_to_party_id);
CREATE INDEX IF NOT EXISTS idx_quot_valid_to ON quotations(tenant_id, valid_to);

COMMENT ON TABLE quotations IS 'Sales Quotation: Pre-sales document';

-- ============================================================================
-- Quotation Items Table
-- ============================================================================
CREATE TABLE IF NOT EXISTS quotation_items (
    id UUID PRIMARY KEY,
    quotation_id UUID NOT NULL REFERENCES quotations(id) ON DELETE CASCADE,

    -- Item identification
    item_number INTEGER NOT NULL,

    -- Material
    material_id UUID NOT NULL,
    material_number VARCHAR(40) NOT NULL,
    material_description VARCHAR(255) NOT NULL,

    -- Quantity
    quantity VARCHAR(50) NOT NULL,
    unit VARCHAR(10) NOT NULL,

    -- Pricing (JSON)
    pricing_data JSONB,

    -- Delivery date
    delivery_date TIMESTAMP,

    -- Audit
    created_at TIMESTAMP NOT NULL DEFAULT NOW()
);

CREATE INDEX IF NOT EXISTS idx_quot_items_quot ON quotation_items(quotation_id);

COMMENT ON TABLE quotation_items IS 'Sales Quotation: Line items';

-- ============================================================================
-- Quotation Number Sequence Table
-- ============================================================================
CREATE TABLE IF NOT EXISTS quotation_sequences (
    tenant_id VARCHAR(64) NOT NULL,
    year INTEGER NOT NULL,
    next_sequence BIGINT NOT NULL DEFAULT 1,
    created_at TIMESTAMP NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMP NOT NULL DEFAULT NOW(),
    PRIMARY KEY (tenant_id, year)
);

COMMENT ON TABLE quotation_sequences IS 'Sales Quotation: Sequence generator per tenant per year';

-- ============================================================================
-- Sales Order Events Table (for event sourcing / audit trail)
-- ============================================================================
CREATE TABLE IF NOT EXISTS sales_order_events (
    id UUID PRIMARY KEY,
    order_id UUID NOT NULL,
    tenant_id VARCHAR(64) NOT NULL,

    -- Event type
    event_type VARCHAR(50) NOT NULL,

    -- Event payload (JSON)
    event_data JSONB NOT NULL,

    -- Audit
    occurred_at TIMESTAMP NOT NULL DEFAULT NOW(),
    actor_id VARCHAR(128)
);

CREATE INDEX IF NOT EXISTS idx_so_events_order ON sales_order_events(order_id);
CREATE INDEX IF NOT EXISTS idx_so_events_type ON sales_order_events(tenant_id, event_type);
CREATE INDEX IF NOT EXISTS idx_so_events_time ON sales_order_events(occurred_at DESC);

COMMENT ON TABLE sales_order_events IS 'Sales Order: Domain events for audit trail and event sourcing';

-- ============================================================================
-- Enable extensions
-- ============================================================================
CREATE EXTENSION IF NOT EXISTS pg_trgm;

-- ============================================================================
-- Table Comments Summary
-- ============================================================================
COMMENT ON TABLE sales_order_sequences IS 'Sequence generator for sales order numbers (per tenant per year)';
COMMENT ON TABLE sales_orders IS 'Sales Order aggregate root - main order header';
COMMENT ON TABLE sales_order_partners IS 'Sales Order partner functions (sold-to, ship-to, bill-to, payer)';
COMMENT ON TABLE sales_order_items IS 'Sales Order line items with materials and quantities';
COMMENT ON TABLE sales_order_schedule_lines IS 'Sales Order schedule lines for delivery planning';
COMMENT ON TABLE sales_order_texts IS 'Sales Order header and item texts';
COMMENT ON TABLE sales_order_attachments IS 'Sales Order file attachments';
COMMENT ON TABLE quotations IS 'Sales Quotation header (pre-sales document)';
COMMENT ON TABLE quotation_items IS 'Sales Quotation line items';
COMMENT ON TABLE quotation_sequences IS 'Sequence generator for quotation numbers';
COMMENT ON TABLE sales_order_events IS 'Sales Order domain events for audit/event sourcing';
