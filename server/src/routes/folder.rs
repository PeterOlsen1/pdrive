// This file describes all routes that modify folders
// They will all have the /folder prefix
//
// To remove a folder
// DELETE /folder/remove/id
//
// To create a folder
// POST /folder/create
//
// To update a folder name
// POST /folder/update/{id}
//
// To list all items in a folder
// GET /folder/{id}
//
// To list all folders
// GET /folder/subfolders/{id}
//
// If you want to udpate the folder of media, see /media/

use axum::{
    Form, Json, Router,
    extract::{Path, State},
    http::StatusCode,
    response::{IntoResponse, Response},
    routing::{get, post},
};
use uuid::Uuid;

use crate::{
    models::folder::EditableFolderColumn,
    models::{
        folder::{CreateFolderForm, GetFolderResponse, UpdateFolderForm},
        media::MediaResponse,
    },
    services::folder,
    state::AppState,
};

pub fn router() -> Router<AppState> {
    Router::new()
        .route("/create", post(create_folder))
        .route("/update/{id}", post(update_folder))
        .route("/media/{id}", get(get_folder_media))
        .route("/subfolders/{id}", get(get_folder_subfolders))
}

async fn get_folder_subfolders(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> Result<Response, StatusCode> {
    Ok(StatusCode::NOT_IMPLEMENTED.into_response())
}

async fn get_folder_media(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> Result<Response, StatusCode> {
    let media = folder::get_folder(state.pool, &id).await.map_err(|e| {
        eprintln!("Failed to get folder items {}: {}", id, e);
        StatusCode::INTERNAL_SERVER_ERROR
    })?;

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

    Ok(Json(GetFolderResponse {
        total_entries: response_vec.len(),
        entries: response_vec,
    })
    .into_response())
}

async fn create_folder(
    State(state): State<AppState>,
    body: Form<CreateFolderForm>,
) -> Result<StatusCode, StatusCode> {
    let id = Uuid::new_v4();
    folder::create_folder(
        state.pool,
        &id.to_string(),
        &body.name,
        body.parent_id.clone(),
    )
    .await
    .map_err(|e| {
        eprintln!("Failed to create folder: {}", e);
        StatusCode::INTERNAL_SERVER_ERROR
    })?;

    Ok(StatusCode::OK)
}

async fn update_folder(
    State(state): State<AppState>,
    Path(id): Path<String>,
    body: Form<UpdateFolderForm>,
) -> Result<StatusCode, StatusCode> {
    let mut options = vec![];
    if let Some(folder_name) = &body.name {
        options.push((EditableFolderColumn::Name, folder_name));
    }

    if let Some(parent_id) = &body.parent_id {
        options.push((EditableFolderColumn::ParentID, parent_id));
    }

    folder::update_folder(state.pool, &id, options)
        .await
        .map_err(|e| {
            eprintln!("Failed to update folder {}: {}", id, e);
            StatusCode::INTERNAL_SERVER_ERROR
        })?;

    Ok(StatusCode::OK)
}
