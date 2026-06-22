mod app_state;
mod auth;
mod common;
mod config;
mod darkbee;
mod middleware;

use axum::{middleware as axum_middleware, Router};
use dotenvy::dotenv;
use tower::ServiceBuilder;
use tower_http::cors::CorsLayer;
use std::env;
use tokio::net::TcpListener;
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

    let port = env::var("PORT")
        .unwrap_or_else(|_| "3000".to_string());

    let addr = format!("0.0.0.0:{}", port);

    let listener = TcpListener::bind(&addr)
        .await
        .unwrap();

    println!("DarkBee backend running at http://{}", addr);

    axum::serve(listener, app)
        .await
        .unwrap();
}