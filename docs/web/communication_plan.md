# WebDriver Communication Implementation Plan

> **Status: COMPLETE (all milestones M1–M7 done).**
>
> | Milestone | Status | Delivered |
> |-----------|--------|-----------|
> | **M1: Core API** | ✅ | `WebDriver::new(&config)`, `new_chrome()`, `new_firefox()`, session create/delete, navigation helpers (`goto`, `back`, `forward`, `refresh`), `title()`, `screenshot()` |
> | **M2: Capabilities** | ✅ | `Browser` enum, per-browser capability/option structs (`ChromeCapabilities`/`ChromeOptions`, Firefox, Safari, Edge), `Capabilities` trait |
> | **M3: Driver Launcher** | ✅ | `DriverLauncher` with cross-platform port detection, startup timeout with early-exit detection; `WebDriver::new` auto-starts the driver when `driver_path` is set and the port is free, attaches to a running driver otherwise; driver process killed on `Drop` |
> | **M4: Element API** | ✅ | `text()`, `attribute()`, `is_displayed()`, `is_enabled()`, `is_selected()`, `rect()`, `tag_name()`; `By` locator enum with client-side CSS/XPath translation |
> | **M5: Waits & Errors** | ✅ | `wait_for_element`, `wait_until_visible`, generic `wait_until`; `map_w3c_error()` in `rustenium_core::client` mapping W3C codes to `NoSuchElement`, `InvalidSelector`, `InvalidArgument`, `StaleElementReference`, `SessionNotCreated`, `Timeout` (unknown codes → `WebDriver(raw)`) |
> | **M6: Documentation & Tests** | ✅ | Updated `docs/web/README.md` and `docs/api_reference.md`; `prelude` module; integration tests (`crates/web/tests/web_integration.rs`) against a real chromedriver using local `file://` pages, skipped gracefully when chromedriver is absent |
> | **M7: CI & Matrix** | ✅ | CI triggers on `master` (it previously targeted `main` and never fired); fmt → clippy → build → test on `ubuntu-latest`, which ships a version-matched Chrome + chromedriver pair, so integration tests run without a download step. Driver download scripts updated to the Chrome for Testing endpoints (the old `chromedriver.storage.googleapis.com` API is deprecated) |
>
> **Deviations from the original plan:**
> - The plan proposed a CI matrix installing drivers on Linux/macOS/Windows.
>   In practice `ubuntu-latest` provides a *version-matched* Chrome/chromedriver
>   pair out of the box, and downloading "latest stable" risks a version
>   mismatch — so CI uses the preinstalled pair instead. The per-OS download
>   scripts remain for local use.
> - `By::Id`, `By::Name`, `By::LinkText`, … are translated to CSS/XPath on the
>   client side: chromedriver rejects non-W3C locator strategies
>   (`invalid argument: invalid locator`). W3C only standardizes
>   `css selector` and `xpath`.
> - `WebDriverConfig::base_url` with an explicit port takes precedence over
>   `port` (the port is only applied when the base URL carries none).
>
> **Bugs found and fixed while wiring up the integration tests** (none of
> these were catchable without a real driver):
> - W3C responses (`{"value": null, …}`) were deserialized as `()`, breaking
>   every command with a response body (`goto`, `click`, `send_keys`, …).
> - Base-URL/endpoint joining broke on normalized URLs (trailing slash).
> - The launcher's readiness check could report success for a child process
>   that had already exited; it now detects early exit and cleans up.
> - Test port selection avoided the OS ephemeral range: sockets opened by
>   Chrome/subprocesses are drawn from that range and could squat a
>   test's "reserved" port before chromedriver binds it.
>
> **Known remaining issues (out of scope, tracked separately):**
> - `WebDriver::new_chrome_with_options(options)` overwrites
>   `options.chrome_options.arguments`, silently dropping user-supplied args.
> - Root `tests/` and the mobile examples are dead code (they import a
>   nonexistent `rustenium` crate; the workspace is virtual).
> - Pre-existing clippy warnings (e.g. `Result<(), ()>` in `core::common`)
>   prevent making clippy a hard `-D warnings` gate in CI.

---

