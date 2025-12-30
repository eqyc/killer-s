// Auto-generated module structure for proto-generated code
// Do not edit manually

// Re-export prost_types for google.protobuf well-known types
pub mod google {
    pub mod protobuf {
        pub use prost_types::*;
    }
}

// Main generated modules
#[path = "killer.analytics.v1.rs"]
pub mod killer_analytics_v1;

#[path = "killer.common.v1.rs"]
pub mod killer_common_v1;

#[path = "killer.controlling.v1.rs"]
pub mod killer_controlling_v1;

#[path = "killer.crm.v1.rs"]
pub mod killer_crm_v1;

#[path = "killer.financial.v1.rs"]
pub mod killer_financial_v1;

#[path = "killer.hr.v1.rs"]
pub mod killer_hr_v1;

#[path = "killer.maintenance.v1.rs"]
pub mod killer_maintenance_v1;

#[path = "killer.materials.v1.rs"]
pub mod killer_materials_v1;

#[path = "killer.mdg.v1.rs"]
pub mod killer_mdg_v1;

// MDG tonic service
#[path = "killer.mdg.v1.tonic.rs"]
pub mod killer_mdg_v1_tonic;

#[path = "killer.production.v1.rs"]
pub mod killer_production_v1;

#[path = "killer.project.v1.rs"]
pub mod killer_project_v1;

#[path = "killer.quality.v1.rs"]
pub mod killer_quality_v1;

#[path = "killer.sales.v1.rs"]
pub mod killer_sales_v1;

// Sales tonic service
#[path = "killer.sales.v1.tonic.rs"]
pub mod killer_sales_v1_tonic;

#[path = "killer.scm.v1.rs"]
pub mod killer_scm_v1;

#[path = "killer.shipping.v1.rs"]
pub mod killer_shipping_v1;

#[path = "killer.treasury.v1.rs"]
pub mod killer_treasury_v1;

#[path = "killer.warehouse.v1.rs"]
pub mod killer_warehouse_v1;

// Module aliases for proto import resolution
pub mod common {
    pub mod v1 {
        pub use crate::generated::killer_common_v1::*;
    }
}
