# Rustenium API Reference

> Crate names: the workspace publishes `rustenium-core`, `rustenium-web`,
> `rustenium-mobile`, etc. — there is no umbrella `rustenium` crate.
> Sections marked *(planned)* describe APIs that are not implemented yet.

## Core Modules (`rustenium-core`)

### `rustenium_core::client`

- `WebDriverHttpClient`: Async HTTP client for the WebDriver protocol
  (`get`/`post`/`delete`, W3C response envelope handling)
- `WebDriverError`: Error type with W3C error-code mapping —
  `NoSuchElement`, `InvalidSelector`, `InvalidArgument`,
  `StaleElementReference`, `SessionNotCreated`, `Timeout`,
  plus `Request` (transport), `InvalidUrl`, `Json`, and
  `WebDriver(raw)` as fallback for unrecognized codes
- `WebDriverResult<T>`: `Result<T, WebDriverError>` alias

### `rustenium_core::session`

- `WebDriverSession`: Manages session lifecycle
  - `create(client, capabilities)`: Create a new session (W3C `POST /session`)
  - `delete(self)`: End the session (`DELETE /session/{id}`)

### `rustenium_core::capabilities`

- `Capabilities` trait: `to_value()` — serialize capabilities to JSON

### `rustenium_core::common`

- `wait::wait_for(timeout, condition)`: Generic polling wait utility

## Web (`rustenium-web`)

### `WebDriver`

High-level browser automation driver.

- **Constructors**
  - `new(&WebDriverConfig)`: Create a driver; auto-starts the driver binary
    when `config.driver_path` is set and the port is free, otherwise attaches
    to a running driver. A started driver is killed on `Drop`.
  - `new_chrome()`, `new_firefox()`: Convenience constructors (default
    config: `http://localhost:9515`, headless — requires a running driver)
- **Navigation**: `goto(url)`, `back()`, `forward()`, `refresh()`
- **Page state**: `title()`, `screenshot()` (base64), `session_id()`
- **Element location**
  - `find_element(css)`, `find_elements(css)`: CSS-selector convenience
    methods
  - `find_element_by(By, value)`, `find_elements_by(By, value)`:
    locator-strategy methods
- **Waits**
  - `wait_for_element(selector, timeout)`: Poll until present (or timeout)
  - `wait_until_visible(selector, timeout)`: Poll until visible
  - `wait_until(condition, timeout)`: Poll a generic async condition
- **Session end**: `quit()` (the auto-started driver process is stopped on
  drop, whether or not `quit()` is called)

### `By` (locator strategies)

`CssSelector`, `XPath`, `Id`, `Name`, `ClassName`, `TagName`, `LinkText`,
`PartialLinkText`.

W3C only standardizes `css selector` and `xpath`; the convenience variants
are translated to equivalent CSS/XPath expressions on the client side
(via `By::to_locator`).

### `WebElement`

- `click()`, `send_keys(text)`, `text()`: Interaction
- `attribute(name)`: Get an attribute value
- `rect()`: Element position and size (`ElementRect`, with `is_visible()`)
- `tag_name()`: Element tag name
- `is_displayed()`, `is_enabled()`, `is_selected()`: Element state

### `WebDriverConfig`

- `base_url` (default `http://localhost`), `port` (default `9515`),
  `headless` (default `true`), `driver_path` (default `None`)
- Builders: `with_base_url`, `with_port`, `with_headless`, `with_driver_path`
- An explicit port inside `base_url` takes precedence over `port`

### `DriverLauncher` / `LauncherError`

Low-level control over the WebDriver server process.

- `DriverLauncher::new()` with `&mut self` setters: `with_driver_path(&str)`,
  `with_port(u16)`, `with_headless(bool)`, `with_timeout(ms)`
- `start() -> Result<Child, LauncherError>`: Spawn the driver and wait until
  its port accepts connections; kills the process on startup failure
- `LauncherError`: `Spawn(String)`, `Timeout`, `PortInUse(u16)`

### Options & Capabilities

- `ChromeOptions`: `arg(...)`, `binary(...)`, `headless(bool)`
- `FirefoxOptions`: `arg(...)`, `binary(...)` (headless by default)
- `EdgeOptions`: `arg(...)`, `binary(...)`
- `SafariOptions`: fixed options struct
- `ChromeCapabilities`, `FirefoxCapabilities`, `SafariCapabilities`,
  `EdgeCapabilities`: `to_value()` converts to JSON; Chrome/Firefox also
  expose `with_options(...)` and `headless()`
- `BrowserCapabilities`: enum selecting a browser

## Mobile *(planned — crate is currently a stub)*

- `IosCapabilities`, `AndroidCapabilities`: Mobile session capabilities
- `create_ios_session`, `create_android_session`: Start mobile sessions
  (Rustenium-mobile)

## Extensions *(planned)*

- `bidi::BiDiClient`: BiDirectional protocol stub
- `grid::create_grid_session`: Selenium Grid remote session
- `components::define_component!`: Macro for page object modeling
- `screenshot` / `logging` utilities on `WebDriverSession`

## Examples

See `/examples` and `docs/examples/` for code. The web examples
(`web_basic`, `web_google`, `web_element_attributes`, `web_waits`) are
compiled as part of `cargo test --workspace --all-targets`.
