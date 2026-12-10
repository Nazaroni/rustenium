pub mod browser;
pub mod element;
pub mod launcher;
pub mod prelude;

pub use browser::{Browser, BrowserCapabilities, ChromeCapabilities, ChromeOptions};
pub use browser::{EdgeCapabilities, EdgeOptions};
pub use browser::{FirefoxCapabilities, FirefoxOptions};
pub use browser::{SafariCapabilities, SafariOptions};
pub use element::{By, WebElement};
pub use launcher::DriverLauncher;
use launcher::LauncherError;
use rustenium_core::client::{WebDriverError, WebDriverHttpClient, WebDriverResult};
use rustenium_core::session::WebDriverSession;
use std::process::Child;
use std::time::Duration;

/// Configuration for WebDriver instance
#[derive(Debug, Clone)]
pub struct WebDriverConfig {
    pub base_url: String,
    pub port: u16,
    pub headless: bool,
    /// Path to the driver binary (e.g. `chromedriver`). When set,
    /// [`WebDriver::new`] starts the driver if nothing is listening on
    /// [`Self::port`] yet; when `None`, an already-running driver is required.
    pub driver_path: Option<String>,
}

impl Default for WebDriverConfig {
    fn default() -> Self {
        Self {
            base_url: "http://localhost".to_string(),
            port: 9515,
            headless: true,
            driver_path: None,
        }
    }
}

impl WebDriverConfig {
    /// Create a new config with default settings
    pub fn new() -> Self {
        Self::default()
    }

    /// Set the base URL (including protocol)
    pub fn with_base_url(mut self, url: impl Into<String>) -> Self {
        self.base_url = url.into();
        self
    }

    /// Set the port for the WebDriver server
    pub fn with_port(mut self, port: u16) -> Self {
        self.port = port;
        self
    }

    /// Enable or disable headless mode
    pub fn with_headless(mut self, headless: bool) -> Self {
        self.headless = headless;
        self
    }

    /// Set the path to the driver binary to launch automatically
    pub fn with_driver_path(mut self, path: impl Into<String>) -> Self {
        self.driver_path = Some(path.into());
        self
    }
}

pub struct WebDriver {
    session: WebDriverSession,
    driver_process: Option<Child>,
}

impl WebDriver {
    /// Create a new WebDriver instance with the given config.
    ///
    /// If `config.driver_path` is set and nothing is listening on `config.port`,
    /// the driver binary is started automatically; otherwise an already-running
    /// driver is attached to. A driver started here is terminated on [`WebDriver::drop`].
    pub async fn new(config: &WebDriverConfig) -> WebDriverResult<Self> {
        let driver_process = ensure_driver(config)?;
        let session = Self::create_chrome_session(config).await;
        match session {
            Ok(session) => Ok(Self {
                session,
                driver_process,
            }),
            Err(err) => {
                // Don't leak a driver process we just started.
                if let Some(mut child) = driver_process {
                    let _ = child.kill();
                    let _ = child.wait();
                }
                Err(err)
            }
        }
    }

    async fn create_chrome_session(config: &WebDriverConfig) -> WebDriverResult<WebDriverSession> {
        let client = build_client(config)?;
        // Create capabilities, honoring the configured headless mode
        let mut chrome_caps = ChromeCapabilities::new();
        let mut args = vec!["--no-sandbox".to_string()];
        if config.headless {
            args.insert(0, "--headless=new".to_string());
        }
        chrome_caps.chrome_options.arguments = args;
        WebDriverSession::create(client, chrome_caps.to_value()).await
    }

    /// Create a new Chrome WebDriver instance with default settings
    pub async fn new_chrome() -> WebDriverResult<Self> {
        Self::new(&WebDriverConfig::default()).await
    }

    /// Create a new Chrome WebDriver instance with custom options
    pub async fn new_chrome_with_options(options: ChromeOptions) -> WebDriverResult<Self> {
        let config = WebDriverConfig::default();
        let client = build_client(&config)?;
        // Create capabilities with custom options and then set headless
        let mut chrome_caps = ChromeCapabilities::new().with_options(options);
        // Set headless args manually
        chrome_caps.chrome_options.arguments =
            vec!["--headless=new".to_string(), "--no-sandbox".to_string()];
        let session = WebDriverSession::create(client, chrome_caps.to_value()).await?;
        Ok(Self {
            session,
            driver_process: None,
        })
    }

