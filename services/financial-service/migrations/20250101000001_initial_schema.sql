-- Financial Service 初始化数据库架构
-- 创建时间: 2025-01-01
-- 描述: 创建科目表、总账科目、公司代码、会计凭证等核心表

-- ============================================================================
-- 1. 科目表 (Chart of Accounts)
-- ============================================================================
CREATE TABLE IF NOT EXISTS chart_of_accounts (
    id UUID PRIMARY KEY,
    tenant_id VARCHAR(50) NOT NULL,
    code VARCHAR(4) NOT NULL,
    name VARCHAR(100) NOT NULL,
    language VARCHAR(2),
    description TEXT,
    is_active BOOLEAN DEFAULT true,
    created_at TIMESTAMP NOT NULL DEFAULT NOW(),
    created_by VARCHAR(50),
    updated_at TIMESTAMP,
    updated_by VARCHAR(50),
    version INTEGER NOT NULL DEFAULT 1,
    UNIQUE(tenant_id, code)
);

CREATE INDEX idx_chart_of_accounts_tenant_id ON chart_of_accounts(tenant_id);
CREATE INDEX idx_chart_of_accounts_code ON chart_of_accounts(code);
CREATE INDEX idx_chart_of_accounts_is_active ON chart_of_accounts(is_active);

COMMENT ON TABLE chart_of_accounts IS '科目表 - 定义会计科目的组织结构';
COMMENT ON COLUMN chart_of_accounts.code IS '科目表代码，如 "INT" (国际), "CHN" (中国)';
COMMENT ON COLUMN chart_of_accounts.language IS '主要语言，如 "zh", "en"';
COMMENT ON COLUMN chart_of_accounts.version IS '乐观锁版本号';

-- ============================================================================
-- 2. 总账科目 (GL Accounts)
-- ============================================================================
CREATE TABLE IF NOT EXISTS gl_accounts (
    id UUID PRIMARY KEY,
    tenant_id VARCHAR(50) NOT NULL,
    chart_of_accounts_id UUID NOT NULL REFERENCES chart_of_accounts(id),
    account_number VARCHAR(10) NOT NULL,
    account_name VARCHAR(100) NOT NULL,
    account_name_en VARCHAR(100),
    account_group VARCHAR(20),
    account_type VARCHAR(20) NOT NULL,

    -- 层次结构
    parent_account_id UUID REFERENCES gl_accounts(id),
    level INTEGER NOT NULL DEFAULT 1,
    hierarchy_path TEXT,
    is_header BOOLEAN DEFAULT false,

    -- 科目属性
    is_balance_sheet_account BOOLEAN DEFAULT false,
    is_pl_account BOOLEAN DEFAULT false,
    posting_allowed BOOLEAN DEFAULT true,
    line_item_display BOOLEAN DEFAULT false,
    open_item_management BOOLEAN DEFAULT false,

    -- 货币设置
    currency_type VARCHAR(20) NOT NULL DEFAULT 'LOCAL',
    account_currency VARCHAR(3),
    exchange_rate_required BOOLEAN DEFAULT false,

    -- 税务
    tax_relevant BOOLEAN DEFAULT false,

    -- 审计字段
    created_at TIMESTAMP NOT NULL DEFAULT NOW(),
    created_by VARCHAR(50),
    updated_at TIMESTAMP,
    updated_by VARCHAR(50),
    version INTEGER NOT NULL DEFAULT 1,

    UNIQUE(chart_of_accounts_id, account_number)
);

CREATE INDEX idx_gl_accounts_tenant_id ON gl_accounts(tenant_id);
CREATE INDEX idx_gl_accounts_chart_id ON gl_accounts(chart_of_accounts_id);
CREATE INDEX idx_gl_accounts_number ON gl_accounts(account_number);
CREATE INDEX idx_gl_accounts_type ON gl_accounts(account_type);
CREATE INDEX idx_gl_accounts_parent ON gl_accounts(parent_account_id);
CREATE INDEX idx_gl_accounts_posting_allowed ON gl_accounts(posting_allowed);

COMMENT ON TABLE gl_accounts IS '总账科目 - 定义具体的会计科目';
COMMENT ON COLUMN gl_accounts.account_number IS '科目编号，最多10位';
COMMENT ON COLUMN gl_accounts.is_header IS '是否为统驭科目（不能直接过账）';
COMMENT ON COLUMN gl_accounts.line_item_display IS '是否管理行项目';
COMMENT ON COLUMN gl_accounts.open_item_management IS '是否管理未清项';
COMMENT ON COLUMN gl_accounts.currency_type IS 'LOCAL: 本位币, FOREIGN: 外币, DUAL: 双币';

