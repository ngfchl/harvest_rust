use serde::{Deserialize, Serialize};

/// Torrent search request
#[derive(Debug, Deserialize)]
pub struct SearchRequest {
    pub key: String,
    pub max_count: Option<i32>,
    pub sites: Vec<i32>,
}

/// Torrent search result
#[derive(Debug, Serialize)]
pub struct SearchResult {
    pub torrents: Vec<TorrentInfo>,
    pub total: usize,
}

/// Torrent information
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TorrentInfo {
    pub title: String,
    pub torrent_id: Option<String>,
    pub download_url: Option<String>,
    pub info_hash: Option<String>,
    pub size: Option<i64>,
    pub seeders: Option<i32>,
    pub leechers: Option<i32>,
    pub downloads: Option<i32>,
    pub upload_time: Option<String>,
    pub free: Option<bool>,
    pub free_expire: Option<String>,
    pub hr: Option<bool>,
    pub tags: Option<Vec<String>>,
    pub category: Option<String>,
    pub site: Option<String>,
    pub site_id: Option<i32>,
}

/// RSS feed item
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RssItem {
    pub title: String,
    pub link: String,
    pub torrent_url: Option<String>,
    pub size: Option<i64>,
    pub publish_date: Option<String>,
    pub description: Option<String>,
}

/// Site status information
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SiteStatus {
    pub upload: i64,
    pub download: i64,
    pub ratio: f64,
    pub bonus: Option<f64>,
    pub seed_size: Option<i64>,
    pub seeding: Option<i32>,
    pub leeching: Option<i32>,
    pub invitates: Option<i32>,
    pub points: Option<f64>,
}

/// Sign-in result
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SignInResult {
    pub success: bool,
    pub message: String,
    pub bonus: Option<f64>,
}
