use chrono::{DateTime,Utc};
use serde::{Deserialize,Serialize};
use uuid::Uuid;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, sqlx::Type)]
#[sqlx(type_name = "user_role", rename_all = "snake_case")]
#[serde(rename_all = "snake_case")]
pub enum Role {
    Landlord,
    Manager,
    Accountant,
    Caretaker,
    Tenant,
    Security,
}


