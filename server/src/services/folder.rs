use crate::models::{
    folder::{EditableFolderColumn, Folder},
    media::Media,
};

pub async fn create_folder(
    pool: sqlx::SqlitePool,
    id: &str,
    name: &str,
    parent_id: Option<String>,
) -> Result<(), sqlx::Error> {
    sqlx::query("INSERT INTO folders (id, name, parent_id) values (?, ?, ?)")
        .bind(id)
        .bind(name)
        .bind(parent_id)
        .execute(&pool)
        .await?;

    Ok(())
}

pub async fn update_folder(
    pool: sqlx::SqlitePool,
    id: &str,
    tuples: Vec<(EditableFolderColumn, &String)>,
) -> Result<(), sqlx::Error> {
    if tuples.is_empty() {
        return Ok(());
    }

    let mut builder = sqlx::QueryBuilder::<sqlx::Sqlite>::new("UPDATE folders SET ");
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

pub async fn get_folder(pool: sqlx::SqlitePool, id: &str) -> Result<Vec<Media>, sqlx::Error> {
    let query = sqlx::query_as::<_, Media>("SELECT * FROM media WHERE folder_id = ?")
        .bind(id)
        .fetch_all(&pool)
        .await?;

    Ok(query)
}

pub async fn get_subfolders(pool: sqlx::SqlitePool, id: &str) -> Result<Vec<Folder>, sqlx::Error> {
    let query = sqlx::query_as::<_, Folder>("SELECT * FROM folders WHERE parent_id = ?")
        .bind(id)
        .fetch_all(&pool)
        .await?;

    Ok(query)
}
