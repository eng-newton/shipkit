use axum::extract::State;
use axum::Json;
use sqlx::PgPool;

use crate::error::AppError;
use crate::models::CreateLandlordRequest;
// use super::supermodel::{Role,UserResponse};

pub async fn create_landlord(
    State(pool): State<PgPool>,
    Json(payload): Json<CreateLandlordRequest>,
) -> Result<Json<UserResponse>, AppError> {
    let mut tx = pool.begin().await?;



    tx.commit().await?;

    Ok(Json(user))
}


pub async fn create_user(
    State(state): State<AppState>,
    Json(payload): Json<CreateUserRequest>,
) -> Result<impl IntoResponse, AppError> {
    let user = state
        .user_service
        .create_user(payload)
        .await?;

    Ok((StatusCode::CREATED, Json(user)))
}