use serde::{Deserialize, Serialize};

/// Standard API response wrapper
#[derive(Debug, Serialize, Deserialize)]
pub struct ApiResponse<T> {
    pub code: i32,
    pub msg: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub data: Option<T>,
}

impl<T> ApiResponse<T> {
    pub fn success(data: T) -> Self {
        Self {
            code: 0,
            msg: "success".to_string(),
            data: Some(data),
        }
    }

    pub fn success_msg(msg: &str) -> Self 
    where 
        T: Default 
    {
        Self {
            code: 0,
            msg: msg.to_string(),
            data: Some(T::default()),
        }
    }

    pub fn error(code: i32, msg: &str) -> Self 
    where 
        T: Default 
    {
        Self {
            code,
            msg: msg.to_string(),
            data: None,
        }
    }
}

impl ApiResponse<()> {
    pub fn ok(msg: &str) -> Self {
        Self {
            code: 0,
            msg: msg.to_string(),
            data: Some(()),
        }
    }

    pub fn err(code: i32, msg: &str) -> Self {
        Self {
            code,
            msg: msg.to_string(),
            data: None,
        }
    }
}

#[derive(Debug, Serialize, Deserialize)]
pub struct ErrorDetail {
    pub field: Option<String>,
    pub message: String,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct PaginatedResponse<T> {
    pub items: Vec<T>,
    pub total: i64,
    pub page: i32,
    pub page_size: i32,
}

impl<T> PaginatedResponse<T> {
    pub fn new(items: Vec<T>, total: i64, page: i32, page_size: i32) -> Self {
        Self {
            items,
            total,
            page,
            page_size,
        }
    }
}
