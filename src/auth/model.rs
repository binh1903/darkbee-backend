use mongodb::bson::{oid::ObjectId, DateTime};
use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize, Clone, PartialEq)]
#[serde(rename_all = "lowercase")]
pub enum Role {
    Admin,
    Member,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
#[serde(rename_all = "lowercase")]
pub enum AccountStatus {
    Pending,
    Approved,
    Rejected,
    Expired,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct User {
    #[serde(rename = "_id")]
    pub id: ObjectId,

    pub first_name: String,
    pub last_name: String,
    pub email: Option<String>,
    pub date_of_birth: Option<String>,
    pub phone: String,

    pub password_hash: String,

    pub nick_name: String,
    pub avatar_url: Option<String>,

    pub levels: Vec<ObjectId>,
    pub groups: Vec<ObjectId>,
    pub position_id: Option<ObjectId>,

    pub role: Role,
    pub status: AccountStatus,

    pub date_of_joining: Option<String>,
    pub date_of_expired: Option<String>,

    pub created_at: DateTime,
    pub updated_at: DateTime,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct PendingUser {
    #[serde(rename = "_id")]
    pub id: ObjectId,

    pub first_name: String,
    pub last_name: String,
    pub email: Option<String>,
    pub date_of_birth: Option<String>,
    pub phone: String,

    pub password_hash: String,

    pub nick_name: String,
    pub avatar_url: Option<String>,

    pub levels: Vec<ObjectId>,
    pub groups: Vec<ObjectId>,
    pub position_id: Option<ObjectId>,

    pub status: AccountStatus,

    pub created_at: DateTime,
    pub updated_at: DateTime,
}