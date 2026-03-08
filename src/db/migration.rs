use sea_orm::MigrationTrait;
use sea_orm_migration::prelude::*;

pub struct Migration;

impl MigrationName for Migration {
    fn name(&self) -> &str {
        "m20240101_000001_initial"
    }
}

#[async_trait::async_trait]
impl MigrationTrait for Migration {
    async fn up(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        // Users table
        manager
            .create_table(
                Table::create()
                    .table(Users::Table)
                    .if_not_exists()
                    .col(
                        ColumnDef::new(Users::Id)
                            .integer()
                            .not_null()
                            .auto_increment()
                            .primary_key(),
                    )
                    .col(ColumnDef::new(Users::Username).string().not_null().unique_key())
                    .col(ColumnDef::new(Users::Email).string().unique_key())
                    .col(ColumnDef::new(Users::PasswordHash).string().not_null())
                    .col(ColumnDef::new(Users::CreatedAt).timestamp().default(Expr::current_timestamp()))
                    .col(ColumnDef::new(Users::UpdatedAt).timestamp().default(Expr::current_timestamp()))
                    .to_owned(),
            )
            .await?;

        // MySites table
        manager
            .create_table(
                Table::create()
                    .table(MySites::Table)
                    .if_not_exists()
                    .col(
                        ColumnDef::new(MySites::Id)
                            .integer()
                            .not_null()
                            .auto_increment()
                            .primary_key(),
                    )
                    .col(ColumnDef::new(MySites::Site).string().not_null().unique_key())
                    .col(ColumnDef::new(MySites::Nickname).string().not_null())
                    .col(ColumnDef::new(MySites::SortId).integer().default(1))
                    .col(ColumnDef::new(MySites::Tags).json().null())
                    .col(ColumnDef::new(MySites::UserId).string().null())
                    .col(ColumnDef::new(MySites::Username).string().null())
                    .col(ColumnDef::new(MySites::Email).string().null())
                    .col(ColumnDef::new(MySites::Passkey).string().null())
                    .col(ColumnDef::new(MySites::Authkey).string().null())
                    .col(ColumnDef::new(MySites::Cookie).text().null())
                    .col(ColumnDef::new(MySites::UserAgent).text().null())
                    .col(ColumnDef::new(MySites::Rss).string().null())
                    .col(ColumnDef::new(MySites::Torrents).string().null())
                    .col(ColumnDef::new(MySites::Available).boolean().default(true))
                    .col(ColumnDef::new(MySites::SignIn).boolean().default(true))
                    .col(ColumnDef::new(MySites::GetInfo).boolean().default(true))
                    .col(ColumnDef::new(MySites::RepeatTorrents).boolean().default(true))
                    .col(ColumnDef::new(MySites::BrushFree).boolean().default(true))
                    .col(ColumnDef::new(MySites::BrushRss).boolean().default(false))
                    .col(ColumnDef::new(MySites::PackageFile).boolean().default(true))
                    .col(ColumnDef::new(MySites::HrDiscern).boolean().default(false))
                    .col(ColumnDef::new(MySites::SearchTorrents).boolean().default(true))
                    .col(ColumnDef::new(MySites::ShowInDash).boolean().default(true))
                    .col(ColumnDef::new(MySites::Proxy).string().null())
                    .col(ColumnDef::new(MySites::RemoveTorrentRules).json().null())
                    .col(ColumnDef::new(MySites::Mirror).string().null())
                    .col(ColumnDef::new(MySites::TimeJoin).timestamp().default(Expr::current_timestamp()))
                    .col(ColumnDef::new(MySites::LatestActive).timestamp().null())
                    .col(ColumnDef::new(MySites::Mail).integer().default(0))
                    .col(ColumnDef::new(MySites::Notice).integer().default(0))
                    .col(ColumnDef::new(MySites::SignInfo).json().null())
                    .col(ColumnDef::new(MySites::Status).json().null())
                    .col(ColumnDef::new(MySites::CreatedAt).timestamp().default(Expr::current_timestamp()))
                    .col(ColumnDef::new(MySites::UpdatedAt).timestamp().default(Expr::current_timestamp()))
                    .to_owned(),
            )
            .await?;

        // Downloaders table
        manager
            .create_table(
                Table::create()
                    .table(Downloaders::Table)
                    .if_not_exists()
                    .col(
                        ColumnDef::new(Downloaders::Id)
                            .integer()
                            .not_null()
                            .auto_increment()
                            .primary_key(),
                    )
                    .col(ColumnDef::new(Downloaders::Name).string().not_null())
                    .col(ColumnDef::new(Downloaders::DownloaderType).string().not_null())
                    .col(ColumnDef::new(Downloaders::Host).string().not_null())
                    .col(ColumnDef::new(Downloaders::Port).integer().not_null())
                    .col(ColumnDef::new(Downloaders::Username).string().null())
                    .col(ColumnDef::new(Downloaders::Password).string().null())
                    .col(ColumnDef::new(Downloaders::Available).boolean().default(true))
                    .col(ColumnDef::new(Downloaders::CreatedAt).timestamp().default(Expr::current_timestamp()))
                    .col(ColumnDef::new(Downloaders::UpdatedAt).timestamp().default(Expr::current_timestamp()))
                    .to_owned(),
            )
            .await?;

        // ScheduledTasks table
        manager
            .create_table(
                Table::create()
                    .table(ScheduledTasks::Table)
                    .if_not_exists()
                    .col(
                        ColumnDef::new(ScheduledTasks::Id)
                            .integer()
                            .not_null()
                            .auto_increment()
                            .primary_key(),
                    )
                    .col(ColumnDef::new(ScheduledTasks::Name).string().not_null())
                    .col(ColumnDef::new(ScheduledTasks::TaskType).string().not_null())
                    .col(ColumnDef::new(ScheduledTasks::CronExpr).string().null())
                    .col(ColumnDef::new(ScheduledTasks::Enabled).boolean().default(true))
                    .col(ColumnDef::new(ScheduledTasks::SiteId).integer().null())
                    .col(ColumnDef::new(ScheduledTasks::Config).json().null())
                    .col(ColumnDef::new(ScheduledTasks::LastRun).timestamp().null())
                    .col(ColumnDef::new(ScheduledTasks::NextRun).timestamp().null())
                    .col(ColumnDef::new(ScheduledTasks::CreatedAt).timestamp().default(Expr::current_timestamp()))
                    .col(ColumnDef::new(ScheduledTasks::UpdatedAt).timestamp().default(Expr::current_timestamp()))
                    .to_owned(),
            )
            .await?;

        // MonkeyTokens table (for browser extension auth)
        manager
            .create_table(
                Table::create()
                    .table(MonkeyTokens::Table)
                    .if_not_exists()
                    .col(
                        ColumnDef::new(MonkeyTokens::Id)
                            .integer()
                            .not_null()
                            .auto_increment()
                            .primary_key(),
                    )
                    .col(ColumnDef::new(MonkeyTokens::Token).string().not_null().unique_key())
                    .col(ColumnDef::new(MonkeyTokens::Name).string().not_null())
                    .col(ColumnDef::new(MonkeyTokens::Enabled).boolean().default(true))
                    .col(ColumnDef::new(MonkeyTokens::CreatedAt).timestamp().default(Expr::current_timestamp()))
                    .to_owned(),
            )
            .await?;

        Ok(())
    }

