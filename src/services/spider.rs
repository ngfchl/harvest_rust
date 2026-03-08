use async_trait::async_trait;
use reqwest::Client;
use scraper::{Html, Selector};

use crate::models::torrent::{SiteStatus, SignInResult, TorrentInfo};

/// Spider trait for site-specific implementations
#[async_trait]
pub trait Spider: Send + Sync {
    /// Get site name
    fn name(&self) -> &str;
    
    /// Sign in to the site
    async fn sign_in(&self, cookie: &str, user_agent: &str) -> Result<SignInResult, SpiderError>;
    
    /// Get user info/stats
    async fn get_user_info(&self, cookie: &str, user_agent: &str) -> Result<SiteStatus, SpiderError>;
    
    /// Search torrents
    async fn search(&self, cookie: &str, user_agent: &str, keyword: &str) -> Result<Vec<TorrentInfo>, SpiderError>;
    
    /// Get free torrents
    async fn get_free_torrents(&self, cookie: &str, user_agent: &str) -> Result<Vec<TorrentInfo>, SpiderError>;
}

#[derive(Debug, thiserror::Error)]
pub enum SpiderError {
    #[error("Network error: {0}")]
    Network(#[from] reqwest::Error),
    
    #[error("Parse error: {0}")]
    Parse(String),
    
    #[error("Authentication failed: {0}")]
    Auth(String),
    
    #[error("Rate limited")]
    RateLimited,
    
    #[error("Unknown error: {0}")]
    Unknown(String),
}

/// Base spider implementation with common utilities
pub struct BaseSpider {
    pub name: String,
    pub base_url: String,
    pub client: Client,
}

impl BaseSpider {
    pub fn new(name: &str, base_url: &str) -> Self {
        Self {
            name: name.to_string(),
            base_url: base_url.to_string(),
            client: Client::builder()
                .user_agent("Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36")
                .build()
                .unwrap(),
        }
    }

    pub fn build_url(&self, path: &str) -> String {
        format!("{}{}", self.base_url.trim_end_matches('/'), path)
    }

    pub fn parse_html(&self, html: &str) -> Html {
        Html::parse_document(html)
    }

    pub fn select<'a>(&self, html: &'a Html, selector: &str) -> scraper::Select<'a, 'a, scraper::ElementRef> {
        let selector = Selector::parse(selector).unwrap();
        html.select(&selector)
    }
}

/// Spider implementation (placeholder)
pub struct Spider {
    base: BaseSpider,
}

impl Spider {
    pub fn new(name: &str, base_url: &str) -> Self {
        Self {
            base: BaseSpider::new(name, base_url),
        }
    }
}

#[async_trait]
impl crate::services::Spider for Spider {
    fn name(&self) -> &str {
        &self.base.name
    }

    async fn sign_in(&self, cookie: &str, user_agent: &str) -> Result<SignInResult, SpiderError> {
        // TODO: Implement site-specific sign-in logic
        Ok(SignInResult {
            success: true,
            message: "Sign-in successful".to_string(),
            bonus: None,
        })
    }

    async fn get_user_info(&self, cookie: &str, user_agent: &str) -> Result<SiteStatus, SpiderError> {
        // TODO: Implement site-specific user info fetching
        Ok(SiteStatus {
            upload: 0,
            download: 0,
            ratio: 0.0,
            bonus: None,
            seed_size: None,
            seeding: None,
            leeching: None,
            invitates: None,
            points: None,
        })
    }

    async fn search(&self, cookie: &str, user_agent: &str, keyword: &str) -> Result<Vec<TorrentInfo>, SpiderError> {
        // TODO: Implement site-specific search
        Ok(vec![])
    }

    async fn get_free_torrents(&self, cookie: &str, user_agent: &str) -> Result<Vec<TorrentInfo>, SpiderError> {
        // TODO: Implement site-specific free torrent fetching
        Ok(vec![])
    }
}
