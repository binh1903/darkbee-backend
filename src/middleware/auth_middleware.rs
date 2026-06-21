use axum::{
    body::Body,
    extract::State,
    http::{header, Request},
    middleware::Next,
    response::Response,
};
use mongodb::bson::{doc, oid::ObjectId};

use crate::{
    app_state::AppState,
    auth::{jwt::verify_token, model::User},
    common::error::AppError,
};

#[derive(Clone, Debug)]
pub struct CurrentUser {
    pub user_id: ObjectId,
    pub phone: String,
    pub role: crate::auth::model::Role,
}

pub async fn auth_middleware(
    State(state): State<AppState>,
    mut req: Request<Body>,
    next: Next,
) -> Result<Response, AppError> {
    let auth_header = req
        .headers()
        .get(header::AUTHORIZATION)
        .and_then(|value| value.to_str().ok())
        .ok_or_else(|| AppError::Unauthorized("Missing Authorization header".to_string()))?;

    if !auth_header.starts_with("Bearer ") {
        return Err(AppError::Unauthorized("Invalid Authorization format".to_string()));
    }

    let token = auth_header.trim_start_matches("Bearer ").trim();

    let claims = verify_token(token)?;

    let user_id = ObjectId::parse_str(&claims.sub)
        .map_err(|_| AppError::Unauthorized("Invalid user id in token".to_string()))?;

    let users = state.db.collection::<User>("users");

    let user = users
        .find_one(doc! { "_id": user_id })
        .await?
        .ok_or_else(|| AppError::Unauthorized("User not found".to_string()))?;

    let current_user = CurrentUser {
        user_id: user.id,
        phone: user.phone,
        role: user.role,
    };

    req.extensions_mut().insert(current_user);

    Ok(next.run(req).await)
}