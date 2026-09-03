JWT / Session
      │
      ▼
user_id
organization_id
role
      │
      ▼
Authorization
      │
      ▼
Database query
      │
      ▼
ONLY permitted rows

use axum::{
    extract::{Path, State, Extension},
    response::Json,
    Router,
    routing::get,
};
use uuid::Uuid;
use serde::{Deserialize, Serialize};

// ===== Models =====
#[derive(Debug, Serialize, Deserialize)]
pub struct Property {
    pub id: Uuid,
    pub organization_id: Uuid,
    pub name: String,
    pub address: Option<String>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct Unit {
    pub id: Uuid,
    pub property_id: Uuid,
    pub unit_number: String,
    pub rent: f64,
}

// ===== Auth Context =====
#[derive(Debug, Clone)]
pub struct AuthContext {
    pub user_id: Uuid,
    pub organization_id: Uuid,
    pub role: Role,
}

#[derive(Debug, Clone)]
pub enum Role {
    Owner,
    Manager,
    Tenant,
    Accountant,
    Viewer,
}

// ===== Handlers =====

// GET /api/properties/:id
async fn get_property(
    State(state): State<AppState>,
    Extension(auth): Extension<AuthContext>,
    Path(property_id): Path<Uuid>,
) -> Result<Json<Property>, AppError> {
    let property = sqlx::query_as!(
        Property,
        r#"
        SELECT id, organization_id, name, address
        FROM properties
        WHERE id = $1
        AND organization_id = $2
        "#,
        property_id,
        auth.organization_id
    )
    .fetch_one(&state.db)
    .await
    .map_err(|_| AppError::NotFound)?;

    Ok(Json(property))
}

// GET /api/properties
async fn list_properties(
    State(state): State<AppState>,
    Extension(auth): Extension<AuthContext>,
) -> Result<Json<Vec<Property>>, AppError> {
    let properties = sqlx::query_as!(
        Property,
        r#"
        SELECT id, organization_id, name, address
        FROM properties
        WHERE organization_id = $1
        ORDER BY name
        "#,
        auth.organization_id
    )
    .fetch_all(&state.db)
    .await?;

    Ok(Json(properties))
}

// GET /api/units/:id
async fn get_unit(
    State(state): State<AppState>,
    Extension(auth): Extension<AuthContext>,
    Path(unit_id): Path<Uuid>,
) -> Result<Json<Unit>, AppError> {
    let unit = sqlx::query_as!(
        Unit,
        r#"
        SELECT u.id, u.property_id, u.unit_number, u.rent
        FROM units u
        JOIN properties p ON p.id = u.property_id
        WHERE u.id = $1
        AND p.organization_id = $2
        "#,
        unit_id,
        auth.organization_id
    )
    .fetch_one(&state.db)
    .await
    .map_err(|_| AppError::NotFound)?;

    Ok(Json(unit))
}

// ===== Router Setup =====
pub fn create_router(state: AppState) -> Router {
    Router::new()
        .route("/api/properties", get(list_properties))
        .route("/api/properties/:id", get(get_property))
        .route("/api/units/:id", get(get_unit))
        .with_state(state)
}

// ===== App State =====
#[derive(Clone)]
pub struct AppState {
    db: PgPool,
}

// ===== Error =====
#[derive(Debug, thiserror::Error)]
pub enum AppError {
    #[error("Not found")]
    NotFound,
    #[error("Database error")]
    Database(#[from] sqlx::Error),
}


-- 1. Enable RLS on all tables
ALTER TABLE organizations ENABLE ROW LEVEL SECURITY;
ALTER TABLE properties ENABLE ROW LEVEL SECURITY;
ALTER TABLE units ENABLE ROW LEVEL SECURITY;
ALTER TABLE tenants ENABLE ROW LEVEL SECURITY;
ALTER TABLE organization_members ENABLE ROW LEVEL SECURITY;

-- 2. Create policies

-- Organizations: Members can see their own organization
CREATE POLICY organizations_members_policy ON organizations
    FOR SELECT
    USING (
        id IN (
            SELECT organization_id 
            FROM organization_members 
            WHERE user_id = current_setting('app.current_user_id')::UUID
        )
    );

-- Properties: Only visible to members of the organization
CREATE POLICY properties_org_policy ON properties
    FOR ALL
    USING (
        organization_id = current_setting('app.current_organization_id')::UUID
    )
    WITH CHECK (
        organization_id = current_setting('app.current_organization_id')::UUID
    );

-- Units: Only visible through properties of the organization
CREATE POLICY units_org_policy ON units
    FOR ALL
    USING (
        EXISTS (
            SELECT 1 FROM properties
            WHERE properties.id = units.property_id
            AND properties.organization_id = current_setting('app.current_organization_id')::UUID
        )
    )
    WITH CHECK (
        EXISTS (
            SELECT 1 FROM properties
            WHERE properties.id = units.property_id
            AND properties.organization_id = current_setting('app.current_organization_id')::UUID
        )
    );

-- Tenants: Only visible to members of the organization
CREATE POLICY tenants_org_policy ON tenants
    FOR ALL
    USING (
        organization_id = current_setting('app.current_organization_id')::UUID
    )
    WITH CHECK (
        organization_id = current_setting('app.current_organization_id')::UUID
    );

-- 3. Helper function to set context
CREATE OR REPLACE FUNCTION set_app_context(
    user_id UUID,
    organization_id UUID
) RETURNS VOID AS $$
BEGIN
    PERFORM set_config('app.current_user_id', user_id::text, false);
    PERFORM set_config('app.current_organization_id', organization_id::text, false);
END;
$$ LANGUAGE plpgsql;


Using RLS IN RUST
--------------------------------------------------------

// Set context before queries
async fn set_rls_context(
    db: &PgPool,
    auth: &AuthContext,
) -> Result<(), sqlx::Error> {
    sqlx::query!(
        r#"
        SELECT set_app_context($1, $2)
        "#,
        auth.user_id,
        auth.organization_id
    )
    .execute(db)
    .await?;

    Ok(())
}

// Then any query will automatically respect RLS policies
async fn get_units(
    State(state): State<AppState>,
    Extension(auth): Extension<AuthContext>,
) -> Result<Json<Vec<Unit>>, AppError> {
    // Set RLS context
    set_rls_context(&state.db, &auth).await?;
    
    // Now the query automatically respects organization boundaries
    let units = sqlx::query_as!(
        Unit,
        r#"
        SELECT id, property_id, unit_number, rent
        FROM units
        ORDER BY unit_number
        "#
    )
    .fetch_all(&state.db)
    .await?;
    
    Ok(Json(units))
}