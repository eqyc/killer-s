use thiserror::Error;

#[derive(Error, Debug, PartialEq, Eq)]
pub enum DomainError {
    #[error("Currency mismatch: expected {expected}, found {actual}")]
    CurrencyMismatch { expected: String, actual: String },

    #[error("Invalid quantity: {0}")]
    InvalidQuantity(String),

    #[error("Validation error: {0}")]
    ValidationError(String),

    #[error("Invalid period: start date {start} is after end date {end}")]
    InvalidPeriod { start: String, end: String },
}
