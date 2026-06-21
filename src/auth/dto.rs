use mongodb::bson::oid::ObjectId;
use serde::{Deserialize, Serialize};

use crate::auth::model::User;

#[derive(Debug, Deserialize)]
pub struct RegisterRequest {
    pub first_name: String,
    pub last_name: String,
    pub email: Option<String>,
    pub date_of_birth: Option<String>,
    pub phone: String,
    pub password: String,
    pub nick_name: Option<String>,
    pub avatar_url: Option<String>,
    pub levels: Vec<ObjectId>,
    pub groups: Vec<ObjectId>,
    pub position_id: Option<ObjectId>,
}

#[derive(Debug, Deserialize)]
pub struct LoginRequest {
    pub phone: String,
    pub password: String,
}

#[derive(Debug, Serialize)]
pub struct LoginResponse {
    pub token: String,
    pub user: User,
}

#[derive(Debug, Serialize)]
pub struct RegisterResponse {
    pub pending_user_id: ObjectId,
}