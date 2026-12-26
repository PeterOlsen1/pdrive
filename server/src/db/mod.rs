// TODO: add database table types here

use sqlx::prelude::FromRow;

#[derive(FromRow, Debug)]
pub struct Media {
    pub id: String,
    pub filename: String,
    pub path: String,
    pub content_type: String,
    pub uploaded_at: String,
    pub size_bytes: i64,
    pub folder_id: Option<String>,
}
