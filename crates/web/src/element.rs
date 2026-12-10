use rustenium_core::client::WebDriverResult;
use rustenium_core::session::WebDriverSession;

/// Element locator strategy, as defined by the W3C WebDriver spec.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum By {
    /// CSS selector, e.g. `div.content > p`
    CssSelector,
    /// XPath expression, e.g. `//h1[@id='title']`
    XPath,
    /// Element `id` attribute
    Id,
    /// Element `name` attribute
    Name,
    /// Element tag name, e.g. `a`
    TagName,
    /// Element `class` attribute
    ClassName,
    /// Exact visible link text
    LinkText,
    /// Partial visible link text
    PartialLinkText,
}

impl By {
    /// Translate this locator strategy and value into the W3C `using`/`value`
    /// pair sent to the driver.
    ///
    /// W3C WebDriver only standardizes `css selector` and `xpath`, so the
    /// convenience strategies are translated into equivalent CSS/XPath
    /// expressions (the same way Selenium does it client-side).
    pub fn to_locator(&self, value: &str) -> (&'static str, String) {
        match self {
            By::CssSelector => ("css selector", value.to_string()),
            By::XPath => ("xpath", value.to_string()),
            By::Id => ("css selector", format!("[id=\"{}\"]", css_escape(value))),
            By::Name => ("css selector", format!("[name=\"{}\"]", css_escape(value))),
            By::ClassName => ("css selector", format!(".{}", value)),
            By::TagName => ("css selector", value.to_string()),
            By::LinkText => (
                "xpath",
                format!("//a[normalize-space(text())={}]", xpath_literal(value)),
            ),
            By::PartialLinkText => (
                "xpath",
                format!(
                    "//a[contains(normalize-space(text()), {})]",
                    xpath_literal(value)
                ),
            ),
        }
    }
}

/// Escape a value for use inside a CSS attribute-selector string.
fn css_escape(value: &str) -> String {
    value.replace('\\', "\\\\").replace('"', "\\\"")
}

/// Wrap a value in an XPath string literal. XPath strings have no escape
/// sequences, so the delimiter is chosen to avoid a quote character contained
/// in the value (a value containing both quote types is not supported).
fn xpath_literal(value: &str) -> String {
    let quote = if value.contains('"') { '\'' } else { '"' };
    format!("{quote}{value}{quote}")
}

#[derive(Clone)]
pub struct WebElement {
    pub element_id: String,
    pub session: WebDriverSession,
}

impl WebElement {
    /// Send keys to the element
    pub async fn send_keys(&self, keys: &str) -> WebDriverResult<()> {
        let endpoint = format!(
            "/session/{}/element/{}/value",
            self.session.session_id, self.element_id
        );
        self.session
            .client
            .post::<serde_json::Value>(&endpoint, &serde_json::json!({ "text": keys }))
            .await?;
        Ok(())
    }

    /// Click the element
    pub async fn click(&self) -> WebDriverResult<()> {
        let endpoint = format!(
            "/session/{}/element/{}/click",
            self.session.session_id, self.element_id
        );
        self.session
            .client
            .post::<serde_json::Value>(&endpoint, &serde_json::json!({}))
            .await?;
        Ok(())
    }

    /// Get the text content of the element
    pub async fn text(&self) -> WebDriverResult<String> {
        let endpoint = format!(
            "/session/{}/element/{}/text",
            self.session.session_id, self.element_id
        );
        let response: serde_json::Value = self.session.client.get(&endpoint).await?;
        Ok(response["value"].as_str().unwrap_or("").to_string())
    }

    /// Get an attribute of the element
    pub async fn attribute(&self, name: &str) -> WebDriverResult<String> {
        let endpoint = format!(
            "/session/{}/element/{}/attribute/{}",
            self.session.session_id, self.element_id, name
        );
        let response: serde_json::Value = self.session.client.get(&endpoint).await?;
        Ok(response["value"].as_str().unwrap_or("").to_string())
    }

