-- ============================================================================
-- Migration: Extend bp_number field length
-- Description: Extend bp_number VARCHAR(32) to VARCHAR(40) to accommodate UUIDs
-- ============================================================================

ALTER TABLE sales_order_partners
    ALTER COLUMN bp_number TYPE VARCHAR(40);

-- Also update quotation_partners if exists
DO $$
BEGIN
    IF EXISTS (SELECT 1 FROM information_schema.tables WHERE table_name = 'quotation_partners') THEN
        ALTER TABLE quotation_partners ALTER COLUMN bp_number TYPE VARCHAR(40);
    END IF;
END $$;
