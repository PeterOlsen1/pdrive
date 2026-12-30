use axum::{
    self, Form, Json, Router,
    body::Body,
    extract::{Multipart, Path, State},
    http::{StatusCode, header},
    response::{IntoResponse, Response},
    routing::{delete, get, post},
};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::{
    db::MediaColumn,
    services::{
        self,
        media::{delete_media_by_id, update_media_by_id},
        storage::read_file,
    },
    state::AppState,
};

#[derive(Serialize)]
struct PostUploadResponse {
    id: String,
    filename: String,
    path: String,
}

#[derive(Serialize)]
struct GetAllMediaResponse {
    total_entries: usize,
    entries: Vec<MediaResponse>,
}

#[derive(Serialize)]
struct MediaResponse {
    id: String,
    filename: String,
    size_bytes: i64,
    url: String,
    content_type: String,
    uploaded_at: String,
}

#[derive(Deserialize)]
struct UpdateMediaForm {
    filename: Option<String>,
    folder_id: Option<String>,
}

pub fn router() -> Router<AppState> {
    Router::new()
        .route("/upload", post(upload_media))
        .route("/{id}", get(get_media))
        .route("/all", get(get_all_media))
        .route("/delete/{id}", delete(delete_media))
        .route("/update/{id}", post(update_media))
}

// Cannot update image contents themselves, just the metadata
async fn update_media(
    State(state): State<AppState>,
    Path(id): Path<String>,
    body: Form<UpdateMediaForm>,
) -> Result<StatusCode, StatusCode> {
    let mut options = vec![];
    if let Some(filename) = &body.filename {
        options.push((MediaColumn::Filename, filename.to_string()));
    }

    if let Some(folder_id) = &body.folder_id {
        options.push((MediaColumn::FolderID, folder_id.to_string()));
    }

    update_media_by_id(state.pool, id.clone(), options)
        .await
        .map_err(|e| {
            eprintln!("Failed to update media {}: {}", id, e);
            StatusCode::INTERNAL_SERVER_ERROR
        })?;

    Ok(StatusCode::OK)
}

async fn delete_media(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> Result<StatusCode, StatusCode> {
    delete_media_by_id(state.pool, id.to_string())
        .await
        .map_err(|e| {
            eprintln!("Failed to delete media {}: {:?}", id, e);
            StatusCode::INTERNAL_SERVER_ERROR
        })?;

    Ok(StatusCode::OK)
}

async fn get_media(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> Result<Response, StatusCode> {
    let media = services::media::get_media_by_id(state.pool, id)
        .await
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?
        .ok_or(StatusCode::NOT_FOUND)?;

    // build response
    let bytes = read_file(&media.path)
        .await
        .map_err(|_| StatusCode::NOT_FOUND)?;

    Response::builder()
        .status(StatusCode::OK)
        .header(header::CONTENT_TYPE, &media.content_type)
        .body(Body::from(bytes))
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)
}

async fn get_all_media(State(state): State<AppState>) -> Result<Response, StatusCode> {
    let media = services::media::get_all_media(state.pool)
        .await
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    let response_vec: Vec<MediaResponse> = media
        .into_iter()
        .map(|m| MediaResponse {
            url: format!("{}/media/{}", &state.url, &m.id),
            id: m.id,
            filename: m.filename,
            size_bytes: m.size_bytes,
            content_type: m.content_type,
            uploaded_at: m.uploaded_at,
        })
        .collect();

    Ok(Json(GetAllMediaResponse {
        total_entries: response_vec.len(),
        entries: response_vec,
    })
    .into_response())
}

async fn upload_media(
    State(state): State<AppState>,
    mut multipart: Multipart,
) -> Result<Json<PostUploadResponse>, StatusCode> {
    while let Some(field) = multipart.next_field().await.unwrap() {
        let upload_filename = field.file_name().unwrap_or("upload.bin").to_string();
        let mime = field.content_type().unwrap().to_string();
        let bytes = field.bytes().await.map_err(|_| StatusCode::BAD_REQUEST)?;
        let id = Uuid::new_v4().to_string();
        let path = format!("{}/{}", state.upload_directory, id);

        let size = bytes.len() as i64;

        tokio::fs::write(&path, bytes).await.map_err(|e| {
            eprintln!("Failed to write upload file: {}", e);
            StatusCode::INTERNAL_SERVER_ERROR
        })?;

        sqlx::query(
            "INSERT INTO media (id, filename, content_type, path, size_bytes) values (?, ?, ?, ?, ?)",
        )
        .bind(&id)
        .bind(&upload_filename)
        .bind(&mime)
        .bind(&path)
        .bind(size)
        .execute(&state.pool)
        .await
        .map_err(|e| {
            eprintln!("Media insert failed: {}", e);
            StatusCode::INTERNAL_SERVER_ERROR
        })?;

        return Ok(Json(PostUploadResponse {
            id,
            filename: upload_filename,
            path,
        }));
    }

    Err(StatusCode::BAD_REQUEST)
}
