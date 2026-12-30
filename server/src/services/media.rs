use crate::db::{self, Media};
use sqlx::{QueryBuilder, Sqlite};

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

pub async fn update_media_by_id(
    pool: sqlx::SqlitePool,
    id: String,
    tuples: Vec<(db::MediaColumn, String)>,
) -> Result<(), sqlx::Error> {
    if tuples.is_empty() {
        return Ok(());
    }

    let mut builder = QueryBuilder::<Sqlite>::new("UPDATE media SET ");

    let mut separated = builder.separated(", ");

    for (col, val) in tuples {
        separated
            .push(col.to_string())
            .push_unseparated(" = ")
            .push_bind_unseparated(val);
    }

    builder.push(" WHERE id = ");
    builder.push_bind(id);

    builder.build().execute(&pool).await?;

    Ok(())
}