    /// Create a new Firefox WebDriver instance
    pub async fn new_firefox() -> WebDriverResult<Self> {
        let config = WebDriverConfig::default();
        let client = build_client(&config)?;
        let capabilities = FirefoxCapabilities::new().headless();
        let session = WebDriverSession::create(client, capabilities.to_value()).await?;
        Ok(Self {
            session,
            driver_process: None,
        })
    }

    /// Navigate to a URL
    pub async fn goto(&self, url: &str) -> WebDriverResult<()> {
        let endpoint = format!("/session/{}/url", self.session.session_id);
        self.session
            .client
            .post::<serde_json::Value>(&endpoint, &serde_json::json!({ "url": url }))
            .await?;
        Ok(())
    }

    /// Get the current page title
    pub async fn title(&self) -> WebDriverResult<String> {
        let endpoint = format!("/session/{}/title", self.session.session_id);
        let response: serde_json::Value = self.session.client.get(&endpoint).await?;
        Ok(response["value"].as_str().unwrap_or("").to_string())
    }

    /// Go back to the previous page
    pub async fn back(&self) -> WebDriverResult<()> {
        let endpoint = format!("/session/{}/back", self.session.session_id);
        self.session
            .client
            .post::<serde_json::Value>(&endpoint, &serde_json::json!({}))
            .await?;
        Ok(())
    }

    /// Go forward to the next page
    pub async fn forward(&self) -> WebDriverResult<()> {
        let endpoint = format!("/session/{}/forward", self.session.session_id);
        self.session
            .client
            .post::<serde_json::Value>(&endpoint, &serde_json::json!({}))
            .await?;
        Ok(())
    }

    /// Refresh the current page
    pub async fn refresh(&self) -> WebDriverResult<()> {
        let endpoint = format!("/session/{}/refresh", self.session.session_id);
        self.session
            .client
            .post::<serde_json::Value>(&endpoint, &serde_json::json!({}))
            .await?;
        Ok(())
    }

    /// Find an element by CSS selector
    pub async fn find_element(&self, selector: &str) -> WebDriverResult<WebElement> {
        self.find_element_by(By::CssSelector, selector).await
    }

    /// Find an element using the given locator strategy
    pub async fn find_element_by(&self, by: By, value: &str) -> WebDriverResult<WebElement> {
        let (using, locator) = by.to_locator(value);
        let endpoint = format!("/session/{}/element", self.session.session_id);
        let params = serde_json::json!({ "using": using, "value": locator });
        let response: serde_json::Value = self.session.client.post(&endpoint, &params).await?;
        let element_id = response["value"]["element-6066-11e4-a52e-4f735466cecf"]
            .as_str()
            .unwrap_or("")
            .to_string();
        Ok(WebElement {
            element_id,
            session: self.session.clone(),
        })
    }

    /// Get all elements matching the CSS selector
    pub async fn find_elements(&self, selector: &str) -> WebDriverResult<Vec<WebElement>> {
        self.find_elements_by(By::CssSelector, selector).await
    }

    /// Get all elements matching the given locator strategy
    pub async fn find_elements_by(&self, by: By, value: &str) -> WebDriverResult<Vec<WebElement>> {
        let (using, locator) = by.to_locator(value);
        let endpoint = format!("/session/{}/elements", self.session.session_id);
        let params = serde_json::json!({ "using": using, "value": locator });
        let response: serde_json::Value = self.session.client.post(&endpoint, &params).await?;
        let elements: Vec<WebElement> = response["value"]
            .as_array()
            .map(|arr| {
                arr.iter()
                    .map(|e| {
                        let id = e["element-6066-11e4-a52e-4f735466cecf"]
                            .as_str()
                            .unwrap_or("")
                            .to_string();
                        WebElement {
                            element_id: id,
                            session: self.session.clone(),
                        }
                    })
                    .collect()
            })
            .unwrap_or_default();
        Ok(elements)
    }

    /// Quit the browser and end the session.
    ///
    /// A driver process started by [`WebDriver::new`] is terminated when the
    /// instance is dropped.
    pub async fn quit(self) -> WebDriverResult<()> {
        // Clone the session so `self` stays intact for `Drop`, which kills
        // any driver process we started.
        let session = self.session.clone();
        session.delete().await
    }

