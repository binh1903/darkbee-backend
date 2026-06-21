use mongodb::{
    bson::{doc, oid::ObjectId, DateTime},
    Database,
};

use crate::{
    common::error::AppError,
    darkbee::{
        dto::{CreateTopicRequest, CreateWordRequest, VocabularyDashboardResponse},
        model::{VocabularyTopic, VocabularyWord},
    },
};

pub async fn create_topic(
    db: &Database,
    user_id: ObjectId,
    req: CreateTopicRequest,
) -> Result<VocabularyTopic, AppError> {
    if req.name.trim().is_empty() {
        return Err(AppError::BadRequest("Topic name is required".to_string()));
    }

    let collection = db.collection::<VocabularyTopic>("vocabulary_topics");

    let now = DateTime::now();

    let topic = VocabularyTopic {
        id: ObjectId::new(),
        user_id,
        name: req.name,
        created_at: now,
        updated_at: now,
    };

    collection.insert_one(&topic).await?;

    Ok(topic)
}


pub async fn update_topic(
    db: &Database,
    user_id: ObjectId,
    topic_id: ObjectId,
    req: CreateTopicRequest,
) -> Result<VocabularyTopic, AppError> {
    if req.name.trim().is_empty() {
        return Err(AppError::BadRequest("Topic name is required".to_string()));
    }

    let collection = db.collection::<VocabularyTopic>("vocabulary_topics");

    let result = collection
        .update_one(
            doc! { "_id": topic_id, "user_id": user_id },
            doc! { "$set": { "name": req.name.trim(), "updated_at": DateTime::now() } },
        )
        .await?;

    if result.matched_count == 0 {
        return Err(AppError::NotFound("Topic not found".to_string()));
    }

    collection
        .find_one(doc! { "_id": topic_id, "user_id": user_id })
        .await?
        .ok_or_else(|| AppError::NotFound("Topic not found".to_string()))
}

pub async fn create_word(
    db: &Database,
    user_id: ObjectId,
    topic_id: ObjectId,
    req: CreateWordRequest,
) -> Result<VocabularyWord, AppError> {
    if req.name.trim().is_empty() {
        return Err(AppError::BadRequest("Word name is required".to_string()));
    }

    if req.meaning.trim().is_empty() {
        return Err(AppError::BadRequest("Meaning is required".to_string()));
    }

    let collection = db.collection::<VocabularyWord>("vocabulary_words");

    let now = DateTime::now();

    let word = VocabularyWord {
        id: ObjectId::new(),
        topic_id,
        user_id,
        name: req.name,
        meaning: req.meaning,
        pronunciation: req.pronunciation,
        word_type: req.word_type,
        example: req.example,
        learned: false,
        created_at: now,
        updated_at: now,
    };

    collection.insert_one(&word).await?;

    Ok(word)
}

pub async fn dashboard(
    db: &Database,
    user_id: ObjectId,
) -> Result<VocabularyDashboardResponse, AppError> {
    let topics = db.collection::<VocabularyTopic>("vocabulary_topics");
    let words = db.collection::<VocabularyWord>("vocabulary_words");

    let total_topics = topics.count_documents(doc! { "user_id": user_id }).await?;
    let total_words = words.count_documents(doc! { "user_id": user_id }).await?;

    Ok(VocabularyDashboardResponse {
        total_topics,
        total_words,
    })
}

pub async fn list_topics(
    db: &Database,
    user_id: ObjectId,
) -> Result<Vec<VocabularyTopic>, AppError> {
    let collection = db.collection::<VocabularyTopic>("vocabulary_topics");

    let mut cursor = collection
        .find(doc! { "user_id": user_id })
        .sort(doc! { "created_at": -1 })
        .await?;

    let mut topics = Vec::new();
    while cursor.advance().await? {
        topics.push(cursor.deserialize_current()?);
    }

    Ok(topics)
}

pub async fn list_words(
    db: &Database,
    user_id: ObjectId,
    topic_id: ObjectId,
) -> Result<Vec<VocabularyWord>, AppError> {
    let collection = db.collection::<VocabularyWord>("vocabulary_words");

    // Verify the topic belongs to the requesting user
    let topics = db.collection::<VocabularyTopic>("vocabulary_topics");
    if topics
        .find_one(doc! { "_id": topic_id, "user_id": user_id })
        .await?
        .is_none()
    {
        return Err(AppError::NotFound("Topic not found".to_string()));
    }

    let mut cursor = collection
        .find(doc! { "topic_id": topic_id, "user_id": user_id })
        .sort(doc! { "created_at": 1 })
        .await?;

    let mut words = Vec::new();
    while cursor.advance().await? {
        words.push(cursor.deserialize_current()?);
    }

    Ok(words)
}