-- ============================================================================
-- 3. 公司代码 (Company Codes)
-- ============================================================================
CREATE TABLE IF NOT EXISTS company_codes (
    id UUID PRIMARY KEY,
    tenant_id VARCHAR(50) NOT NULL,
    code VARCHAR(4) NOT NULL,
    name VARCHAR(100) NOT NULL,
    country VARCHAR(2),
    currency VARCHAR(3) NOT NULL,
    language VARCHAR(2),
    fiscal_year_variant VARCHAR(4),
    chart_of_accounts_code VARCHAR(4),
    field_status_variant VARCHAR(4),
    posting_period_variant VARCHAR(4),

    -- 地址信息
    street VARCHAR(100),
    city VARCHAR(50),
    postal_code VARCHAR(20),
    region VARCHAR(50),

    -- 审计字段
    created_at TIMESTAMP NOT NULL DEFAULT NOW(),
    created_by VARCHAR(50),
    updated_at TIMESTAMP,
    updated_by VARCHAR(50),
    version INTEGER NOT NULL DEFAULT 1,

    UNIQUE(tenant_id, code)
);

CREATE INDEX idx_company_codes_tenant_id ON company_codes(tenant_id);
CREATE INDEX idx_company_codes_code ON company_codes(code);
CREATE INDEX idx_company_codes_country ON company_codes(country);
CREATE INDEX idx_company_codes_currency ON company_codes(currency);

COMMENT ON TABLE company_codes IS '公司代码 - 代表法人实体或业务单元';
COMMENT ON COLUMN company_codes.code IS '公司代码，如 "1000"';
COMMENT ON COLUMN company_codes.currency IS '本位币 ISO 代码';
COMMENT ON COLUMN company_codes.fiscal_year_variant IS '会计年度变式代码';
COMMENT ON COLUMN company_codes.field_status_variant IS '字段状态变式';
COMMENT ON COLUMN company_codes.posting_period_variant IS '过账期间变式';

-- ============================================================================
-- 4. 会计凭证 (Accounting Documents)
-- ============================================================================
CREATE TABLE IF NOT EXISTS accounting_documents (
    id UUID PRIMARY KEY,
    tenant_id VARCHAR(50) NOT NULL,
    company_code VARCHAR(4) NOT NULL,
    document_number VARCHAR(10) NOT NULL,
    fiscal_year INTEGER NOT NULL,

    -- 凭证信息
    document_date TIMESTAMP NOT NULL,
    posting_date TIMESTAMP NOT NULL,
    document_type VARCHAR(2) NOT NULL,
    reference VARCHAR(50),
    header_text TEXT,
    currency VARCHAR(3) NOT NULL,

    -- 状态
    status VARCHAR(20) NOT NULL DEFAULT 'DRAFT',
    posted_at TIMESTAMP,
    posted_by VARCHAR(50),

    -- 冲销信息
    reversal_reason TEXT,
    reversed_document_id UUID REFERENCES accounting_documents(id),
    reversing_document_id UUID REFERENCES accounting_documents(id),

    -- 审计字段
    created_at TIMESTAMP NOT NULL DEFAULT NOW(),
    created_by VARCHAR(50),
    updated_at TIMESTAMP,
    updated_by VARCHAR(50),
    version INTEGER NOT NULL DEFAULT 1,

    UNIQUE(company_code, fiscal_year, document_number)
);

CREATE INDEX idx_accounting_documents_tenant_id ON accounting_documents(tenant_id);
CREATE INDEX idx_accounting_documents_company_code ON accounting_documents(company_code);
CREATE INDEX idx_accounting_documents_fiscal_year ON accounting_documents(fiscal_year);
CREATE INDEX idx_accounting_documents_number ON accounting_documents(document_number);
CREATE INDEX idx_accounting_documents_type ON accounting_documents(document_type);
CREATE INDEX idx_accounting_documents_status ON accounting_documents(status);
CREATE INDEX idx_accounting_documents_posting_date ON accounting_documents(posting_date);
CREATE INDEX idx_accounting_documents_reversed_id ON accounting_documents(reversed_document_id);

COMMENT ON TABLE accounting_documents IS '会计凭证 - 记录财务交易的表头';
COMMENT ON COLUMN accounting_documents.document_number IS '凭证号';
COMMENT ON COLUMN accounting_documents.fiscal_year IS '会计年度（4位）';
COMMENT ON COLUMN accounting_documents.status IS 'DRAFT: 草稿, POSTED: 已过账, REVERSED: 已冲销, CLEARED: 已清账';

