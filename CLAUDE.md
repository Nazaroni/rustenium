# CLAUDE.md

This file provides guidance to Claude Code (claude.ai/code) when working with code in this repository.

---

## Quick Commands

| Action | Command | Notes |
|--------|---------|-------|
| Build all crates | `cargo build` | Compiles the entire workspace; use `-p <crate>` to target a single crate. |
| Format code | `cargo fmt` | Uses rustfmt on every crate. Workspace is fmt-clean; CI enforces it. |
| Lint code | `cargo clippy --all-targets` | No crate defines features, so `--all-features` is a no-op. Pre-existing warnings exist (e.g. `Result<(), ()>` in `core::common`), so clippy is **not** a `-D warnings` gate yet. |
| Run all tests | `cargo test --workspace --all-targets` | Includes examples and integration tests. |
| Run web integration tests | `cargo test -p rustenium-web --test web_integration` | Needs `chromedriver` on `PATH`; skips gracefully without it. |
| Run CLI tool | `cargo run -p rustenium-cli -- <args>` | Launches the command‑line interface. |
| Generate docs | `cargo doc --open` | Builds HTML docs for all crates and opens them. |

## Workspace Layout & High‑Level Architecture

The repository is a Cargo workspace (virtual workspace — **no umbrella `rustenium` crate exists**) with the following key crates:

- **`rustenium-core`** – Shared traits, session management, WebDriver HTTP client with W3C error-code mapping (`WebDriverError`).
- **`rustenium-web`** – Browser automation (Chrome, Firefox, Safari, Edge). Feature-complete per `docs/web/communication_plan.md`: `WebDriver::new` auto-starts the driver when `WebDriverConfig::driver_path` is set and the port is free (attaches to a running driver otherwise; kills a self-started driver on `Drop`), `By` locator enum, waits, `DriverLauncher`.
- **`rustenium-mobile`** – Unified mobile API. **Currently a stub** (lib.rs is comments only).
- **`rustenium-ios` / `rustenium-android`** – Platform‑specific adapters (early stage; not yet functional).
- **`rustenium-cli`** – CLI wrapper around the core functionality, providing a `rustenium` binary.
- **`rustenium-reporter`** – Test reporting utilities.
- **`rustenium-bdd` & `rustenium-assertions`** – BDD runner and assertion library for writing expressive tests.

The *core* crate defines the WebDriver session API, JSON serialization of capabilities, and common error handling. The *web* crate spawns drivers (e.g., `chromedriver`) and translates high‑level commands into W3C WebDriver HTTP requests.

Examples in `examples/` (compiled via `[[example]]` entries in `crates/web/Cargo.toml`):
- `web_basic.rs`, `web_google.rs`, `web_element_attributes.rs`, `web_waits.rs` – web automation.
- `ios_test.rs`, `android_test.rs` – **dead code**: they import a nonexistent `rustenium` crate and never compile. Same for the root `tests/` directory (`common.rs`, `mobile.rs`) — the workspace is virtual, so it is never built.

Live integration tests are in `crates/web/tests/web_integration.rs` (real chromedriver, local `file://` pages, skip gracefully when chromedriver is absent from `PATH`). For mobile tests, ensure that the appropriate driver (e.g., XCUITest server or Android emulator) is running on the expected port (`4723` by default).

## Current State & Known Issues (as of Dec 2026)

- **Web plan (M1–M7) is complete**; see the status block at the top of `docs/web/communication_plan.md`. iOS/Android plans (`docs/mobile/`) are not started.
- CI (`.github/workflows/ci.yml`) triggers on **`master`** (not `main`) and runs fmt → clippy → build → tests on `ubuntu-latest`, which ships a version-matched Chrome + chromedriver pair — no driver download step needed there.
- **chromedriver must match the installed browser's major version** (Chrome auto-updates; chromedriver rejects mismatches). Local driver downloads: `scripts/setup_chromedriver_*` (Chrome for Testing endpoints — the old `chromedriver.storage.googleapis.com` API is dead).
- Known bugs not yet fixed:
  - `WebDriver::new_chrome_with_options(options)` overwrites `options.chrome_options.arguments`, silently dropping user-supplied args.
  - Pre-existing clippy warnings block making clippy a hard CI gate.

### WebDriver protocol gotchas (hard-won — don't regress these)

- W3C responses wrap everything as `{"value": …, …}` — deserialize with `serde_json::Value` (or the typed payload), **never `()`**: `post::<()>` fails on every real response ("invalid type: map, expected unit").
- chromedriver only accepts W3C locator strategies `css selector` and `xpath`; `By::Id/Name/LinkText/…` are translated to CSS/XPath client-side (`By::to_locator`). Sending `using: "id"` yields "invalid argument: invalid locator".
- `WebDriverHttpClient` joins base URL and endpoint slash-tolerantly (`join_url`); `WebDriverConfig::base_url` with an explicit port wins over `port`.
- When picking ephemeral test ports, stay **below the OS ephemeral range** (macOS 49152+, Linux 32768+): sockets opened by Chrome/subprocesses are drawn from that range and can squat a "reserved" test port before chromedriver binds it.
- chromedriver tolerates (and passes through) `--headless=new` on its own command line, but headless mode properly belongs in browser capabilities.

## Development Tips
- When adding new functionality, run `cargo test --workspace --all-targets` to ensure no existing behaviour is broken.
- Use `cargo watch -x 'test'` for continuous testing during development.
- For mobile‑specific changes, modify the corresponding crate under `crates/ios` or `crates/android`; recompile with `cargo build -p rustenium-ios` etc.
- To run the web integration tests locally, put a version-matched chromedriver on `PATH` (download via `scripts/setup_chromedriver_macos_arm64.sh` on Apple Silicon).

## Herdr Integration
Herdr is a desktop terminal and coding agent interface that renders its UI from JSON layout files (`layouts/*.json`) and JavaScript mod modules in `mods/`. The repository includes an example mod (`mods/agent_comm/mod.js`) that demonstrates how to use Herdr’s runtime APIs to interact with the built‑in `hc` command‑line tool.

### Running Herdr
If you have a Herdr build installed, start it from the workspace root:
```bash
herdr-app
```
Herdr will load its default layouts and mods. To add the example mod:
1. Copy the `mods/agent_comm` directory into your Herdr data folder (usually `~/.config/herdr-app/mods`).
2. Add a reference to it in a layout, e.g., in `layouts/main.json`:
   ```json
   {
     "type": "mod",
     "mod": "agent_comm",
     "props": {}
   }
   ```
3. Reload Herdr or press the keybinding you set (see below).

### Keybindings for the Mod
You can bind a hotkey to open the agent‑communication panel by adding an entry in `keys.json`:
```json
{
  "Ctrl-Alt-A": {
    "command": "herdr-app do mod.run agent_comm"
  }
}
```
Pressing **Ctrl‑Alt‑A** will launch the panel, showing a list of running agents and buttons to send messages.

### Using Herdr’s Runtime APIs
The example mod uses two main helpers:
- `herdr.runCommand(cmd)` – runs an arbitrary shell command in Herdr’s environment and returns stdout.
- `herdr.getInfo()` – provides metadata about the current Herdr session (e.g., window name).
These are documented in the local type definition files (`gpui-kit.d.ts` and `herdr.d.ts`).

### Debugging
Herdr includes a built‑in dev console (Ctrl‑Shift‑I). You can inspect JavaScript errors or log output from your mods there.

---

**End of CLAUDE.md**