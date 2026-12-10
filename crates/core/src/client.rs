use reqwest::{Client, Response, header::CONTENT_TYPE};
use serde::de::DeserializeOwned;
use serde_json::Value;
use thiserror::Error;

#[derive(Error, Debug)]
pub enum WebDriverError {
    #[error("Request failed: {0}")]
    Request(#[from] reqwest::Error),

    #[error("Invalid URL: {0}")]
    InvalidUrl(String),

    #[error("JSON serialization/deserialization error: {0}")]
    Json(#[from] serde_json::Error),

    #[error("No such element: {0}")]
    NoSuchElement(String),

    #[error("Invalid selector: {0}")]
    InvalidSelector(String),

    #[error("Invalid argument: {0}")]
    InvalidArgument(String),

    #[error("Stale element reference: {0}")]
    StaleElementReference(String),

    #[error("Session not created: {0}")]
    SessionNotCreated(String),

    #[error("Timeout: {0}")]
    Timeout(String),

    #[error("WebDriver error: {0}")]
    WebDriver(String),
}

/// Translate a W3C WebDriver error response body into a domain error.
///
/// The W3C spec describes errors as `{"value": {"error": "<code>", "message": "...", "stacktrace": [...]}}`.
/// Known codes are mapped to dedicated variants; unknown ones fall back to [`WebDriverError::WebDriver`].
fn map_w3c_error(body: &Value) -> WebDriverError {
    let value = &body["value"];
    let code = value["error"].as_str().unwrap_or("unknown error");
    let message = value["message"].as_str().unwrap_or("").to_string();
    match code {
        "no such element" => WebDriverError::NoSuchElement(message),
        "invalid selector" => WebDriverError::InvalidSelector(message),
        "invalid argument" => WebDriverError::InvalidArgument(message),
        "stale element reference" => WebDriverError::StaleElementReference(message),
        "session not created" => WebDriverError::SessionNotCreated(message),
        "timeout" | "script timeout" => WebDriverError::Timeout(message),
        _ => WebDriverError::WebDriver(body.to_string()),
    }
}

pub type WebDriverResult<T> = Result<T, WebDriverError>;

#[derive(Clone, Debug)]
pub struct WebDriverHttpClient {
    client: Client,
    base_url: String,
}

impl WebDriverHttpClient {
    pub fn new(base_url: &str) -> Self {
        Self {
            client: Client::new(),
            base_url: base_url.to_string(),
        }
    }

    /// Join the base URL and an endpoint, tolerating slashes on either side
    /// (e.g. a base URL normalized to `http://host:port/`).
    fn join_url(&self, endpoint: &str) -> String {
        format!(
            "{}/{}",
            self.base_url.trim_end_matches('/'),
            endpoint.trim_start_matches('/')
        )
    }

    pub async fn post<T: DeserializeOwned>(
        &self,
        endpoint: &str,
        body: &Value,
    ) -> WebDriverResult<T> {
        let url = self.join_url(endpoint);
        let response = self
            .client
            .post(&url)
            .header(CONTENT_TYPE, "application/json")
            .json(body)
            .send()
            .await?;
        self.handle_response(response).await
    }

    pub async fn get<T: DeserializeOwned>(&self, endpoint: &str) -> WebDriverResult<T> {
        let url = self.join_url(endpoint);
        let response = self.client.get(&url).send().await?;
        self.handle_response(response).await
    }

    pub async fn delete<T: DeserializeOwned>(&self, endpoint: &str) -> WebDriverResult<T> {
        let url = self.join_url(endpoint);
        let response = self.client.delete(&url).send().await?;
        self.handle_response(response).await
    }

    async fn handle_response<T: DeserializeOwned>(&self, response: Response) -> WebDriverResult<T> {
        if response.status().is_success() {
            let body = response.json::<T>().await?;
            Ok(body)
        } else {
            let error_body: Value = response.json().await?;
            Err(map_w3c_error(&error_body))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn maps_no_such_element() {
        let body = json!({
            "value": {
                "error": "no such element",
                "message": "no such element: Unable to locate element",
                "stacktrace": []
            }
        });
        assert!(matches!(
            map_w3c_error(&body),
            WebDriverError::NoSuchElement(_)
        ));
    }

    #[test]
    fn maps_session_not_created() {
        let body = json!({
            "value": {
                "error": "session not created",
                "message": "chrome not found"
            }
        });
        match map_w3c_error(&body) {
            WebDriverError::SessionNotCreated(msg) => assert_eq!(msg, "chrome not found"),
            other => panic!("expected SessionNotCreated, got {other:?}"),
        }
    }

    #[test]
    fn maps_invalid_selector_and_argument() {
        let body = json!({"value": {"error": "invalid selector", "message": "bad selector"}});
        assert!(matches!(
            map_w3c_error(&body),
            WebDriverError::InvalidSelector(_)
        ));
        let body = json!({"value": {"error": "invalid argument", "message": "bad arg"}});
        assert!(matches!(
            map_w3c_error(&body),
            WebDriverError::InvalidArgument(_)
        ));
    }

    #[test]
    fn maps_stale_element_and_timeouts() {
        let body = json!({"value": {"error": "stale element reference", "message": "stale"}});
        assert!(matches!(
            map_w3c_error(&body),
            WebDriverError::StaleElementReference(_)
        ));
        let body = json!({"value": {"error": "timeout", "message": "timed out"}});
        assert!(matches!(map_w3c_error(&body), WebDriverError::Timeout(_)));
        let body = json!({"value": {"error": "script timeout", "message": "timed out"}});
        assert!(matches!(map_w3c_error(&body), WebDriverError::Timeout(_)));
    }

    #[test]
    fn unknown_codes_fall_back_to_webdriver_error() {
        let body = json!({"value": {"error": "unsupported operation", "message": "nope"}});
        match map_w3c_error(&body) {
            WebDriverError::WebDriver(raw) => assert!(raw.contains("unsupported operation")),
            other => panic!("expected WebDriver fallback, got {other:?}"),
        }
    }
}
