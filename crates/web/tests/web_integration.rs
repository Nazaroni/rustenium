//! Integration tests that run against a real chromedriver instance.
//!
//! Every test is skipped gracefully when no `chromedriver` binary is found on
//! PATH, so `cargo test` also works on machines without Chrome installed.
//! Tests navigate to a local static HTML page, so no network access is needed.

use rustenium_core::client::WebDriverError;
use rustenium_web::prelude::*;
use std::fs;
use std::net::TcpListener;
use std::path::{Path, PathBuf};
use std::time::Duration;

/// Locate `chromedriver` on PATH, if present.
fn chromedriver_on_path() -> Option<String> {
    let path_var = std::env::var_os("PATH")?;
    let exe = if cfg!(windows) {
        "chromedriver.exe"
    } else {
        "chromedriver"
    };
    std::env::split_paths(&path_var)
        .map(|dir| dir.join(exe))
        .find(|candidate| candidate.is_file())
        .map(|path| path.to_string_lossy().into_owned())
}

/// Write a small static test page to a temp file and return its path.
fn write_test_page(name: &str) -> PathBuf {
    let path = std::env::temp_dir().join(format!("rustenium_web_test_{name}.html"));
    fs::write(
        &path,
        "<!doctype html><html><head><title>Rustenium Integration</title></head>\
         <body><h1 id='title'>Hello Rustenium</h1>\
         <a href='https://example.com'>Example</a></body></html>",
    )
    .expect("failed to write test page");
    path
}

/// Reserve a port for a test driver.
///
/// The port is chosen well below the OS ephemeral range (macOS starts at
/// 49152, Linux at 32768): sockets opened by the driver or by Chrome itself
/// are assigned from that range, so an ephemeral pick could be taken by a
/// sibling process before chromedriver binds it — making the port look
/// occupied and breaking the auto-start path.
fn free_port() -> u16 {
    static COUNTER: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);
    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .expect("clock before unix epoch")
        .as_nanos();
    let n = COUNTER.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    // Spread concurrent callers apart, then probe forward until a free port.
    let start = 20_000 + (((nanos as usize) ^ (n as usize).wrapping_mul(137)) % 12_000);
    for offset in 0..1_000 {
        let port = 20_000 + (start - 20_000 + offset) % 12_000;
        if TcpListener::bind(("127.0.0.1", port as u16)).is_ok() {
            return port as u16;
        }
    }
    panic!("no free port found in 20000..32000");
}

fn page_url(path: &Path) -> String {
    format!("file://{}", path.display())
}

#[tokio::test]
async fn auto_start_driver_navigates_and_finds_elements() {
    let Some(driver_path) = chromedriver_on_path() else {
        eprintln!("skipping: chromedriver not found on PATH");
        return;
    };
    let page = write_test_page("autostart");
    let config = WebDriverConfig::new()
        .with_driver_path(driver_path)
        .with_port(free_port())
        .with_headless(true);

    let driver = WebDriver::new(&config)
        .await
        .expect("failed to start driver and create session");
    driver
        .goto(&page_url(&page))
        .await
        .expect("failed to navigate");

    assert_eq!(
        driver.title().await.expect("failed to get title"),
        "Rustenium Integration"
    );

    // CSS selector via the convenience method
    let h1 = driver.find_element("h1").await.expect("failed to find h1");
    assert_eq!(
        h1.text().await.expect("failed to get text"),
        "Hello Rustenium"
    );

    // Other locator strategies via the By enum
    let by_id = driver
        .find_element_by(By::Id, "title")
        .await
        .expect("find by id failed");
    assert_eq!(
        by_id.attribute("id").await.expect("attribute failed"),
        "title"
    );
    let by_xpath = driver
        .find_element_by(By::XPath, "//h1")
        .await
        .expect("find by xpath failed");
    assert_eq!(
        by_xpath.text().await.expect("text failed"),
        "Hello Rustenium"
    );
    let links = driver
        .find_elements("a")
        .await
        .expect("find_elements failed");
    assert_eq!(links.len(), 1);

    // Waits resolve for an element that is already present
    let waited = driver
        .wait_for_element("h1", Duration::from_secs(5))
        .await
        .expect("wait failed");
    assert!(waited.is_some());

    driver.quit().await.expect("failed to quit");
    let _ = fs::remove_file(&page);
}

#[tokio::test]
async fn missing_element_maps_to_no_such_element_error() {
    let Some(driver_path) = chromedriver_on_path() else {
        eprintln!("skipping: chromedriver not found on PATH");
        return;
    };
    let page = write_test_page("error_mapping");
    let config = WebDriverConfig::new()
        .with_driver_path(driver_path)
        .with_port(free_port())
        .with_headless(true);

    let driver = WebDriver::new(&config)
        .await
        .expect("failed to create driver");
    driver
        .goto(&page_url(&page))
        .await
        .expect("failed to navigate");

    let err = match driver.find_element("#does-not-exist").await {
        Ok(_) => panic!("expected an error for a missing element"),
        Err(err) => err,
    };
    assert!(
        matches!(err, WebDriverError::NoSuchElement(_)),
        "expected NoSuchElement, got {err:?}"
    );

    driver.quit().await.ok();
    let _ = fs::remove_file(&page);
}

#[tokio::test]
async fn attaches_to_already_running_driver() {
    let Some(driver_path) = chromedriver_on_path() else {
        eprintln!("skipping: chromedriver not found on PATH");
        return;
    };
    let port = free_port();
    let mut launcher = DriverLauncher::new();
    launcher.with_driver_path(&driver_path);
    launcher.with_port(port);
    let mut child = launcher
        .start()
        .expect("failed to launch chromedriver manually");

    // WebDriver::new must attach to the running driver instead of failing
    // with PortInUse.
    let config = WebDriverConfig::new()
        .with_driver_path(driver_path)
        .with_port(port)
        .with_headless(true);
    let driver = WebDriver::new(&config)
        .await
        .expect("failed to attach to running driver");
    assert!(!driver.session_id().is_empty());

    driver.quit().await.expect("failed to quit");
    let _ = child.kill();
    let _ = child.wait();
}
