use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize)]
pub struct UserProfileDto {
    pub id: String,
    pub name: String,
    pub email: String,
}