    async fn down(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        manager
            .drop_table(Table::drop().table(MonkeyTokens::Table).to_owned())
            .await?;
        manager
            .drop_table(Table::drop().table(ScheduledTasks::Table).to_owned())
            .await?;
        manager
            .drop_table(Table::drop().table(Downloaders::Table).to_owned())
            .await?;
        manager
            .drop_table(Table::drop().table(MySites::Table).to_owned())
            .await?;
        manager
            .drop_table(Table::drop().table(Users::Table).to_owned())
            .await?;
        Ok(())
    }
}

#[derive(Iden)]
enum Users {
    Table,
    Id,
    Username,
    Email,
    PasswordHash,
    CreatedAt,
    UpdatedAt,
}

#[derive(Iden)]
enum MySites {
    Table,
    Id,
    Site,
    Nickname,
    SortId,
    Tags,
    UserId,
    Username,
    Email,
    Passkey,
    Authkey,
    Cookie,
    UserAgent,
    Rss,
    Torrents,
    Available,
    SignIn,
    GetInfo,
    RepeatTorrents,
    BrushFree,
    BrushRss,
    PackageFile,
    HrDiscern,
    SearchTorrents,
    ShowInDash,
    Proxy,
    RemoveTorrentRules,
    Mirror,
    TimeJoin,
    LatestActive,
    Mail,
    Notice,
    SignInfo,
    Status,
    CreatedAt,
    UpdatedAt,
}

#[derive(Iden)]
enum Downloaders {
    Table,
    Id,
    Name,
    DownloaderType,
    Host,
    Port,
    Username,
    Password,
    Available,
    CreatedAt,
    UpdatedAt,
}

#[derive(Iden)]
enum ScheduledTasks {
    Table,
    Id,
    Name,
    TaskType,
    CronExpr,
    Enabled,
    SiteId,
    Config,
    LastRun,
    NextRun,
    CreatedAt,
    UpdatedAt,
}

#[derive(Iden)]
enum MonkeyTokens {
    Table,
    Id,
    Token,
    Name,
    Enabled,
    CreatedAt,
}

use sea_orm_migration::prelude::*;
use sea_orm::DbErr;

pub async fn run(db: &sea_orm::DatabaseConnection) -> Result<(), DbErr> {
    let schema_manager = SchemaManager::new(db);
    
    // Run migrations
    let migration = Migration;
    migration.up(&schema_manager).await?;
    
    Ok(())
}
