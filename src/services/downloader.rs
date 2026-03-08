use async_trait::async_trait;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TorrentAddOptions {
    pub save_path: Option<String>,
    pub category: Option<String>,
    pub tags: Option<Vec<String>>,
    pub is_skip_checking: Option<bool>,
    pub is_sequential_download: Option<bool>,
    pub upload_limit: Option<i64>,
    pub download_limit: Option<i64>,
    pub ratio_limit: Option<f64>,
    pub seeding_time_limit: Option<i64>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TorrentInfo {
    pub hash: String,
    pub name: String,
    pub size: i64,
    pub progress: f64,
    pub dlspeed: i64,
    pub upspeed: i64,
    pub priority: i32,
    pub num_seeds: i32,
    pub num_leechs: i32,
    pub ratio: f64,
    pub eta: i64,
    pub state: String,
    pub save_path: String,
    pub added_on: i64,
    pub completion_on: Option<i64>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TransferInfo {
    pub dl_info_speed: i64,
    pub dl_info_data: i64,
    pub up_info_speed: i64,
    pub up_info_data: i64,
    pub dl_rate_limit: i64,
    pub up_rate_limit: i64,
    pub dht_nodes: i64,
    pub connection_status: String,
}

#[async_trait]
pub trait DownloaderClient: Send + Sync {
    /// Get API version
    async fn get_version(&self) -> Result<String, DownloaderError>;
    
    /// Add torrent from URL
    async fn add_torrent_url(&self, url: &str, options: Option<TorrentAddOptions>) -> Result<String, DownloaderError>;
    
    /// Add torrent from file content
    async fn add_torrent_file(&self, data: &[u8], options: Option<TorrentAddOptions>) -> Result<String, DownloaderError>;
    
    /// Get torrent list
    async fn get_torrents(&self) -> Result<Vec<TorrentInfo>, DownloaderError>;
    
    /// Get torrent info
    async fn get_torrent(&self, hash: &str) -> Result<Option<TorrentInfo>, DownloaderError>;
    
    /// Delete torrent
    async fn delete_torrent(&self, hash: &str, delete_files: bool) -> Result<(), DownloaderError>;
    
    /// Pause torrent
    async fn pause_torrent(&self, hash: &str) -> Result<(), DownloaderError>;
    
    /// Resume torrent
    async fn resume_torrent(&self, hash: &str) -> Result<(), DownloaderError>;
    
    /// Get transfer info
    async fn get_transfer_info(&self) -> Result<TransferInfo, DownloaderError>;
}

#[derive(Debug, thiserror::Error)]
pub enum DownloaderError {
    #[error("Network error: {0}")]
    Network(#[from] reqwest::Error),
    
    #[error("Authentication failed")]
    AuthFailed,
    
    #[error("Torrent not found: {0}")]
    NotFound(String),
    
    #[error("Invalid response: {0}")]
    InvalidResponse(String),
    
    #[error("Unknown error: {0}")]
    Unknown(String),
}

/// qBittorrent client implementation
pub struct QbittorrentClient {
    client: reqwest::Client,
    url: String,
    username: String,
    password: String,
}

impl QbittorrentClient {
    pub fn new(url: &str, username: &str, password: &str) -> Self {
        Self {
            client: reqwest::Client::new(),
            url: url.trim_end_matches('/').to_string(),
            username: username.to_string(),
            password: password.to_string(),
        }
    }

    async fn login(&self) -> Result<String, DownloaderError> {
        let response = self.client
            .post(format!("{}/api/v2/auth/login", self.url))
            .form(&[
                ("username", self.username.as_str()),
                ("password", self.password.as_str()),
            ])
            .send()
            .await?;

        let sid = response.cookies()
            .find(|c| c.name() == "SID")
            .map(|c| c.value().to_string());

        sid.ok_or(DownloaderError::AuthFailed)
    }
}

#[async_trait]
impl DownloaderClient for QbittorrentClient {
    async fn get_version(&self) -> Result<String, DownloaderError> {
        let sid = self.login().await?;
        let response = self.client
            .get(format!("{}/api/v2/app/version", self.url))
            .header("Cookie", format!("SID={}", sid))
            .send()
            .await?;

        response.text().await.map_err(Into::into)
    }

    async fn add_torrent_url(&self, url: &str, options: Option<TorrentAddOptions>) -> Result<String, DownloaderError> {
        let sid = self.login().await?;
        let mut form = vec![("urls", url.to_string())];
        
        if let Some(opts) = options {
            if let Some(save_path) = opts.save_path {
                form.push(("savepath", save_path));
            }
            if let Some(category) = opts.category {
                form.push(("category", category));
            }
            if let Some(tags) = opts.tags {
                form.push(("tags", tags.join(",")));
            }
        }

        let response = self.client
            .post(format!("{}/api/v2/torrents/add", self.url))
            .header("Cookie", format!("SID={}", sid))
            .form(&form)
            .send()
            .await?;

        if response.status().is_success() {
            Ok("Torrent added".to_string())
        } else {
            Err(DownloaderError::Unknown(format!("Failed to add torrent: {}", response.status())))
        }
    }

    async fn add_torrent_file(&self, data: &[u8], options: Option<TorrentAddOptions>) -> Result<String, DownloaderError> {
        // TODO: Implement file upload
        Err(DownloaderError::Unknown("Not implemented".to_string()))
    }

    async fn get_torrents(&self) -> Result<Vec<TorrentInfo>, DownloaderError> {
        let sid = self.login().await?;
        let response = self.client
            .get(format!("{}/api/v2/torrents/info", self.url))
            .header("Cookie", format!("SID={}", sid))
            .send()
            .await?;

        response.json().await.map_err(Into::into)
    }

    async fn get_torrent(&self, hash: &str) -> Result<Option<TorrentInfo>, DownloaderError> {
        let sid = self.login().await?;
        let response = self.client
            .get(format!("{}/api/v2/torrents/info?hashes={}", self.url, hash))
            .header("Cookie", format!("SID={}", sid))
            .send()
            .await?;

        let torrents: Vec<TorrentInfo> = response.json().await?;
        Ok(torrents.into_iter().next())
    }

    async fn delete_torrent(&self, hash: &str, delete_files: bool) -> Result<(), DownloaderError> {
        let sid = self.login().await?;
        let response = self.client
            .post(format!("{}/api/v2/torrents/delete", self.url))
            .header("Cookie", format!("SID={}", sid))
            .form(&[
                ("hashes", hash),
                ("deleteFiles", &delete_files.to_string()),
            ])
            .send()
            .await?;

        if response.status().is_success() {
            Ok(())
        } else {
            Err(DownloaderError::Unknown(format!("Failed to delete torrent")))
        }
    }

    async fn pause_torrent(&self, hash: &str) -> Result<(), DownloaderError> {
        let sid = self.login().await?;
        let response = self.client
            .post(format!("{}/api/v2/torrents/pause", self.url))
            .header("Cookie", format!("SID={}", sid))
            .form(&[("hashes", hash)])
            .send()
            .await?;

        if response.status().is_success() {
            Ok(())
        } else {
            Err(DownloaderError::Unknown("Failed to pause torrent".to_string()))
        }
    }

    async fn resume_torrent(&self, hash: &str) -> Result<(), DownloaderError> {
        let sid = self.login().await?;
        let response = self.client
            .post(format!("{}/api/v2/torrents/resume", self.url))
            .header("Cookie", format!("SID={}", sid))
            .form(&[("hashes", hash)])
            .send()
            .await?;

        if response.status().is_success() {
            Ok(())
        } else {
            Err(DownloaderError::Unknown("Failed to resume torrent".to_string()))
        }
    }

    async fn get_transfer_info(&self) -> Result<TransferInfo, DownloaderError> {
        let sid = self.login().await?;
        let response = self.client
            .get(format!("{}/api/v2/transfer/info", self.url))
            .header("Cookie", format!("SID={}", sid))
            .send()
            .await?;

        response.json().await.map_err(Into::into)
    }
}
