use argon2::{
    password_hash::{PasswordHash, PasswordHasher, PasswordVerifier, SaltString},
    Argon2,
};
use mongodb::{
    bson::{doc, oid::ObjectId, DateTime},
    Database,
};
use rand_core::OsRng;

use crate::{
    auth::{
        dto::{LoginRequest, LoginResponse, RegisterRequest, RegisterResponse},
        jwt::create_token,
        model::{AccountStatus, PendingUser, Role, User},
    },
    common::error::AppError,
};

fn hash_password(password: &str) -> Result<String, AppError> {
    let salt = SaltString::generate(&mut OsRng);

    Argon2::default()
        .hash_password(password.as_bytes(), &salt)
        .map(|hash| hash.to_string())
        .map_err(|err| AppError::InternalServerError(err.to_string()))
}

fn verify_password(password: &str, password_hash: &str) -> Result<bool, AppError> {
    let parsed_hash = PasswordHash::new(password_hash)
        .map_err(|err| AppError::InternalServerError(err.to_string()))?;

    Ok(Argon2::default()
        .verify_password(password.as_bytes(), &parsed_hash)
        .is_ok())
}

pub async fn register(
    db: &Database,
    req: RegisterRequest,
) -> Result<RegisterResponse, AppError> {
    if req.first_name.trim().is_empty() {
        return Err(AppError::BadRequest("First name cannot be empty".to_string()));
    }

    if req.last_name.trim().is_empty() {
        return Err(AppError::BadRequest("Last name cannot be empty".to_string()));
    }

    if req.phone.trim().is_empty() {
        return Err(AppError::BadRequest("Phone cannot be empty".to_string()));
    }

    if req.password.len() < 6 {
        return Err(AppError::BadRequest(
            "Password must have at least 6 characters".to_string(),
        ));
    }

    let users = db.collection::<User>("users");
    let pending_users = db.collection::<PendingUser>("pending_users");

    if users.find_one(doc! { "phone": &req.phone }).await?.is_some() {
        return Err(AppError::Conflict("Phone already exists".to_string()));
    }

    if pending_users
        .find_one(doc! { "phone": &req.phone })
        .await?
        .is_some()
    {
        return Err(AppError::Conflict(
            "Phone is already waiting for approval".to_string(),
        ));
    }

    let now = DateTime::now();
    let password_hash = hash_password(&req.password)?;

    let pending_user = PendingUser {
        id: ObjectId::new(),
        first_name: req.first_name.clone(),
        last_name: req.last_name,
        email: req.email,
        date_of_birth: req.date_of_birth,
        phone: req.phone,
        password_hash,
        nick_name: req.nick_name.unwrap_or(req.first_name),
        avatar_url: req.avatar_url,
        levels: req.levels,
        groups: req.groups,
        position_id: req.position_id,
        status: AccountStatus::Pending,
        created_at: now,
        updated_at: now,
    };

    pending_users.insert_one(&pending_user).await?;

    Ok(RegisterResponse {
        pending_user_id: pending_user.id,
    })
}

pub async fn login(db: &Database, req: LoginRequest) -> Result<LoginResponse, AppError> {
    let users = db.collection::<User>("users");

    let user = users
        .find_one(doc! { "phone": &req.phone })
        .await?
        .ok_or_else(|| AppError::Unauthorized("Invalid phone or password".to_string()))?;

    let password_ok = verify_password(&req.password, &user.password_hash)?;

    if !password_ok {
        return Err(AppError::Unauthorized(
            "Invalid phone or password".to_string(),
        ));
    }

    let token = create_token(&user.id.to_hex(), &user.phone, user.role.clone())?;

    Ok(LoginResponse { token, user })
}

pub async fn approve_user(
    db: &Database,
    pending_user_id: ObjectId,
) -> Result<(), AppError> {
    let pending_users = db.collection::<PendingUser>("pending_users");
    let users = db.collection::<User>("users");

    let pending_user = pending_users
        .find_one(doc! { "_id": pending_user_id })
        .await?
        .ok_or_else(|| AppError::NotFound("Pending user not found".to_string()))?;

    if users
        .find_one(doc! { "phone": &pending_user.phone })
        .await?
        .is_some()
    {
        return Err(AppError::Conflict("Phone already exists".to_string()));
    }

    let now = DateTime::now();
    let today = chrono::Utc::now().format("%Y-%m-%d").to_string();

    let user = User {
        id: ObjectId::new(),
        first_name: pending_user.first_name,
        last_name: pending_user.last_name,
        email: pending_user.email,
        date_of_birth: pending_user.date_of_birth,
        phone: pending_user.phone,
        password_hash: pending_user.password_hash,
        nick_name: pending_user.nick_name,
        avatar_url: pending_user.avatar_url,
        levels: pending_user.levels,
        groups: pending_user.groups,
        position_id: pending_user.position_id,
        role: Role::Member,
        status: AccountStatus::Approved,
        date_of_joining: Some(today),
        date_of_expired: None,
        created_at: now,
        updated_at: now,
    };

    users.insert_one(user).await?;
    pending_users
        .delete_one(doc! { "_id": pending_user_id })
        .await?;

    Ok(())
}