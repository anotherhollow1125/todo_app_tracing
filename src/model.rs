use crate::errors::ValidationError;
use crate::new_types::NonEmptyString;
use chrono::{DateTime, Utc};

#[derive(serde::Serialize, Debug)]
pub struct ToDoItem {
    pub id: u32,
    pub title: String,
    pub content: String,
    pub started_at: DateTime<Utc>,
    pub deadline_at: Option<DateTime<Utc>>,
}

#[derive(serde::Deserialize, Debug)]
pub struct ToDoItemInput {
    pub title: Option<String>,
    pub content: Option<String>,
    pub started_at: Option<DateTime<Utc>>,
    pub deadline_at: Option<DateTime<Utc>>,
}

#[derive(serde::Serialize, Debug)]
pub struct ValidatedToDoItem {
    pub id: u32,
    pub title: NonEmptyString,
    pub content: NonEmptyString,
    pub started_at: DateTime<Utc>,
    pub deadline_at: Option<DateTime<Utc>>,
}

impl TryFrom<(u32, ToDoItemInput)> for ValidatedToDoItem {
    type Error = ValidationError;

    #[tracing::instrument(err)]
    fn try_from(
        (
            id,
            ToDoItemInput {
                title,
                content,
                started_at,
                deadline_at: deadline,
            },
        ): (u32, ToDoItemInput),
    ) -> Result<Self, Self::Error> {
        let title = NonEmptyString::try_new(title.unwrap_or("untitled".to_string()))?;
        let content = NonEmptyString::try_new(content.unwrap_or("default".to_string()))?;
        let started_at = started_at.unwrap_or_else(Utc::now);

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

impl From<ValidatedToDoItem> for ToDoItem {
    fn from(item: ValidatedToDoItem) -> Self {
        ToDoItem {
            id: item.id,
            title: item.title.into_inner(),
            content: item.content.into_inner(),
            started_at: item.started_at,
            deadline_at: item.deadline_at,
        }
    }
}