## Current State (as of commit `b4954bc`)
| Area | Status |
|------|--------|
| **Browser Capabilities** | Only Chrome support via `ChromeCapabilities` in `browser.rs`. No generic enum for Firefox/Safari/Edge. |
| **WebDriver Session** | Basic session creation/deletion implemented in `session.rs`. No handling for remote grid or hub. |
| **WebDriver API** | `new`, `goto`, `title`, `find_element`, `quit`. No navigation helpers, no wait logic. |
| **Element API** | `send_keys`, `click`. No text extraction, attribute queries, visibility checks. |
| **Error Handling** | Basic `WebDriverError` enum; does not translate W3C error codes into domain-specific errors. |
| **Driver Launch** | No automatic launch of `chromedriver`/`geckodriver`. User must start driver manually. |
| **Documentation** | README examples refer to `WebDriver::new_chrome()` which does not exist. |
| **Testing** | Minimal integration tests; no end‑to‑end communication test with a real driver. |

---
## What We Need to Add / Improve
1. **Unified Browser Capability System**
   * Define a `Browser` enum with variants: Chrome, Firefox, Safari, Edge.
   * Create dedicated capability structs for each browser (e.g., `ChromeOptions`, `FirefoxOptions`).
   * Implement `Capabilities` trait for each struct.
2. **Driver Launch Helper**
   * Provide a `DriverLauncher` that can spawn the appropriate driver binary.
   * Detect if a driver is already running on the requested port; otherwise start it.
   * Allow configuration via environment variables or a config struct.
3. **Convenience Constructors**
   * Add `WebDriver::new_chrome()`, `WebDriver::new_firefox()`, etc.
   * These constructors should start the driver (if needed) and return a ready‑to‑use `WebDriver` instance.
4. **Navigation & Wait Utilities**
   * Add methods: `back`, `forward`, `refresh`.
   * Implement a generic `wait_until<T>` helper that polls a closure until it returns true or times out.
   * Provide convenience waits: `wait_for_element`, `wait_until_visible` etc.
5. **Expanded Element API**
   * Add `text()`, `attribute(name)`, `is_displayed()`, `get_rect()`.
   * Support CSS selector, XPath, ID, name locators via an enum `By`.
6. **Error Mapping**
   * Map W3C error codes (e.g., `no such element`, `session not created`) to meaningful Rust errors.
   * Provide a `Result<T, WebDriverError>` that can be converted to custom error types.
7. **Configuration & Options**
   * Allow the user to specify base URL, port, driver binary path, and headless flag.
   * Expose a `WebDriverConfig` struct that can be passed to constructors.
8. **Documentation & Examples**
   * Update README and `docs/web/README.md` with correct examples.
   * Add a `prelude.rs` re‑export module for common imports.
9. **Testing**
   * Write integration tests that launch a real `chromedriver`, perform navigation, element interaction, and cleanup.
   * Use the helper scripts in `/scripts` to download drivers for CI.
10. **CI Integration**
    * Update GitHub Actions to install drivers on Linux, macOS, Windows.
    * Add matrix jobs for different browsers.

---
## Milestone Roadmap
| Milestone | Deliverables | Owner | Target |
|-----------|--------------|-------|--------|
| **M1: Core API** | Implement `WebDriver::new_chrome()`, basic session creation, navigation helpers. | @dev1 | 2 days |
| **M2: Capabilities** | Browser enum, capability structs, `Capabilities` impls. | @dev2 | 1 day |
| **M3: Driver Launcher** | Process spawning, port detection, environment config. | @dev1 | 2 days |
| **M4: Element API** | Text, attribute, visibility methods. | @dev2 | 1 day |
| **M5: Waits & Errors** | Generic wait, error mapping. | @dev1 | 1 day |
| **M6: Documentation & Tests** | Updated README, prelude, integration tests. | @dev3 | 1 day |
| **M7: CI & Matrix** | GitHub Actions matrix, driver installation scripts. | @dev3 | 1 day |

---
## Risks & Mitigations
| Risk | Impact | Mitigation |
|------|--------|------------|
| Driver binaries not available for all OSes | Medium | Use the existing `/scripts` to download. |
| Port conflicts when launching drivers | High | Detect used ports; allow user override via config. |
| API changes in W3C spec | Low | Wrap responses; provide abstraction for future changes. |

---
## Next Steps
1. Create `Browser` enum and capability structs.
2. Implement `WebDriver::new_chrome()` that uses `DriverLauncher`.
3. Add navigation helpers and basic wait logic.
4. Expand element API.
5. Write integration tests.
6. Update docs and CI.

---
*Prepared by the Rustenium Core Team.*