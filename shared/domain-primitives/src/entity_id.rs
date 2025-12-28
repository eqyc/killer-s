use std::fmt;
use uuid::Uuid;

pub trait EntityId: fmt::Display + fmt::Debug + Clone + Copy + PartialEq + Eq + Hash {
    fn new() -> Self;
    fn value(&self) -> Uuid;
}

use std::hash::Hash;

#[macro_export]
macro_rules! impl_entity_id {
    ($name:ident) => {
        #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
        pub struct $name(uuid::Uuid);

        impl $name {
            pub fn new() -> Self {
                Self(uuid::Uuid::new_v4())
            }

            #[allow(dead_code)]
            pub fn from_uuid(uuid: uuid::Uuid) -> Self {
                Self(uuid)
            }

            #[allow(dead_code)]
            pub fn value(&self) -> uuid::Uuid {
                self.0
            }
        }

        impl std::fmt::Display for $name {
            fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                write!(f, "{}", self.0)
            }
        }

        impl std::str::FromStr for $name {
            type Err = uuid::Error;
            fn from_str(s: &str) -> Result<Self, Self::Err> {
                Ok(Self(uuid::Uuid::parse_str(s)?))
            }
        }

        impl Default for $name {
            fn default() -> Self {
                Self::new()
            }
        }
    };
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::str::FromStr;

    impl_entity_id!(UserId);

    #[test]
    fn test_entity_id_macro() {
        let id = UserId::new();
        let s = id.to_string();
        let parsed = UserId::from_str(&s).unwrap();
        assert_eq!(id, parsed);
    }
}
