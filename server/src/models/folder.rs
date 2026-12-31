use crate::models::media::MediaResponse;
use serde::{Deserialize, Serialize};

#[derive(Deserialize)]
pub struct CreateFolderForm {
    pub name: String,
    pub parent_id: Option<String>,
}

#[derive(Deserialize)]
pub struct UpdateFolderForm {
    pub name: Option<String>,
    pub parent_id: Option<String>,
}

#[derive(Serialize)]
pub struct GetFolderResponse {
    pub total_entries: usize,
    pub entries: Vec<MediaResponse>,
}
