use axum::{
    Json,
    extract::{Path, State},
};

use crate::{
    errors::AppError,
    model::{ToDoItem, ToDoItemInput, ValidatedToDoItem},
};

use chrono::{DateTime, Utc};

#[tracing::instrument(err)]
pub async fn get_all_todo_items(
    State(pool): State<sqlx::SqlitePool>,
) -> Result<Json<Vec<ToDoItem>>, AppError> {
    let all_todo_items = sqlx::query_as!(
        ToDoItem,
        r#"
        SELECT id as "id: u32", title, content, started_at as "started_at: DateTime<Utc>", deadline_at as "deadline_at: DateTime<Utc>"
        FROM todo_items
        "#
    )
    .fetch_all(&pool)
    .await?;

    Ok(Json(all_todo_items))
}

#[tracing::instrument(err)]
pub async fn get_todo_item(
    State(pool): State<sqlx::SqlitePool>,
    Path(id): Path<u32>,
) -> Result<Json<ToDoItem>, AppError> {
    let todo_item = sqlx::query_as!(
        ToDoItem,
        r#"
        SELECT id as "id: u32", title, content, started_at as "started_at: DateTime<Utc>", deadline_at as "deadline_at: DateTime<Utc>"
        FROM todo_items
        WHERE id = ?
        "#,
        id
    )
    .fetch_optional(&pool)
    .await?.ok_or_else(|| AppError::NotFound)?;

    Ok(Json(todo_item))
}

#[tracing::instrument(err)]
pub async fn create_todo_item(
    State(pool): State<sqlx::SqlitePool>,
    Json(item): Json<ToDoItemInput>,
) -> Result<Json<ToDoItem>, AppError> {
    let max_id = sqlx::query_scalar!("SELECT MAX(id) FROM todo_items")
        .fetch_one(&pool)
        .await?
        .unwrap_or(0);

    let new_id: u32 = (max_id + 1)
        .try_into()
        .map_err(|e| anyhow::anyhow!("ID conversion error: {}", e))?;

    let validated_todo_item: ValidatedToDoItem = (new_id, item).try_into()?;

    let todo_item: ToDoItem = validated_todo_item.into();

    sqlx::query!(
        r#"
        INSERT INTO todo_items (id, title, content, started_at, deadline_at)
        VALUES (?, ?, ?, ?, ?)
        "#,
        todo_item.id,
        todo_item.title,
        todo_item.content,
        todo_item.started_at,
        todo_item.deadline_at,
    )
    .execute(&pool)
    .await?;

    Ok(Json(todo_item))
}

#[tracing::instrument(err)]
pub async fn update_todo_item(
    State(pool): State<sqlx::SqlitePool>,
    Path(id): Path<u32>,
    Json(item): Json<ToDoItemInput>,
) -> Result<Json<ToDoItem>, AppError> {
    let existing_item = sqlx::query_as!(
        ToDoItem,
        r#"
        SELECT id as "id: u32", title, content, started_at as "started_at: DateTime<Utc>", deadline_at as "deadline_at: DateTime<Utc>"
        FROM todo_items
        WHERE id = ?
        "#,
        id
    )
    .fetch_optional(&pool)
    .await?.ok_or_else(|| AppError::NotFound)?;

    let updated_item = ToDoItemInput {
        title: item.title.or(Some(existing_item.title)),
        content: item.content.or(Some(existing_item.content)),
        started_at: item.started_at.or(Some(existing_item.started_at)),
        deadline_at: item.deadline_at.or(existing_item.deadline_at),
    };

    let validated_todo_item: ValidatedToDoItem = (id, updated_item).try_into()?;

    let todo_item: ToDoItem = validated_todo_item.into();

    sqlx::query!(
        r#"
        UPDATE todo_items
        SET title = ?, content = ?, started_at = ?, deadline_at = ?
        WHERE id = ?
        "#,
        todo_item.title,
        todo_item.content,
        todo_item.started_at,
        todo_item.deadline_at,
        id,
    )
    .execute(&pool)
    .await?;

    Ok(Json(todo_item))
}

#[tracing::instrument(err)]
pub async fn delete_todo_item(
    State(pool): State<sqlx::SqlitePool>,
    Path(id): Path<u32>,
) -> Result<(), AppError> {
    let result = sqlx::query!(
        r#"
        DELETE FROM todo_items
        WHERE id = ?
        "#,
        id
    )
    .execute(&pool)
    .await?;

    if result.rows_affected() == 0 {
        return Err(AppError::NotFound);
    }

    Ok(())
}

#[tracing::instrument(err)]
pub async fn delete_all_todo_items(State(pool): State<sqlx::SqlitePool>) -> Result<(), AppError> {
    sqlx::query!(
        r#"
        DELETE FROM todo_items
        "#
    )
    .execute(&pool)
    .await?;

    Ok(())
}
