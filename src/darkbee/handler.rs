use axum::{
    extract::{Path, State},
    routing::{delete, get, post, put},
    Json, Router,
};
use mongodb::bson::oid::ObjectId;

use crate::{
    app_state::AppState,
    common::{error::AppError, response::ApiResponse},
    darkbee::{dto::CreateTopicRequest, dto::CreateWordRequest, dto::BulkImportWordsRequest, service},
};

use axum::extract::Extension;
use crate::middleware::auth_middleware::CurrentUser;

pub fn routes() -> Router<AppState> {
    Router::new()
        .route("/vocabulary/dashboard", get(vocabulary_dashboard))
        .route("/vocabulary/topics", get(list_topics).post(create_topic))
        .route("/vocabulary/topics/{topic_id}", put(update_topic))
        .route("/vocabulary/topics/{topic_id}/words", get(list_words).post(create_word))
        .route("/vocabulary/topics/{topic_id}/bulk-words", post(bulk_import_words))
        .route("/vocabulary/words/{word_id}", put(update_word).delete(delete_word))
        .route("/vocabulary/words/{word_id}/learned", put(mark_learned))

}


async fn vocabulary_dashboard(
    State(state): State<AppState>,
    Extension(current_user): Extension<CurrentUser>
) -> Result<Json<ApiResponse<crate::darkbee::dto::VocabularyDashboardResponse>>, AppError> {

    let data = service::dashboard(&state.db, current_user.user_id).await?;

    Ok(Json(ApiResponse::success("Vocabulary dashboard", data)))
}

async fn list_topics(
    State(state): State<AppState>,
    Extension(current_user): Extension<CurrentUser>,
) -> Result<Json<ApiResponse<Vec<crate::darkbee::model::VocabularyTopic>>>, AppError> {
    let topics = service::list_topics(&state.db, current_user.user_id).await?;
    Ok(Json(ApiResponse::success("Topics", topics)))
}
async fn create_topic(
    State(state): State<AppState>,
    Extension(current_user): Extension<CurrentUser>,
    Json(req): Json<CreateTopicRequest>,
) -> Result<Json<ApiResponse<crate::darkbee::model::VocabularyTopic>>, AppError> {

    let topic = service::create_topic(&state.db, current_user.user_id, req).await?;

    Ok(Json(ApiResponse::success("Topic created successfully", topic)))
}

async fn update_topic(
    State(state): State<AppState>,
    Extension(current_user): Extension<CurrentUser>,
    Path(topic_id): Path<String>,
    Json(req): Json<CreateTopicRequest>,
) -> Result<Json<ApiResponse<crate::darkbee::model::VocabularyTopic>>, AppError> {
    let topic_id = ObjectId::parse_str(&topic_id)
        .map_err(|_| AppError::BadRequest("Invalid topic id".to_string()))?;

    let topic = service::update_topic(&state.db, current_user.user_id, topic_id, req).await?;
    Ok(Json(ApiResponse::success("Topic updated successfully", topic)))
}

async fn list_words(
    State(state): State<AppState>,
    Extension(current_user): Extension<CurrentUser>,
    Path(topic_id): Path<String>,
) -> Result<Json<ApiResponse<Vec<crate::darkbee::model::VocabularyWord>>>, AppError> {
    let topic_id = ObjectId::parse_str(&topic_id)
        .map_err(|_| AppError::BadRequest("Invalid topic id".to_string()))?;

    let words = service::list_words(&state.db, current_user.user_id, topic_id).await?;
    Ok(Json(ApiResponse::success("Words", words)))
}

async fn create_word(
    State(state): State<AppState>,
    Path(topic_id): Path<String>,
    Extension(current_user): Extension<CurrentUser>,
    Json(req): Json<CreateWordRequest>,
) -> Result<Json<ApiResponse<crate::darkbee::model::VocabularyWord>>, AppError> {

    let topic_id = ObjectId::parse_str(&topic_id)
        .map_err(|_| AppError::BadRequest("Invalid topic id".to_string()))?;

    let word = service::create_word(&state.db, current_user.user_id, topic_id, req).await?;

    Ok(Json(ApiResponse::success("Word created successfully", word)))
}

async fn update_word(
    State(state): State<AppState>,
    Extension(current_user): Extension<CurrentUser>,
    Path(word_id): Path<String>,
    Json(req): Json<CreateWordRequest>,
) -> Result<Json<ApiResponse<crate::darkbee::model::VocabularyWord>>, AppError> {
    let word_id = ObjectId::parse_str(&word_id)
        .map_err(|_| AppError::BadRequest("Invalid word id".to_string()))?;

    let word = service::update_word(&state.db, current_user.user_id, word_id, req).await?;
    Ok(Json(ApiResponse::success("Word updated successfully", word)))
}

async fn delete_word(
    State(state): State<AppState>,
    Extension(current_user): Extension<CurrentUser>,
    Path(word_id): Path<String>,
) -> Result<Json<ApiResponse<()>>, AppError> {
    let word_id = ObjectId::parse_str(&word_id)
        .map_err(|_| AppError::BadRequest("Invalid word id".to_string()))?;

    service::delete_word(&state.db, current_user.user_id, word_id).await?;

    Ok(Json(ApiResponse::message("Word deleted successfully")))
}
async fn mark_learned(
    State(state): State<AppState>,
    Extension(current_user): Extension<CurrentUser>,
    Path(word_id): Path<String>,
) -> Result<Json<ApiResponse<()>>, AppError> {
    let word_id = ObjectId::parse_str(&word_id)
        .map_err(|_| AppError::BadRequest("Invalid word id".to_string()))?;

    service::mark_learned(&state.db, current_user.user_id, word_id).await?;
    Ok(Json(ApiResponse::message("Word marked as learned")))
}

async fn bulk_import_words(
    State(state): State<AppState>,
    Path(topic_id): Path<String>,
    Extension(current_user): Extension<CurrentUser>,
    Json(req): Json<BulkImportWordsRequest>,
) -> Result<Json<ApiResponse<String>>, AppError> {

    let topic_id = ObjectId::parse_str(&topic_id)
        .map_err(|_| AppError::BadRequest("Invalid topic id".to_string()))?;

    let total = service::bulk_import_words(
        &state.db,
        current_user.user_id,
        topic_id,
        req.content,
    ).await?;

    Ok(Json(ApiResponse::success(
        &format!("Imported {} words", total),
        "success".to_string(),
    )))
}