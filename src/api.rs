use std::time::Duration;

#[derive(Clone, Debug)]
pub struct ApiReply {
    pub message: String,
    pub server: String,
    pub timestamp: String,
}

pub async fn fetch(url: &str) -> Result<ApiReply, String> {
    let client = reqwest::Client::builder()
        .connect_timeout(Duration::from_secs(4))
        .timeout(Duration::from_secs(7))
        .build()
        .map_err(|error| format!("could not create HTTP client: {error}"))?;

    let response = client
        .get(url)
        .send()
        .await
        .map_err(|error| format!("request failed: {error}"))?;

    let status = response.status();
    let body = response
        .text()
        .await
        .map_err(|error| format!("could not read response: {error}"))?;

    if !status.is_success() {
        return Err(format!("server returned HTTP {status}: {}", short(&body, 180)));
    }

    let value: serde_json::Value =
        serde_json::from_str(&body).map_err(|error| format!("response was not valid JSON: {error}"))?;

    parse_reply(&value)
}

fn parse_reply(value: &serde_json::Value) -> Result<ApiReply, String> {
    let message = value
        .get("message")
        .and_then(serde_json::Value::as_str)
        .unwrap_or("JSON received, but there is no message field")
        .to_owned();

    let server = value
        .get("hostname")
        .or_else(|| value.get("server"))
        .and_then(serde_json::Value::as_str)
        .unwrap_or("unknown host")
        .to_owned();

    let timestamp = value
        .get("timestamp")
        .and_then(serde_json::Value::as_str)
        .unwrap_or("not supplied")
        .to_owned();

    Ok(ApiReply {
        message,
        server,
        timestamp,
    })
}

fn short(value: &str, max_chars: usize) -> String {
    let mut shortened: String = value.chars().take(max_chars).collect();
    if value.chars().count() > max_chars {
        shortened.push('…');
    }
    shortened
}

#[cfg(test)]
mod tests {
    use super::parse_reply;

    #[test]
    fn reads_the_local_api_payload() {
        let value = serde_json::json!({
            "message": "Hello from the LAN API",
            "hostname": "dev-machine",
            "timestamp": "2026-12-27T10:00:00Z"
        });

        let reply = parse_reply(&value).expect("valid response");
        assert_eq!(reply.message, "Hello from the LAN API");
        assert_eq!(reply.server, "dev-machine");
        assert_eq!(reply.timestamp, "2026-12-27T10:00:00Z");
    }

    #[test]
    fn accepts_a_json_response_without_optional_fields() {
        let value = serde_json::json!({ "message": "Hi" });
        let reply = parse_reply(&value).expect("valid response");
        assert_eq!(reply.message, "Hi");
        assert_eq!(reply.server, "unknown host");
    }
}
