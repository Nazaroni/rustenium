# Web Automation

The `web` crate provides a high-level API for browser automation, similar to
Selenium WebDriver.

## Features

- **Browser Control**: Launch and manage browser instances (Chrome, Firefox,
  Safari, Edge).
- **Element Interaction**: Find elements, click, type, extract text, get attributes.
- **Locator Strategies**: CSS selectors, XPath, and convenience locators
  (id, name, class name, tag name, link text) via the `By` enum.
- **Navigation**: Go to URLs, navigate back/forward, refresh.
- **Waits**: Wait for elements to be present, visible, or clickable.
- **Automatic Driver Management**: Optionally start/stop `chromedriver` for
  you, or attach to an already-running driver.
- **Typed Errors**: W3C error codes (`no such element`, `invalid selector`, …)
  are mapped to dedicated `WebDriverError` variants.
- **Configurable WebDriver**: Customizable driver configuration with headless mode.

## Quick Start

```rust
use rustenium_web::prelude::*;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Create a Chrome WebDriver with default settings (headless mode).
    // This requires a chromedriver already running on localhost:9515 —
    // see "Automatic Driver Management" below to start it automatically.
    let driver = WebDriver::new_chrome().await?;

    // Navigate to a URL
    driver.goto("https://example.com").await?;

    // Get the page title
    let title = driver.title().await?;
    println!("Title: {}", title);

    // Find an element and interact with it
    let link = driver.find_element("a").await?;
    let text = link.text().await?;
    println!("Link text: {}", text);

    driver.quit().await?;
    Ok(())
}
```

## Locator Strategies

`find_element` / `find_elements` take a CSS selector. For other strategies,
use `find_element_by` / `find_elements_by` with the `By` enum:

```rust
use rustenium_web::prelude::*;

let element = driver.find_element_by(By::Id, "submit-button").await?;
let rows = driver.find_elements_by(By::ClassName, "row").await?;
let link = driver.find_element_by(By::PartialLinkText, "Sign").await?;
```

Available variants: `By::CssSelector`, `By::XPath`, `By::Id`, `By::Name`,
`By::ClassName`, `By::TagName`, `By::LinkText`, `By::PartialLinkText`.

> **Note:** The W3C WebDriver spec only standardizes `css selector` and
> `xpath`. The convenience variants (`Id`, `Name`, `LinkText`, …) are
> translated into equivalent CSS/XPath expressions on the client side, the
> same way Selenium does it.

## Automatic Driver Management

Pass a driver binary path in the config and `WebDriver::new` will start
`chromedriver` for you if nothing is listening on the configured port. If a
driver is already running on that port, it attaches to it instead. A driver
that was started automatically is terminated when the `WebDriver` instance is
dropped (or after `quit()`).

```rust
use rustenium_web::prelude::*;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let config = WebDriverConfig::new()
        .with_driver_path("/path/to/chromedriver")
        .with_port(9515)
        .with_headless(true);

    let driver = WebDriver::new(&config).await?;
    driver.goto("https://example.com").await?;

    driver.quit().await?; // chromedriver is also stopped on drop
    Ok(())
}
```

Download helper scripts for your platform live in the repository's `/scripts`
directory (they fetch the matching version from Chrome for Testing). Keep the
driver version in sync with your installed browser — chromedriver rejects
browsers of a different major version.

## Custom Configuration

```rust
use rustenium_web::{WebDriver, WebDriverConfig};

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    // `base_url` may include an explicit port; if it does, that port wins
    // over `with_port`. Without an explicit port, `with_port` is applied.
    let config = WebDriverConfig::new()
        .with_base_url("http://localhost")
        .with_port(4444) // Selenium Grid / remote endpoint
        .with_headless(false); // Run with visible browser

    let driver = WebDriver::new(&config).await?;

    driver.goto("https://example.com").await?;
    // ... your code here

    driver.quit().await?;
    Ok(())
}
```

## Using Waits

```rust
use rustenium_web::prelude::*;
use std::time::Duration;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let driver = WebDriver::new_chrome().await?;

    // Wait for an element to be present
    let element = driver.wait_for_element("#my-element", Duration::from_secs(10)).await?;

    // Wait for an element to be visible
    let button = driver.wait_until_visible("button.submit", Duration::from_secs(5)).await?;

    button.unwrap().click().await?;

    driver.quit().await?;
    Ok(())
}
```

## Error Handling

W3C error codes returned by the driver are mapped to dedicated
`WebDriverError` variants (in `rustenium_core::client`), so you can match on
them instead of parsing error strings:

```rust
use rustenium_core::client::WebDriverError;
use rustenium_web::prelude::*;

match driver.find_element("#does-not-exist").await {
    Err(WebDriverError::NoSuchElement(msg)) => println!("not found: {msg}"),
    Err(WebDriverError::InvalidSelector(msg)) => println!("bad selector: {msg}"),
    Err(other) => println!("other error: {other:?}"),
    Ok(_) => unreachable!(),
}
```

Mapped variants: `NoSuchElement`, `InvalidSelector`, `InvalidArgument`,
`StaleElementReference`, `SessionNotCreated`, `Timeout`. Unrecognized driver
error codes fall back to `WebDriverError::WebDriver(raw_json)`; transport and
URL problems surface as `Request` / `InvalidUrl` / `Json`.

## All Browsers

```rust
use rustenium_web::prelude::*;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Use Firefox (requires geckodriver on localhost:9515)
    let driver = WebDriver::new_firefox().await?;

    driver.goto("https://example.com").await?;

    // Use back/forward/refresh
    driver.back().await?;
    driver.forward().await?;
    driver.refresh().await?;

    driver.quit().await?;
    Ok(())
}
```

## Using DriverLauncher Directly (Advanced)

For full control over the WebDriver server process (e.g. to share one driver
across many `WebDriver` instances), use `DriverLauncher`:

```rust
use rustenium_web::launcher::DriverLauncher;
use rustenium_web::prelude::*;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut launcher = DriverLauncher::new();
    launcher.with_driver_path("/path/to/chromedriver");
    launcher.with_port(9515);
    launcher.with_headless(true);

    // Spawns the driver and waits until its port is accepting connections.
    // Fails with LauncherError::{Spawn, Timeout, PortInUse}.
    let mut child = launcher.start()?;

    // Point a WebDriver config at the same port and it will attach:
    let config = WebDriverConfig::new()
        .with_port(9515)
        .with_headless(true);
    let driver = WebDriver::new(&config).await?;

    // ... drive your browser ...

    driver.quit().await?;
    let _ = child.kill();
    let _ = child.wait();
    Ok(())
}
```

#### DriverLauncher Features:

- **Port Detection**: Cross-platform check whether the port is already in use
  (`LauncherError::PortInUse`) before starting.
- **Startup Timeout**: Waits for the driver to be ready (configurable via
  `with_timeout`, default 5 seconds); detects if the process exits early.
- **Process Cleanup**: Kills the process if startup times out.
- **Headless Mode Support**: Configurable headless/visible mode.

## Testing

Integration tests in `crates/web/tests/` run against a real chromedriver and
use local static HTML pages (no network access needed). They are skipped
gracefully when no `chromedriver` binary is found on `PATH`, so `cargo test`
also works on machines without Chrome installed.
