mod app_state;
mod auth;
mod common;
mod config;
mod darkbee;
mod middleware;

use axum::{middleware as axum_middleware, Router};
use dotenvy::dotenv;
use std::net::SocketAddr;
use axum::routing::get;
use tower::ServiceBuilder;
use tower_http::cors::CorsLayer;

use app_state::AppState;
use config::database::connect_database;
use middleware::{
    auth_middleware::auth_middleware,
    role_middleware::admin_only,
};

#[tokio::main]
async fn main() {
    dotenv().ok();

    let db = connect_database().await;
    let state = AppState { db };

    let protected_layer = ServiceBuilder::new()
        .layer(axum_middleware::from_fn_with_state(
            state.clone(),
            auth_middleware,
        ));

    let admin_layer = ServiceBuilder::new()
        .layer(axum_middleware::from_fn_with_state(
            state.clone(),
            auth_middleware,
        ))
        .layer(axum_middleware::from_fn(admin_only));

    let app = Router::new()
        .route("/", get(|| async { "DarkBee API is running!" }))
        .route("/health", get(|| async { "OK" }))
        .nest("/auth", auth::handler::public_routes())
        .nest(
            "/auth/admin",
            auth::handler::admin_routes().layer(admin_layer),
        )
        .nest(
            "/darkbee",
            darkbee::handler::routes().layer(protected_layer),
        )
        .layer(CorsLayer::permissive())
        .with_state(state);

    let addr: SocketAddr = std::env::var("SERVER_ADDR")
        .unwrap_or_else(|_| "127.0.0.1:3000".to_string())
        .parse()
        .expect("Invalid SERVER_ADDR");

    println!("DarkBee backend running at http://{}", addr);

    let listener = tokio::net::TcpListener::bind(addr).await.unwrap();
    axum::serve(listener, app).await.unwrap();
}