    /// Take a screenshot of the current page
    pub async fn screenshot(&self) -> WebDriverResult<String> {
        let endpoint = format!("/session/{}/screenshot", self.session.session_id);
        let response: serde_json::Value = self.session.client.get(&endpoint).await?;
        Ok(response["value"].as_str().unwrap_or("").to_string())
    }

    /// Get the session ID
    pub fn session_id(&self) -> &str {
        &self.session.session_id
    }

    /// Wait for an element to be present in the DOM
    pub async fn wait_for_element(
        &self,
        selector: &str,
        timeout: Duration,
    ) -> WebDriverResult<Option<WebElement>> {
        let start = std::time::Instant::now();

        loop {
            if start.elapsed() >= timeout {
                break;
            }
            match self.find_element(selector).await {
                Ok(element) => return Ok(Some(element)),
                Err(_) => {
                    // Continue waiting
                }
            }
        }

        Ok(None)
    }

    /// Wait for an element to be visible
    pub async fn wait_until_visible(
        &self,
        selector: &str,
        timeout: Duration,
    ) -> WebDriverResult<Option<WebElement>> {
        let start = std::time::Instant::now();

        loop {
            if start.elapsed() >= timeout {
                break;
            }
            if let Ok(element) = self.find_element(selector).await {
                // Check visibility by getting element rect and checking if it has positive dimensions
                let rect = element.rect().await.ok();
                if rect.as_ref().map(|r| r.is_visible()).unwrap_or(false) {
                    return Ok(Some(element));
                }
            }
        }

        Ok(None)
    }

    /// Wait for a condition to be true
    pub async fn wait_until<F, Fut>(
        &self,
        mut condition: F,
        timeout: Duration,
    ) -> WebDriverResult<bool>
    where
        F: FnMut() -> Fut,
        Fut: std::future::Future<Output = bool>,
    {
        let start = std::time::Instant::now();
        loop {
            if start.elapsed() >= timeout {
                break;
            }
            if condition().await {
                return Ok(true);
            }
            tokio::time::sleep(Duration::from_millis(100)).await;
        }
        Ok(false)
    }
}

impl Drop for WebDriver {
    fn drop(&mut self) {
        if let Some(mut child) = self.driver_process.take() {
            let _ = child.kill();
            let _ = child.wait();
        }
    }
}

/// Start the driver binary if `config.driver_path` is set and the port is free.
///
/// Returns the child process when this call started the driver, or `None` when
/// an already-running driver is attached to (or no auto-start was requested).
fn ensure_driver(config: &WebDriverConfig) -> WebDriverResult<Option<Child>> {
    let Some(path) = &config.driver_path else {
        return Ok(None);
    };
    let mut launcher = DriverLauncher::new();
    launcher.with_driver_path(path);
    launcher.with_port(config.port);
    launcher.with_headless(config.headless);
    match launcher.start() {
        Ok(child) => Ok(Some(child)),
        // Something is already listening on the port: attach to it instead.
        Err(LauncherError::PortInUse(_)) => Ok(None),
        Err(err) => Err(WebDriverError::WebDriver(err.to_string())),
    }
}

/// Build the HTTP client from the config: `base_url` combined with `port`
/// when `base_url` does not already carry an explicit port.
fn build_client(config: &WebDriverConfig) -> WebDriverResult<WebDriverHttpClient> {
    let mut url = reqwest::Url::parse(&config.base_url)
        .map_err(|e| WebDriverError::InvalidUrl(format!("{}: {}", config.base_url, e)))?;
    if url.port().is_none() {
        url.set_port(Some(config.port))
            .map_err(|_| WebDriverError::InvalidUrl(format!("invalid port {}", config.port)))?;
    }
    Ok(WebDriverHttpClient::new(url.as_str()))
}

/// Wait utilities for WebDriver
pub mod waits {
    use super::*;

    /// Generic wait function that polls a closure until it returns true or times out
    pub async fn wait_until<F, Fut>(
        driver: &WebDriver,
        condition: F,
        timeout: Duration,
    ) -> WebDriverResult<bool>
    where
        F: FnMut() -> Fut,
        Fut: std::future::Future<Output = bool>,
    {
        driver.wait_until(condition, timeout).await
    }

    /// Wait for an element to be present
    pub async fn until_element_present(
        driver: &WebDriver,
        selector: &str,
        timeout: Duration,
    ) -> WebDriverResult<Option<WebElement>> {
        driver.wait_for_element(selector, timeout).await
    }
}
