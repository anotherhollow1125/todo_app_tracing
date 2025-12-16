use axum::Router;
use axum::routing::{delete, get, post};
use sqlx::SqlitePool;
use tower_http::trace::TraceLayer;

mod end_points;
mod errors;
mod logger;
mod model;
mod new_types;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    logger::init()?;

    let pool = SqlitePool::connect("sqlite:database.db").await?;

    let app = Router::new()
        .route("/", get(end_points::get_all_todo_items))
        .route("/", post(end_points::create_todo_item))
        .route("/{id}", get(end_points::get_todo_item))
        .route("/{id}", post(end_points::update_todo_item))
        .route("/{id}", delete(end_points::delete_todo_item))
        .route("/delete_all", delete(end_points::delete_all_todo_items))
        .with_state(pool)
        .layer(TraceLayer::new_for_http());

    let listener = tokio::net::TcpListener::bind("127.0.0.1:3000").await?;
    axum::serve(listener, app).await?;

    Ok(())
}
