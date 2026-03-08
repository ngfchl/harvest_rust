use actix_web::{web, HttpRequest, HttpResponse};
use actix_ws::{Message, Session};

/// WebSocket route for real-time updates
pub async fn ws_route(
    req: HttpRequest,
    body: web::Payload,
) -> Result<HttpResponse, actix_web::Error> {
    let mut session = Session::new(req, body)?;

    // Send welcome message
    session.text("{\"type\":\"connected\",\"message\":\"WebSocket connected\"}").await?;

    // Handle incoming messages
    while let Some(msg_result) = session.recv().await {
        match msg_result {
            Ok(msg) => {
                match msg {
                    Message::Text(text) => {
                        // Echo back for now
                        // TODO: Handle different message types
                        session.text(format!("Received: {}", text)).await?;
                    }
                    Message::Binary(bytes) => {
                        // Handle binary messages
                    }
                    Message::Close(reason) => {
                        // Close the connection
                        break;
                    }
                    _ => {}
                }
            }
            Err(e) => {
                tracing::error!("WebSocket error: {}", e);
                break;
            }
        }
    }

    Ok(HttpResponse::Ok().finish())
}

/// WebSocket message types
#[derive(Debug, serde::Deserialize)]
#[serde(tag = "type")]
enum WsMessage {
    #[serde(rename = "subscribe")]
    Subscribe { channel: String },
    #[serde(rename = "unsubscribe")]
    Unsubscribe { channel: String },
    #[serde(rename = "ping")]
    Ping,
}

/// WebSocket response types
#[derive(Debug, serde::Serialize)]
#[serde(tag = "type")]
enum WsResponse {
    #[serde(rename = "pong")]
    Pong,
    #[serde(rename = "subscribed")]
    Subscribed { channel: String },
    #[serde(rename = "unsubscribed")]
    Unsubscribed { channel: String },
    #[serde(rename = "notification")]
    Notification { message: String },
    #[serde(rename = "task_update")]
    TaskUpdate { task_id: i32, status: String },
}
