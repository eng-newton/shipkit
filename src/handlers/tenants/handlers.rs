// ==================== models/tenant.rs ====================
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Tenant {
    pub id: String,
    pub user_id: String,
    pub current_lease_id: Option<String>,
    pub previous_leases: Vec<String>,
    pub payment_history: Vec<String>,
    pub credit_score: Option<u16>,
    pub emergency_contact: Option<EmergencyContact>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

