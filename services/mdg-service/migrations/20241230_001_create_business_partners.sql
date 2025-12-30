-- MDG Service: Business Partner Tables
-- Migration: 20241230_001_create_business_partners
-- Description: Create core business partner tables

-- ============================================================================
-- BP Number Sequence Table (for generating sequential BP numbers per tenant)
-- ============================================================================
CREATE TABLE IF NOT EXISTS mdg_bp_sequences (
    tenant_id VARCHAR(64) NOT NULL,
    next_sequence BIGINT NOT NULL DEFAULT 1,
    created_at TIMESTAMP NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMP NOT NULL DEFAULT NOW(),
    PRIMARY KEY (tenant_id)
);

-- ============================================================================
-- Business Partners Table (Main aggregate)
-- ============================================================================
CREATE TABLE IF NOT EXISTS mdg_business_partners (
    id UUID PRIMARY KEY,
    tenant_id VARCHAR(64) NOT NULL,
    bp_number VARCHAR(32) NOT NULL,

    -- Category: 'ORGANIZATION' or 'PERSON'
    category VARCHAR(20) NOT NULL,

    -- Status: 'ACTIVE', 'BLOCKED', 'ARCHIVED'
    status VARCHAR(20) NOT NULL DEFAULT 'ACTIVE',

    -- Organization data (JSON, null for persons)
    organization_data JSONB,

    -- Person data (JSON, null for organizations)
    person_data JSONB,

    -- Industry classification
    industry_code VARCHAR(20),
    industry_description VARCHAR(255),

    -- Audit fields
    created_at TIMESTAMP NOT NULL DEFAULT NOW(),
    created_by VARCHAR(128) NOT NULL,
    updated_at TIMESTAMP NOT NULL DEFAULT NOW(),
    updated_by VARCHAR(128) NOT NULL,

    -- Version for optimistic locking
    version BIGINT NOT NULL DEFAULT 1,

    -- Constraints
    CONSTRAINT uq_bp_number_tenant UNIQUE (tenant_id, bp_number),
    CONSTRAINT chk_category CHECK (category IN ('ORGANIZATION', 'PERSON')),
    CONSTRAINT chk_status CHECK (status IN ('ACTIVE', 'BLOCKED', 'ARCHIVED'))
);

-- Indexes for common queries
CREATE INDEX IF NOT EXISTS idx_bp_tenant ON mdg_business_partners(tenant_id);
CREATE INDEX IF NOT EXISTS idx_bp_status ON mdg_business_partners(tenant_id, status);
CREATE INDEX IF NOT EXISTS idx_bp_category ON mdg_business_partners(tenant_id, category);
CREATE INDEX IF NOT EXISTS idx_bp_industry ON mdg_business_partners(tenant_id, industry_code);
CREATE INDEX IF NOT EXISTS idx_bp_updated ON mdg_business_partners(updated_at DESC);

-- Full-text search index on organization/person names
CREATE INDEX IF NOT EXISTS idx_bp_org_name ON mdg_business_partners
    USING GIN ((organization_data->>'legal_name') gin_trgm_ops)
    WHERE organization_data IS NOT NULL;

CREATE INDEX IF NOT EXISTS idx_bp_person_name ON mdg_business_partners
    USING GIN (((person_data->>'first_name') || ' ' || (person_data->>'last_name')) gin_trgm_ops)
    WHERE person_data IS NOT NULL;

-- ============================================================================
-- Business Partner Roles Table
-- ============================================================================
CREATE TABLE IF NOT EXISTS mdg_business_partner_roles (
    id UUID PRIMARY KEY,
    business_partner_id UUID NOT NULL REFERENCES mdg_business_partners(id) ON DELETE CASCADE,
    tenant_id VARCHAR(64) NOT NULL,

    -- Role type: 'CUSTOMER', 'VENDOR', 'EMPLOYEE', 'CONTACT_PERSON', 'PROSPECT'
    role_type VARCHAR(20) NOT NULL,

    -- Role-specific data (JSON)
    role_data JSONB,

    -- Validity period
    valid_from TIMESTAMP,
    valid_to TIMESTAMP,

    -- Status
    is_active BOOLEAN NOT NULL DEFAULT TRUE,

    -- Audit
    created_at TIMESTAMP NOT NULL DEFAULT NOW(),

    CONSTRAINT chk_role_type CHECK (role_type IN ('CUSTOMER', 'VENDOR', 'EMPLOYEE', 'CONTACT_PERSON', 'PROSPECT'))
);

CREATE INDEX IF NOT EXISTS idx_bp_roles_bp ON mdg_business_partner_roles(business_partner_id);
CREATE INDEX IF NOT EXISTS idx_bp_roles_type ON mdg_business_partner_roles(tenant_id, role_type, is_active);

