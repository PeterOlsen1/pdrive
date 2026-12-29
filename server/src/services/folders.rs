use crate::db;

pub async fn create_folder(
    pool: sqlx::SqlitePool,
    name: String,
    parent_id: String,
) -> Result<(), sqlx::Error> {
    sqlx::query("INSERT INTO folders (name, parent_id) values (? ?)")
        .bind(name)
        .bind(parent_id)
        .execute(&pool)
        .await?;

    Ok(())
}

pub async fn update_folder(
    pool: sqlx::SqlitePool,
    id: String,
    tuples: Vec<(db::FolderColumn, String)>,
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
