use crate::error::DomainError;
use chrono::NaiveDateTime;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Period {
    start: NaiveDateTime,
    end: Option<NaiveDateTime>, // Open-ended periods are possible
}

impl Period {
    pub fn new(start: NaiveDateTime, end: Option<NaiveDateTime>) -> Result<Self, DomainError> {
        if let Some(e) = end
            && start > e
        {
            return Err(DomainError::InvalidPeriod {
                start: start.to_string(),
                end: e.to_string(),
            });
        }
        Ok(Self { start, end })
    }

    pub fn contains(&self, date: NaiveDateTime) -> bool {
        if date < self.start {
            return false;
        }
        match self.end {
            Some(end_date) => date <= end_date,
            None => true,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::NaiveDate;

    #[test]
    fn test_period_validation() {
        let start = NaiveDate::from_ymd_opt(2023, 1, 1)
            .unwrap()
            .and_hms_opt(0, 0, 0)
            .unwrap();
        let end = NaiveDate::from_ymd_opt(2022, 12, 31)
            .unwrap()
            .and_hms_opt(0, 0, 0)
            .unwrap();
        assert!(Period::new(start, Some(end)).is_err());
    }

    #[test]
    fn test_period_contains() {
        let start = NaiveDate::from_ymd_opt(2023, 1, 1)
            .unwrap()
            .and_hms_opt(0, 0, 0)
            .unwrap();
        let end = NaiveDate::from_ymd_opt(2023, 1, 31)
            .unwrap()
            .and_hms_opt(0, 0, 0)
            .unwrap();
        let period = Period::new(start, Some(end)).unwrap();

        let mid = NaiveDate::from_ymd_opt(2023, 1, 15)
            .unwrap()
            .and_hms_opt(0, 0, 0)
            .unwrap();
        assert!(period.contains(mid));
    }
}
