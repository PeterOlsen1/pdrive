use crate::models::media::MediaResponse;
use serde::{Deserialize, Serialize};
use sqlx::prelude::FromRow;

// Route info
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

// DB models
#[derive(FromRow, Debug)]
pub struct Folder {
    pub id: String,
    pub name: String,
    pub parent_id: String,
    pub created_at: String,
    pub subfolder_count: i64,
    pub item_count: i64,
}

//
pub enum EditableFolderColumn {
    Name,
    ParentID,
}

impl EditableFolderColumn {
    pub fn to_string(self) -> String {
        let ret = match self {
            EditableFolderColumn::Name => "name",
            EditableFolderColumn::ParentID => "parent_id",
        };

        ret.to_string()
    }
}
