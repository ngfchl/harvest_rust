pub mod response;
pub mod torrent;

pub use response::{ApiResponse, ErrorDetail};
pub use torrent::{TorrentInfo, SearchRequest, SearchResult};
