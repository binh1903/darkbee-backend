use serde::{Deserialize, Serialize};

#[derive(Debug, Deserialize, Serialize)]
pub struct CreateTopicRequest {
    pub name: String,
}


#[derive(Debug, Deserialize, Serialize)]
pub struct CreateWordRequest {
    pub name: String,
    pub meaning: String,
    pub pronunciation: Option<String>,
    pub word_type: Option<String>,
    pub example: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct VocabularyDashboardResponse {
    pub total_topics: u64,
    pub total_words: u64,
}

#[derive(Debug, Deserialize)]
pub struct BulkImportWordsRequest {
    pub content: String,
}

