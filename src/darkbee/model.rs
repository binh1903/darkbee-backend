use mongodb::bson::{oid::ObjectId, DateTime};
use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct VocabularyTopic {
    #[serde(rename = "_id")]
    pub id: ObjectId,
    pub user_id: ObjectId,
    pub name: String,
    pub created_at: DateTime,
    pub updated_at: DateTime,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct VocabularyWord {
    #[serde(rename = "_id")]
    pub id: ObjectId,
    pub topic_id: ObjectId,
    pub user_id: ObjectId,
    pub name: String,
    pub meaning: String,
    pub pronunciation: Option<String>,
    pub word_type: Option<String>,
    pub example: Option<String>,
    pub learned: bool,
    pub created_at: DateTime,
    pub updated_at: DateTime,
}