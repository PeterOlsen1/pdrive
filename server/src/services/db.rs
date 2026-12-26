use crate::db::Media;

pub async fn get_media_by_id(
    pool: sqlx::SqlitePool,
    id: String,
) -> Result<Option<Media>, sqlx::Error> {
    let media = sqlx::query_as::<_, Media>("SELECT * FROM media WHERE ID = ?")
        .bind(&id)
        .fetch_optional(&pool)
        .await;

    media
}

pub async fn get_all_media(pool: sqlx::SqlitePool) -> Result<Vec<Media>, sqlx::Error> {
    let media = sqlx::query_as::<_, Media>("SELECT * FROM media")
        .fetch_all(&pool)
        .await;

    println!("{:?}", media);
    media
}

pub async fn delete_media_by_id(pool: sqlx::SqlitePool, id: String) -> Result<(), sqlx::Error> {
    sqlx::query("DELETE FROM media WHERE ID = ?")
        .bind(&id)
        .fetch_optional(&pool)
        .await?;

    Ok(())
}
