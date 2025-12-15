use crate::errors::ValidationError;
use chrono::{DateTime, Utc};

#[derive(serde::Serialize, serde::Deserialize, Debug)]
pub struct ToDoItem {
    pub title: String,
    pub content: String,
    pub started_at: DateTime<Utc>,
    pub deadline_at: Option<DateTime<Utc>>,
}

#[derive(serde::Deserialize, Debug)]
pub struct ToDoItemForUpdate {
    pub title: Option<String>,
    pub content: Option<String>,
    pub started_at: Option<DateTime<Utc>>,
    pub deadline_at: Option<DateTime<Utc>>,
}

#[derive(serde::Serialize, Debug)]
pub struct ValidatedToDoItem {
    pub id: u32,
    pub title: String,
    pub content: String,
    pub started_at: DateTime<Utc>,
    pub deadline_at: Option<DateTime<Utc>>,
}

impl TryFrom<(u32, ToDoItem)> for ValidatedToDoItem {
    type Error = ValidationError;

    #[tracing::instrument(err)]
    fn try_from(
        (
            id,
            ToDoItem {
                title,
                content,
                started_at,
                deadline_at: deadline,
            },
        ): (u32, ToDoItem),
    ) -> Result<Self, Self::Error> {
        // タイトルは1文字以上20文字以下
        if title.is_empty() || title.len() > 20 {
            return Err(ValidationError::new(
                "Title must be between 1 and 20 characters.",
            ));
        }

        // コンテンツは1文字以上100文字以下
        if content.is_empty() || content.len() > 100 {
            return Err(ValidationError::new(
                "Content must be between 1 and 100 characters.",
            ));
        }

        // deadlineが存在する場合、started_atより後であること
        if let Some(deadline) = deadline
            && deadline <= started_at
        {
            return Err(ValidationError::new(
                "deadline_at must be after started_at.",
            ));
        }

        Ok(ValidatedToDoItem {
            id,
            title,
            content,
            started_at,
            deadline_at: deadline,
        })
    }
}
