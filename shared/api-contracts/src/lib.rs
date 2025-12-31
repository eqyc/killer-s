// 导出生成的 Proto 代码
pub mod generated;

// 手写 DTO
pub mod dtos;

// Module aliases for proto import resolution
// Generated code uses paths like `super::super::common::v1::Address`
// which resolves to `crate::common::v1::Address`
pub mod common {
    pub mod v1 {
        pub use crate::generated::killer_common_v1::*;
    }
}

pub mod financial {
    pub mod v1 {
        pub use crate::generated::killer_financial_v1::*;
    }
}

pub mod materials {
    pub mod v1 {
        pub use crate::generated::killer_materials_v1::*;
    }
}

#[cfg(test)]
mod tests;
