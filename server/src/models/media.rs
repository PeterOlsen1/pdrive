use serde::{Deserialize, Serialize};
use sqlx::prelude::FromRow;

#[derive(Serialize)]
pub struct PostUploadResponse {
    pub id: String,
    pub filename: String,
    pub path: String,
}

#[derive(Serialize)]
pub struct GetAllMediaResponse {
    pub total_entries: usize,
    pub entries: Vec<MediaResponse>,
}

#[derive(Serialize)]
pub struct MediaResponse {
    pub id: String,
    pub filename: String,
    pub size_bytes: i64,
    pub url: String,
    pub content_type: String,
    pub uploaded_at: String,
}

#[derive(Deserialize)]
pub struct UpdateMediaForm {
    pub filename: Option<String>,
    pub folder_id: Option<String>,
}

// DB models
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

pub enum EditableMediaColumn {
    Filename,
    FolderID,
}

impl EditableMediaColumn {
    pub fn to_string(self) -> String {
        let ret = match self {
            EditableMediaColumn::Filename => "filename",
            EditableMediaColumn::FolderID => "folder_id",
        };

        ret.to_string()
    }
}
