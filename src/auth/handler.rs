use axum::{
    extract::{Path, State},
    routing::{get, post},
    Json, Router,
};
use mongodb::bson::{doc, oid::ObjectId};

use crate::{
    app_state::AppState,
    auth::{
        dto::{LoginRequest, RegisterRequest},
        model::PendingUser,
        service,
    },
    common::{error::AppError, response::ApiResponse},
};

pub fn public_routes() -> Router<AppState> {
    Router::new()
        .route("/register", post(register))
        .route("/login", post(login))
}

pub fn admin_routes() -> Router<AppState> {
    Router::new()
        .route("/pending-users", get(list_pending_users))
        .route("/approve-user/{id}", post(approve_user))
}

async fn register(
    State(state): State<AppState>,
    Json(req): Json<RegisterRequest>,
) -> Result<Json<ApiResponse<crate::auth::dto::RegisterResponse>>, AppError> {
    let data = service::register(&state.db, req).await?;

    Ok(Json(ApiResponse::success(
        "Register request sent to admin for approval",
        data,
    )))
}

async fn login(
    State(state): State<AppState>,
    Json(req): Json<LoginRequest>,
) -> Result<Json<ApiResponse<crate::auth::dto::LoginResponse>>, AppError> {
    let data = service::login(&state.db, req).await?;

    Ok(Json(ApiResponse::success("Login successfully", data)))
}

async fn list_pending_users(
    State(state): State<AppState>,
) -> Result<Json<ApiResponse<Vec<PendingUser>>>, AppError> {
    let collection = state.db.collection::<PendingUser>("pending_users");

    let mut cursor = collection.find(doc! {}).await?;
    let mut users = Vec::new();

    while cursor.advance().await? {
        users.push(cursor.deserialize_current()?);
    }

    Ok(Json(ApiResponse::success("Pending users", users)))
}

async fn approve_user(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> Result<Json<ApiResponse<()>>, AppError> {
    let object_id = ObjectId::parse_str(&id)
        .map_err(|_| AppError::BadRequest("Invalid pending user id".to_string()))?;

    service::approve_user(&state.db, object_id).await?;

    Ok(Json(ApiResponse::message("User approved successfully")))
}