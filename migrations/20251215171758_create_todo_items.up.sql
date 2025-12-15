-- Add up migration script here
CREATE TABLE todo_items (
    id INTEGER PRIMARY KEY,
    title TEXT NOT NULL,
    content TEXT NOT NULL,
    started_at TEXT NOT NULL,
    deadline_at TEXT NULL
);