// TODO: add database table types here

use sqlx::prelude::FromRow;

#[derive(FromRow, Debug)]
pub struct Folder {
    pub id: String,
    pub name: String,
    pub parent_id: String,
    pub created_at: String,
}

pub enum FolderColumn {
    ID,
    Name,
    ParentID,
    CreatedAt,
}

impl FolderColumn {
    pub fn to_string(self) -> String {
        let ret = match self {
            FolderColumn::ID => "id",
            FolderColumn::Name => "name",
            FolderColumn::CreatedAt => "created_at",
            FolderColumn::ParentID => "parent_id",
        };

        ret.to_string()
    }
}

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

pub enum MediaColumn {
    ID,
    Filename,
    Path,
    ContentType,
    UploadedAt,
    SizeBytes,
    FolderID,
}

impl MediaColumn {
    pub fn to_string(self) -> String {
        let ret = match self {
            MediaColumn::ID => "id",
            MediaColumn::Filename => "filename",
            MediaColumn::Path => "path",
            MediaColumn::ContentType => "content_type",
            MediaColumn::UploadedAt => "uploaded_at",
            MediaColumn::SizeBytes => "size_bytes",
            MediaColumn::FolderID => "folder_id",
        };

        ret.to_string()
    }
}