-- ============================================================================
-- 5. 凭证行项目 (Document Line Items)
-- ============================================================================
CREATE TABLE IF NOT EXISTS document_line_items (
    id UUID PRIMARY KEY,
    document_id UUID NOT NULL REFERENCES accounting_documents(id) ON DELETE CASCADE,
    line_number INTEGER NOT NULL,
    gl_account VARCHAR(10) NOT NULL,

    -- 金额
    amount_local_value NUMERIC(19,2) NOT NULL,
    amount_local_currency VARCHAR(3) NOT NULL,
    amount_document_value NUMERIC(19,2),
    amount_document_currency VARCHAR(3),
    debit_credit VARCHAR(10) NOT NULL,

    -- 汇率（外币时）
    exchange_rate NUMERIC(15,6),

    -- 业务伙伴
    business_partner_id UUID,
    business_partner_type VARCHAR(20),

    -- 成本对象
    cost_center VARCHAR(10),
    profit_center VARCHAR(10),

    -- 税务
    tax_code VARCHAR(2),
    tax_amount_value NUMERIC(19,2),
    tax_amount_currency VARCHAR(3),

    -- 付款信息
    payment_terms VARCHAR(4),
    due_date TIMESTAMP,

    -- 清账
    clearing_document_id UUID,
    clearing_date TIMESTAMP,

    -- 文本
    item_text TEXT,
    reference_key VARCHAR(50),

    UNIQUE(document_id, line_number)
);

CREATE INDEX idx_document_line_items_document_id ON document_line_items(document_id);
CREATE INDEX idx_document_line_items_gl_account ON document_line_items(gl_account);
CREATE INDEX idx_document_line_items_business_partner ON document_line_items(business_partner_id);
CREATE INDEX idx_document_line_items_cost_center ON document_line_items(cost_center);
CREATE INDEX idx_document_line_items_profit_center ON document_line_items(profit_center);
CREATE INDEX idx_document_line_items_clearing ON document_line_items(clearing_document_id);
CREATE INDEX idx_document_line_items_debit_credit ON document_line_items(debit_credit);

COMMENT ON TABLE document_line_items IS '凭证行项目 - 记录每笔交易的明细';
COMMENT ON COLUMN document_line_items.debit_credit IS 'DEBIT: 借方, CREDIT: 贷方';
COMMENT ON COLUMN document_line_items.business_partner_type IS 'CUSTOMER: 客户, VENDOR: 供应商';

-- ============================================================================
-- 6. 凭证编号序列 (Document Number Sequences)
-- ============================================================================
CREATE TABLE IF NOT EXISTS document_number_sequences (
    company_code VARCHAR(4) NOT NULL,
    fiscal_year INTEGER NOT NULL,
    document_type VARCHAR(2) NOT NULL,
    current_number INTEGER NOT NULL DEFAULT 1,
    created_at TIMESTAMP NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMP NOT NULL DEFAULT NOW(),
    PRIMARY KEY (company_code, fiscal_year, document_type)
);

COMMENT ON TABLE document_number_sequences IS '凭证编号序列 - 自动生成凭证号';

-- ============================================================================
-- 7. 会计期间锁定 (Posting Period Control)
-- ============================================================================
CREATE TABLE IF NOT EXISTS posting_period_control (
    id UUID PRIMARY KEY,
    tenant_id VARCHAR(50) NOT NULL,
    company_code VARCHAR(4) NOT NULL,
    fiscal_year INTEGER NOT NULL,
    period INTEGER NOT NULL,
    is_open BOOLEAN DEFAULT false,
    is_special_period BOOLEAN DEFAULT false,
    opened_at TIMESTAMP,
    opened_by VARCHAR(50),
    closed_at TIMESTAMP,
    closed_by VARCHAR(50),
    UNIQUE(tenant_id, company_code, fiscal_year, period)
);

CREATE INDEX idx_posting_period_control_company ON posting_period_control(company_code);
CREATE INDEX idx_posting_period_control_fiscal_year ON posting_period_control(fiscal_year);
CREATE INDEX idx_posting_period_control_is_open ON posting_period_control(is_open);

COMMENT ON TABLE posting_period_control IS '过账期间控制 - 控制哪些期间允许过账';
COMMENT ON COLUMN posting_period_control.period IS '期间号（1-12为常规期间，13-16为特殊期间）';

-- ============================================================================
-- 初始化数据
-- ============================================================================

-- 插入默认科目表（示例）
INSERT INTO chart_of_accounts (id, tenant_id, code, name, language, is_active, created_by)
VALUES
    (gen_random_uuid(), 'default', 'INT', '国际科目表', 'en', true, 'system'),
    (gen_random_uuid(), 'default', 'CHN', '中国科目表', 'zh', true, 'system')
ON CONFLICT DO NOTHING;
