use feed_rs::parser;
use chrono::{DateTime, Utc};

use crate::models::torrent::RssItem;

pub struct RssParser;

impl RssParser {
    /// Parse RSS feed from URL
    pub async fn parse_from_url(url: &str) -> Result<Vec<RssItem>, RssError> {
        let client = reqwest::Client::new();
        let response = client.get(url)
            .header("User-Agent", "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36")
            .send()
            .await?;

        let content = response.text().await?;
        Self::parse(&content)
    }

    /// Parse RSS feed from content
    pub fn parse(content: &str) -> Result<Vec<RssItem>, RssError> {
        let feed = parser::parse(content.as_bytes())?;

        let items: Vec<RssItem> = feed.entries.into_iter().map(|entry| {
            RssItem {
                title: entry.title.map(|t| t.content).unwrap_or_default(),
                link: entry.links.first().map(|l| l.href.clone()).unwrap_or_default(),
                torrent_url: entry.enclosures.first().map(|e| e.url.clone()),
                size: entry.enclosures.first().and_then(|e| e.length),
                publish_date: entry.published.map(|d| d.to_rfc3339()),
                description: entry.summary.map(|s| s.content),
            }
        }).collect();

        Ok(items)
    }

    /// Extract torrent info from RSS item
    pub fn extract_torrent_url(item: &RssItem) -> Option<String> {
        if let Some(url) = &item.torrent_url {
            return Some(url.clone());
        }
        
        // Check if link ends with .torrent
        if item.link.ends_with(".torrent") {
            return Some(item.link.clone());
        }

        None
    }
}

#[derive(Debug, thiserror::Error)]
pub enum RssError {
    #[error("Parse error: {0}")]
    Parse(#[from] feed_rs::model::ParseErrorKind),

    #[error("Network error: {0}")]
    Network(#[from] reqwest::Error),
}
