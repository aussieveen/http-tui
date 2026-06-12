use std::time::Instant;

use super::{event::AppEvent, sender::EventSender};

pub fn spawn_send(url: String, method: String, body: Option<String>, sender: EventSender) {
    tokio::spawn(async move {
        let start = Instant::now();
        let client = reqwest::Client::new();

        let req = match method.as_str() {
            "GET" => client.get(&url),
            "POST" => client.post(&url),
            "PUT" => client.put(&url),
            "PATCH" => client.patch(&url),
            "DELETE" => client.delete(&url),
            _ => client.get(&url),
        };

        let req = if let Some(b) = body {
            req.header("Content-Type", "application/json").body(b)
        } else {
            req
        };

        match req.send().await {
            Ok(resp) => {
                let status = resp.status().as_u16();
                let elapsed_ms = start.elapsed().as_millis() as u64;
                let body = resp.text().await.unwrap_or_default();
                sender.send(AppEvent::ResponseReceived {
                    status,
                    body,
                    elapsed_ms,
                });
            }
            Err(e) => {
                sender.send(AppEvent::HttpError(e.to_string()));
            }
        }
    });
}
