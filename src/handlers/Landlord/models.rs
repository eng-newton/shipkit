use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Debug, Deserialize)]
pub struct CreateLandlordRequest {
    pub full_name: String,
    pub email: String,
    pub phone: String,
    pub password: String,
    pub national_id: Option<String>,
    pub business_name: Option<String>,
    pub mpesa_paybill: Option<String>,
    pub mpesa_till: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct CreateLandlordResponse {}