pub async fn update_word(
    db: &Database,
    user_id: ObjectId,
    word_id: ObjectId,
    req: CreateWordRequest,
) -> Result<VocabularyWord, AppError> {
    if req.name.trim().is_empty() {
        return Err(AppError::BadRequest("Word name is required".to_string()));
    }

    if req.meaning.trim().is_empty() {
        return Err(AppError::BadRequest("Meaning is required".to_string()));
    }

    let collection = db.collection::<VocabularyWord>("vocabulary_words");

    let result = collection
        .update_one(
            doc! { "_id": word_id, "user_id": user_id },
            doc! {
                "$set": {
                    "name": req.name.trim(),
                    "meaning": req.meaning.trim(),
                    "pronunciation": req.pronunciation,
                    "word_type": req.word_type,
                    "example": req.example,
                    "updated_at": DateTime::now()
                }
            },
        )
        .await?;

    if result.matched_count == 0 {
        return Err(AppError::NotFound("Word not found".to_string()));
    }

    collection
        .find_one(doc! { "_id": word_id, "user_id": user_id })
        .await?
        .ok_or_else(|| AppError::NotFound("Word not found".to_string()))
}

pub async fn delete_word(
    db: &Database,
    user_id: ObjectId,
    word_id: ObjectId,
) -> Result<(), AppError> {
    let collection = db.collection::<VocabularyWord>("vocabulary_words");

    let result = collection
        .delete_one(doc! { "_id": word_id, "user_id": user_id })
        .await?;

    if result.deleted_count == 0 {
        return Err(AppError::NotFound("Word not found".to_string()));
    }

    Ok(())
}

pub async fn mark_learned(
    db: &Database,
    user_id: ObjectId,
    word_id: ObjectId,
) -> Result<(), AppError> {
    let collection = db.collection::<VocabularyWord>("vocabulary_words");

    let result = collection
        .update_one(
            doc! { "_id": word_id, "user_id": user_id },
            doc! { "$set": { "learned": true, "updated_at": DateTime::now() } },
        )
        .await?;

    if result.matched_count == 0 {
        return Err(AppError::NotFound("Word not found".to_string()));
    }

    Ok(())
}

pub async fn bulk_import_words(
    db: &Database,
    user_id: ObjectId,
    topic_id: ObjectId,
    content: String,
) -> Result<u32, AppError> {
    let collection = db.collection::<VocabularyWord>("vocabulary_words");
    let mut count = 0;

    let mut name = String::new();
    let mut pronunciation: Option<String> = None;
    let mut word_type: Option<String> = None;
    let mut meaning = String::new();
    let mut example: Option<String> = None;

    async fn insert_word(
        collection: &mongodb::Collection<VocabularyWord>,
        user_id: ObjectId,
        topic_id: ObjectId,
        name: &str,
        meaning: &str,
        pronunciation: Option<String>,
        word_type: Option<String>,
        example: Option<String>,
    ) -> Result<bool, AppError> {
        if name.trim().is_empty() || meaning.trim().is_empty() {
            return Ok(false);
        }

        let now = DateTime::now();

        let word = VocabularyWord {
            id: ObjectId::new(),
            topic_id,
            user_id,
            name: name.trim().to_string(),
            meaning: meaning.trim().to_string(),
            pronunciation,
            word_type,
            example,
            learned: false,
            created_at: now,
            updated_at: now,
        };

        collection.insert_one(&word).await?;
        Ok(true)
    }

    for raw_line in content.lines() {
        let line = raw_line.trim();

        if line.is_empty() {
            continue;
        }

        if line.starts_with("Word type:")
            || line.starts_with("IPA:")
            || line.starts_with("Meaning:")
            || line.contains("Example:")
        {
            if line.starts_with("Word type:") {
                word_type = Some(line.replace("Word type:", "").trim().to_string());
            } else if line.starts_with("IPA:") {
                pronunciation = Some(line.replace("IPA:", "").trim().to_string());
            } else if line.starts_with("Meaning:") {
                meaning = line.replace("Meaning:", "").trim().to_string();
            } else if line.contains("Example:") {
                example = Some(
                    line.replace("👉 Example:", "")
                        .replace("Example:", "")
                        .trim()
                        .to_string(),
                );

                if insert_word(
                    &collection,
                    user_id,
                    topic_id,
                    &name,
                    &meaning,
                    pronunciation.clone(),
                    word_type.clone(),
                    example.clone(),
                )
                    .await?
                {
                    count += 1;
                }

                name.clear();
                pronunciation = None;
                word_type = None;
                meaning.clear();
                example = None;
            }
        } else {
            name = line
                .trim_start_matches(|c: char| c.is_ascii_digit() || c == '.')
                .trim()
                .to_string();
        }
    }

    Ok(count)
}