-- ============================================================================
-- Business Partner Addresses Table
-- ============================================================================
CREATE TABLE IF NOT EXISTS mdg_business_partner_addresses (
    id UUID PRIMARY KEY,
    business_partner_id UUID NOT NULL REFERENCES mdg_business_partners(id) ON DELETE CASCADE,
    tenant_id VARCHAR(64) NOT NULL,

    -- Address type: 'BILLING', 'SHIPPING', 'REGISTERED', 'CORRESPONDENCE'
    address_type VARCHAR(20) NOT NULL,

    -- Address fields
    street VARCHAR(255),
    house_number VARCHAR(20),
    postal_code VARCHAR(20) NOT NULL,
    city VARCHAR(100) NOT NULL,
    region VARCHAR(100),
    country_code CHAR(2) NOT NULL,

    -- Flags
    is_default BOOLEAN NOT NULL DEFAULT FALSE,

    -- Validity period
    valid_from TIMESTAMP,
    valid_to TIMESTAMP,

    -- Audit
    created_at TIMESTAMP NOT NULL DEFAULT NOW(),

    CONSTRAINT chk_address_type CHECK (address_type IN ('BILLING', 'SHIPPING', 'REGISTERED', 'CORRESPONDENCE'))
);

CREATE INDEX IF NOT EXISTS idx_bp_addresses_bp ON mdg_business_partner_addresses(business_partner_id);
CREATE INDEX IF NOT EXISTS idx_bp_addresses_country ON mdg_business_partner_addresses(tenant_id, country_code);

-- ============================================================================
-- Business Partner Contacts Table
-- ============================================================================
CREATE TABLE IF NOT EXISTS mdg_business_partner_contacts (
    id UUID PRIMARY KEY,
    business_partner_id UUID NOT NULL REFERENCES mdg_business_partners(id) ON DELETE CASCADE,
    tenant_id VARCHAR(64) NOT NULL,

    -- Contact type: 'PHONE', 'MOBILE', 'FAX', 'EMAIL', 'WEBSITE'
    contact_type VARCHAR(20) NOT NULL,

    -- Contact value
    value VARCHAR(255) NOT NULL,

    -- Flags
    is_primary BOOLEAN NOT NULL DEFAULT FALSE,

    -- Description
    description VARCHAR(255),

    -- Audit
    created_at TIMESTAMP NOT NULL DEFAULT NOW(),

    CONSTRAINT chk_contact_type CHECK (contact_type IN ('PHONE', 'MOBILE', 'FAX', 'EMAIL', 'WEBSITE'))
);

CREATE INDEX IF NOT EXISTS idx_bp_contacts_bp ON mdg_business_partner_contacts(business_partner_id);
CREATE INDEX IF NOT EXISTS idx_bp_contacts_email ON mdg_business_partner_contacts(tenant_id, value)
    WHERE contact_type = 'EMAIL';

-- ============================================================================
-- Business Partner Bank Accounts Table
-- ============================================================================
CREATE TABLE IF NOT EXISTS mdg_business_partner_bank_accounts (
    id UUID PRIMARY KEY,
    business_partner_id UUID NOT NULL REFERENCES mdg_business_partners(id) ON DELETE CASCADE,
    tenant_id VARCHAR(64) NOT NULL,

    -- Bank details
    bank_code VARCHAR(20) NOT NULL,
    bank_name VARCHAR(100) NOT NULL,
    account_number VARCHAR(50) NOT NULL,
    iban VARCHAR(34),
    currency_code CHAR(3) NOT NULL,
    account_holder VARCHAR(100) NOT NULL,

    -- Flags
    is_default BOOLEAN NOT NULL DEFAULT FALSE,

    -- Validity period
    valid_from TIMESTAMP,
    valid_to TIMESTAMP,

    -- Audit
    created_at TIMESTAMP NOT NULL DEFAULT NOW()
);

CREATE INDEX IF NOT EXISTS idx_bp_banks_bp ON mdg_business_partner_bank_accounts(business_partner_id);

-- ============================================================================
-- Business Partner Tax Info Table
-- ============================================================================
CREATE TABLE IF NOT EXISTS mdg_business_partner_tax_info (
    id UUID PRIMARY KEY,
    business_partner_id UUID NOT NULL REFERENCES mdg_business_partners(id) ON DELETE CASCADE,
    tenant_id VARCHAR(64) NOT NULL,

    -- Tax details
    tax_type VARCHAR(20) NOT NULL,
    tax_number VARCHAR(50) NOT NULL,
    country_code CHAR(2) NOT NULL,

    -- Validity period
    valid_from TIMESTAMP,
    valid_to TIMESTAMP,

    -- Audit
    created_at TIMESTAMP NOT NULL DEFAULT NOW()
);

CREATE INDEX IF NOT EXISTS idx_bp_tax_bp ON mdg_business_partner_tax_info(business_partner_id);
CREATE INDEX IF NOT EXISTS idx_bp_tax_number ON mdg_business_partner_tax_info(tenant_id, tax_type, tax_number);

-- ============================================================================
-- Enable trigram extension for fuzzy text search
-- ============================================================================
CREATE EXTENSION IF NOT EXISTS pg_trgm;

-- ============================================================================
-- Comments for documentation
-- ============================================================================
COMMENT ON TABLE mdg_business_partners IS 'Master Data: Business Partner aggregate root';
COMMENT ON TABLE mdg_business_partner_roles IS 'Business Partner roles (Customer, Vendor, Employee, etc.)';
COMMENT ON TABLE mdg_business_partner_addresses IS 'Business Partner addresses';
COMMENT ON TABLE mdg_business_partner_contacts IS 'Business Partner contact information';
COMMENT ON TABLE mdg_business_partner_bank_accounts IS 'Business Partner bank account details';
COMMENT ON TABLE mdg_business_partner_tax_info IS 'Business Partner tax registration information';
