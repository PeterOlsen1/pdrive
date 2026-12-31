use serde::{Deserialize, Serialize};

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
