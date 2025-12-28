use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use std::fmt;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Quantity {
    value: Decimal,
    unit: &'static str,
}

impl Quantity {
    pub fn new(value: Decimal, unit: &'static str) -> Self {
        Self { value, unit }
    }

    pub fn value(&self) -> Decimal {
        self.value
    }

    pub fn unit(&self) -> &str {
        self.unit
    }
}

impl fmt::Display for Quantity {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{} {}", self.value, self.unit)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use rust_decimal::dec;

    #[test]
    fn test_quantity_creation() {
        let q = Quantity::new(dec!(10.5), "kg");
        assert_eq!(q.value(), dec!(10.5));
        assert_eq!(q.unit(), "kg");
    }
}
