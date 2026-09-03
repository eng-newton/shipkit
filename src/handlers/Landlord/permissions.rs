// ==================== models/user.rs ====================
use serde::{Deserialize, Serialize};
use chrono::{DateTime, Utc};
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum UserRole {
    SuperAdmin,      // Can do everything
    Admin,           // Full system access
    Manager,         // Manage properties, tenants, landlords
    Landlord,        // Manage their own properties
    Caretaker,       // Property maintenance & view access
    Tenant,          // View their own lease & pay rent
    Guest,           // Limited read-only access
}

impl UserRole {
    pub fn permissions(&self) -> Vec<Permission> {
        match self {
            UserRole::SuperAdmin => vec![
                Permission::CreateUser,
                Permission::DeleteUser,
                Permission::UpdateUser,
                Permission::ViewAllUsers,
                Permission::CreateProperty,
                Permission::DeleteProperty,
                Permission::UpdateProperty,
                Permission::ViewAllProperties,
                Permission::CreateLandlord,
                Permission::DeleteLandlord,
                Permission::UpdateLandlord,
                Permission::ViewAllLandlords,
                Permission::CreateTenant,
                Permission::DeleteTenant,
                Permission::UpdateTenant,
                Permission::ViewAllTenants,
                Permission::CreateLease,
                Permission::DeleteLease,
                Permission::UpdateLease,
                Permission::ViewAllLeases,
                Permission::CreatePayment,
                Permission::ProcessPayment,
                Permission::ViewAllPayments,
                Permission::ManageMaintenance,
                Permission::ViewReports,
                Permission::AuditLogs,
            ],
            UserRole::Admin => vec![
                Permission::CreateUser,
                Permission::UpdateUser,
                Permission::ViewAllUsers,
                Permission::CreateProperty,
                Permission::UpdateProperty,
                Permission::ViewAllProperties,
                Permission::CreateLandlord,
                Permission::UpdateLandlord,
                Permission::ViewAllLandlords,
                Permission::CreateTenant,
                Permission::UpdateTenant,
                Permission::ViewAllTenants,
                Permission::CreateLease,
                Permission::UpdateLease,
                Permission::ViewAllLeases,
                Permission::CreatePayment,
                Permission::ProcessPayment,
                Permission::ViewAllPayments,
                Permission::ManageMaintenance,
                Permission::ViewReports,
            ],
            UserRole::Manager => vec![
                Permission::ViewAllUsers,
                Permission::CreateProperty,
                Permission::UpdateProperty,
                Permission::ViewAllProperties,
                Permission::CreateLandlord,
                Permission::UpdateLandlord,
                Permission::ViewAllLandlords,
                Permission::CreateTenant,
                Permission::UpdateTenant,
                Permission::ViewAllTenants,
                Permission::CreateLease,
                Permission::UpdateLease,
                Permission::ViewAllLeases,
                Permission::CreatePayment,
                Permission::ViewAllPayments,
                Permission::ManageMaintenance,
                Permission::ViewReports,
            ],
            UserRole::Landlord => vec![
                Permission::ViewOwnProfile,
                Permission::UpdateOwnProfile,
                Permission::CreateProperty,
                Permission::UpdateOwnProperty,
                Permission::DeleteOwnProperty,
                Permission::ViewOwnProperties,
                Permission::ViewOwnTenants,
                Permission::CreateLease,
                Permission::UpdateOwnLease,
                Permission::ViewOwnLeases,
                Permission::ViewOwnPayments,
                Permission::RequestMaintenance,
            ],
            UserRole::Caretaker => vec![
                Permission::ViewOwnProfile,
                Permission::UpdateOwnProfile,
                Permission::ViewAllProperties,
                Permission::ViewMaintenanceRequests,
                Permission::UpdateMaintenanceStatus,
                Permission::ViewTenants,
            ],
            UserRole::Tenant => vec![
                Permission::ViewOwnProfile,
                Permission::UpdateOwnProfile,
                Permission::ViewOwnLease,
                Permission::ViewOwnPayments,
                Permission::CreatePayment,
                Permission::RequestMaintenance,
                Permission::ViewMaintenanceStatus,
            ],
            UserRole::Guest => vec![
                Permission::ViewPublicInfo,
            ],
        }
    }

    pub fn can(&self, permission: Permission) -> bool {
        self.permissions().contains(&permission)
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum Permission {
    // User Management
    CreateUser,
    DeleteUser,
    UpdateUser,
    ViewAllUsers,
    ViewOwnProfile,
    UpdateOwnProfile,

    // Property Management
    CreateProperty,
    DeleteProperty,
    UpdateProperty,
    ViewAllProperties,
    ViewOwnProperties,
    UpdateOwnProperty,
    DeleteOwnProperty,

    // Landlord Management
    CreateLandlord,
    DeleteLandlord,
    UpdateLandlord,
    ViewAllLandlords,

    // Tenant Management
    CreateTenant,
    DeleteTenant,
    UpdateTenant,
    ViewAllTenants,
    ViewOwnTenants,

    // Lease Management
    CreateLease,
    DeleteLease,
    UpdateLease,
    ViewAllLeases,
    ViewOwnLeases,
    UpdateOwnLease,
    ViewOwnLease,

    // Payment Management
    CreatePayment,
    ProcessPayment,
    ViewAllPayments,
    ViewOwnPayments,

    // Maintenance
    ManageMaintenance,
    RequestMaintenance,
    ViewMaintenanceRequests,
    UpdateMaintenanceStatus,
    ViewMaintenanceStatus,

    // Other
    ViewReports,
    AuditLogs,
    ViewPublicInfo,
    ViewTenants,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct User {
    pub id: String,
    pub email: String,
    pub password_hash: String, // In production, store hashed passwords
    pub first_name: String,
    pub last_name: String,
    pub phone: String,
    pub role: UserRole,
    pub is_active: bool,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
    pub last_login: Option<DateTime<Utc>>,
    pub properties: Vec<String>, // Property IDs this user has access to
}

// ==================== models/landlord.rs ====================
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Landlord {
    pub id: String,
    pub user_id: String, // References User
    pub company_name: Option<String>,
    pub tax_id: Option<String>,
    pub properties: Vec<String>, // Property IDs owned
    pub rating: f64,
    pub total_rental_income: f64,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}



#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EmergencyContact {
    pub name: String,
    pub phone: String,
    pub relationship: String,
}