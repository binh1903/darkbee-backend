use axum::{
    body::Body,
    http::Request,
    middleware::Next,
    response::Response,
};

use crate::{
    auth::model::Role,
    common::error::AppError,
    middleware::auth_middleware::CurrentUser,
};

pub async fn admin_only(
    req: Request<Body>,
    next: Next,
) -> Result<Response, AppError> {
    let current_user = req
        .extensions()
        .get::<CurrentUser>()
        .ok_or_else(|| AppError::Unauthorized("Missing current user".to_string()))?;

    if current_user.role != Role::Admin {
        return Err(AppError::Forbidden("Admin only".to_string()));
    }

    Ok(next.run(req).await)
}