pub mod entities;
pub mod migration;

use sea_orm::{Database, DatabaseConnection, DbErr};

pub async fn setup_database(database_url: &str) -> DatabaseConnection {
    Database::connect(database_url)
        .await
        .expect("Failed to connect to database")
}

pub async fn run_migrations(db: &DatabaseConnection) -> Result<(), DbErr> {
    migration::run(db).await
}
