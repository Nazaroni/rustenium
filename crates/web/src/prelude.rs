//! Rustenium Web API Prelude
//!
//! This module re-exports commonly used types and traits for convenient importing.

pub use crate::browser::{
    Browser, BrowserCapabilities, ChromeCapabilities, ChromeOptions, EdgeCapabilities, EdgeOptions,
    FirefoxCapabilities, FirefoxOptions, SafariCapabilities, SafariOptions,
};
pub use crate::element::{By, ElementRect, WebElement};
pub use crate::launcher::{DriverLauncher, LauncherError};
pub use crate::{WebDriver, WebDriverConfig};
