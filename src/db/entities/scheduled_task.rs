use chrono::{DateTime, Utc};
use sea_orm::entity::prelude::*;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, PartialEq, DeriveEntityModel, Serialize, Deserialize)]
#[sea_orm(table_name = "scheduled_tasks")]
pub struct Model {
    #[sea_orm(primary_key)]
    pub id: i32,
    pub name: String,
    pub task_type: String,
    pub cron_expr: Option<String>,
    pub enabled: bool,
    pub site_id: Option<i32>,
    pub config: Option<Json>,
    pub last_run: Option<DateTime<Utc>>,
    pub next_run: Option<DateTime<Utc>>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Copy, Clone, Debug, EnumIter, DeriveRelation)]
pub enum Relation {}

impl ActiveModelBehavior for ActiveModel {}

/// Task types
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum TaskType {
    SignIn,
    GetInfo,
    BrushFree,
    BrushRss,
    HrDiscern,
    SearchTorrents,
}

impl From<&str> for TaskType {
    fn from(s: &str) -> Self {
        match s.to_lowercase().as_str() {
            "sign_in" | "signin" => TaskType::SignIn,
            "get_info" | "getinfo" => TaskType::GetInfo,
            "brush_free" | "brushfree" => TaskType::BrushFree,
            "brush_rss" | "brushrss" => TaskType::BrushRss,
            "hr_discern" | "hrdiscern" => TaskType::HrDiscern,
            "search_torrents" | "searchtorrents" => TaskType::SearchTorrents,
            _ => TaskType::SignIn,
        }
    }
}

/// DTO for creating a scheduled task
#[derive(Debug, Deserialize)]
pub struct CreateScheduledTask {
    pub name: String,
    pub task_type: String,
    pub cron_expr: Option<String>,
    pub enabled: Option<bool>,
    pub site_id: Option<i32>,
    pub config: Option<Json>,
}
