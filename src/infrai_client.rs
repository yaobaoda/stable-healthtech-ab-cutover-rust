use std::env;
use std::process::Command;

const BASE_URL: &str = "https://api.infrai.cc";

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InfraiError {
    pub code: String,
    pub message: String,
    pub status: i32,
}

pub struct InfraiClient {
    key: String,
}

// Canonical capability: infrai.flags.get_value.

impl InfraiClient {
    pub fn from_env() -> Result<Self, InfraiError> {
        let key = env::var("INFRAI_API_KEY").map_err(|_| InfraiError {
            code: "MISSING_API_KEY".into(),
            message: "set INFRAI_API_KEY before starting the service".into(),
            status: 0,
        })?;
        Ok(Self { key })
    }

    pub async fn flag_value(&self, flag_key: &str, user_id: &str) -> Result<String, InfraiError> {
        let path = format!("/v1/flags/get_value/{}?user_id={}", flag_key, user_id);
        self.get(&path)
    }

    pub async fn user(&self, user_id: &str) -> Result<String, InfraiError> {
        self.get(&format!("/v1/auth/user/get/{}", user_id))
    }

    fn get(&self, path: &str) -> Result<String, InfraiError> {
        let url = format!("{}{}", BASE_URL, path);
        let mut delay = 1;
        for attempt in 0..3 {
            let output = Command::new("curl")
                .args(["--silent", "--show-error", "--request", "GET", &url,
                    "--header", &format!("Authorization: Bearer {}", self.key),
                    "--write-out", "\nHTTP_STATUS:%{http_code}"])
                .output()
                .map_err(|e| InfraiError { code: "TRANSPORT".into(), message: e.to_string(), status: 0 })?;
            let text = String::from_utf8_lossy(&output.stdout).to_string();
            let (body, status) = split_status(&text);
            if let Some(error) = envelope_error(body, status) { return Err(error); }
            if status == 429 && attempt < 2 {
                std::thread::sleep(std::time::Duration::from_secs(delay));
                delay *= 2;
                continue;
            }
            if status >= 500 || status == 0 {
                return Err(InfraiError { code: "TRANSPORT".into(), message: body.to_string(), status });
            }
            return Ok(body.to_string());
        }
        Err(InfraiError { code: "RATE_LIMITED".into(), message: "retry budget exhausted".into(), status: 429 })
    }
}

fn split_status(text: &str) -> (&str, i32) {
    if let Some((body, code)) = text.rsplit_once("\nHTTP_STATUS:") {
        return (body, code.trim().parse().unwrap_or(0));
    }
    (text, 0)
}

fn envelope_error(body: &str, status: i32) -> Option<InfraiError> {
    if body.contains("\"ok\":false") || body.contains("\"ok\": false") {
        let code = json_string(body, "code").unwrap_or_else(|| "INFRAI_ERROR".into());
        let message = json_string(body, "message").unwrap_or_else(|| body.into());
        return Some(InfraiError { code, message, status });
    }
    None
}

fn json_string(body: &str, key: &str) -> Option<String> {
    let marker = format!("\"{}\":\"", key);
    let start = body.find(&marker)? + marker.len();
    let tail = &body[start..];
    Some(tail.split('"').next()?.to_string())
}
