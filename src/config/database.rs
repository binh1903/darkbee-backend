use mongodb::{Client, Database};

pub async fn connect_database() -> Database {
    let mongo_uri = std::env::var("MONGODB_URI")
        .expect("MONGODB_URI must be set");

    let db_name = std::env::var("DATABASE_NAME")
        .unwrap_or_else(|_| "darkbee_db".to_string());

    let client = Client::with_uri_str(&mongo_uri)
        .await
        .expect("Failed to connect MongoDB");

    println!("Connected to MongoDB");

    client.database(&db_name)
}