    /// Check if the element is displayed
    pub async fn is_displayed(&self) -> WebDriverResult<bool> {
        let endpoint = format!(
            "/session/{}/element/{}/displayed",
            self.session.session_id, self.element_id
        );
        let response: serde_json::Value = self.session.client.get(&endpoint).await?;
        Ok(response["value"].as_bool().unwrap_or(false))
    }

    /// Check if the element is enabled
    pub async fn is_enabled(&self) -> WebDriverResult<bool> {
        let endpoint = format!(
            "/session/{}/element/{}/enabled",
            self.session.session_id, self.element_id
        );
        let response: serde_json::Value = self.session.client.get(&endpoint).await?;
        Ok(response["value"].as_bool().unwrap_or(false))
    }

    /// Check if the element is selected
    pub async fn is_selected(&self) -> WebDriverResult<bool> {
        let endpoint = format!(
            "/session/{}/element/{}/selected",
            self.session.session_id, self.element_id
        );
        let response: serde_json::Value = self.session.client.get(&endpoint).await?;
        Ok(response["value"].as_bool().unwrap_or(false))
    }

    /// Get the rect (position and size) of the element
    pub async fn rect(&self) -> WebDriverResult<ElementRect> {
        let endpoint = format!(
            "/session/{}/element/{}/rect",
            self.session.session_id, self.element_id
        );
        let response: serde_json::Value = self.session.client.get(&endpoint).await?;
        Ok(ElementRect::from_response(&response["value"]))
    }

    /// Get the tag name of the element
    pub async fn tag_name(&self) -> WebDriverResult<String> {
        let endpoint = format!(
            "/session/{}/element/{}/name",
            self.session.session_id, self.element_id
        );
        let response: serde_json::Value = self.session.client.get(&endpoint).await?;
        Ok(response["value"].as_str().unwrap_or("").to_string())
    }
}

/// Represents the rect (position and size) of an element
#[derive(Debug, Clone)]
pub struct ElementRect {
    /// X coordinate of the element
    pub x: f64,
    /// Y coordinate of the element
    pub y: f64,
    /// Width of the element
    pub width: f64,
    /// Height of the element
    pub height: f64,
}

impl ElementRect {
    fn from_response(value: &serde_json::Value) -> Self {
        Self {
            x: value["x"].as_f64().unwrap_or(0.0),
            y: value["y"].as_f64().unwrap_or(0.0),
            width: value["width"].as_f64().unwrap_or(0.0),
            height: value["height"].as_f64().unwrap_or(0.0),
        }
    }

    /// Check if the element is visible (has positive dimensions and is on screen)
    pub fn is_visible(&self) -> bool {
        self.width > 0.0 && self.height > 0.0 && self.x >= 0.0 && self.y >= 0.0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn by_to_locator_uses_w3c_strategies() {
        assert_eq!(
            By::CssSelector.to_locator("h1"),
            ("css selector", "h1".to_string())
        );
        assert_eq!(By::XPath.to_locator("//h1"), ("xpath", "//h1".to_string()));
        assert_eq!(
            By::Id.to_locator("title"),
            ("css selector", "[id=\"title\"]".to_string())
        );
        assert_eq!(
            By::Name.to_locator("q"),
            ("css selector", "[name=\"q\"]".to_string())
        );
        assert_eq!(
            By::ClassName.to_locator("btn"),
            ("css selector", ".btn".to_string())
        );
        assert_eq!(
            By::TagName.to_locator("a"),
            ("css selector", "a".to_string())
        );
        assert_eq!(
            By::LinkText.to_locator("Go"),
            ("xpath", "//a[normalize-space(text())=\"Go\"]".to_string())
        );
        assert_eq!(
            By::PartialLinkText.to_locator("Go"),
            (
                "xpath",
                "//a[contains(normalize-space(text()), \"Go\")]".to_string()
            )
        );
    }
}
