# Development

This guide covers building ZView GUI from source: the browser UI, the native
desktop UI and the checks run before a change is proposed. For regular use,
see the [README](../README.md).

## Browser builds

To install the **current checkout** like a release, but labelled as a development
version, use a dedicated Python 3.12 virtual environment:

```sh
just web-setup                          # once, for the WASM build tools
python3.12 -m venv .venv-web
just web-install-dev .venv-web/bin/python
.venv-web/bin/zview-gui --version         # zview-gui 0.5.0.dev0
.venv-web/bin/zview-gui -d path/to/build
```

This rebuilds the optimized browser UI and pip-installs a regular wheel with
the same dependencies, entry point and bundled site as a release. The version
is the checkout's release version plus `.dev0` (pip's spelling of `-dev`).
It does not publish to PyPI or change tracked version files. Re-running replaces
the previous development install and reinstalls its dependencies; use a dedicated
environment. The wheel is retained in `target/dev-dist/`.
With a virtual environment activated, `just web-install-dev` uses its `python3`.
On Windows, pass `.venv-web/Scripts/python.exe`.
The west module still expects its release pin and may warn about the dev version;
`west packages pip --install` restores the pinned release.

### Browser startup and hosting

`just web-gui` builds this checkout's assets and launches the installed adapter
with `--site target/web`. Select its interpreter with `--python` or
`ZVIEW_GUI_PYTHON`; otherwise it uses the launcher's Python. Adapter options
such as `--data-root`, `--port` and `--no-open` are forwarded. Use `--skip-build`
when the current browser build is already complete.

GPUI prefers WebGPU and falls back to WebGL2. Browser/driver support and
background-tab playback timing can differ from native. A missing or disconnected
adapter is reported in the UI and retried; the session controls remain accessible.

GPUI Kit 0.7.3's web dependencies require nightly Rust. `web-setup` installs
the WASM target and matching wasm-bindgen CLI under `target/tools`; native
builds remain on stable Rust. Set `ZVIEW_WEB_TOOLCHAIN` to override the web
toolchain. The first build downloads pinned, checksum-verified fonts and Rust
dependencies. Node/npm is not needed to launch, but the Python adapter is required.

```sh
just web-build
```

Serve `target/web/`, including `pkg/`, `startup.mjs` and `fonts/`, through the
Python adapter using `--site target/web`. Keep `fonts/OFL.txt` with the
distribution. Browser assets do not contain a session or sample dataset.

## Native Live and Replay

Native is a development workflow, not a distributed install. From the
repository root, use `just gui` or `cargo run` to launch `zview-gui-rs`.
Install Rust and the
[GPUI Kit native prerequisites](https://gpui-kit.com/docs/installation),
plus [just](https://just.systems/) if using `just gui`.

Native and web share the same Rust/GPUI UI, Python adapter and session controls.
Install the adapter from this checkout into a separate Python 3.12 environment;
no WASM build or browser assets are needed for native:

```sh
python3.12 -m venv .venv-web
.venv-web/bin/python -m pip install -r web-ui/requirements.txt
.venv-web/bin/python -m pip install --no-deps -e .
just gui --python .venv-web/bin/python
```

Use **Configure session** in the sidebar to choose Live or Replay. Replay needs
the recording's matching ELF or build; Live needs matching firmware already
running. Connecting does not flash firmware.

To connect Live automatically at startup, pass `--build-dir` (or `-d`):

```sh
just gui --python .venv-web/bin/python \
  --data-root "/path/to/project workspace" \
  --build-dir "build"
```

Relative build paths are resolved under `--data-root`; absolute paths must be
inside it. The default data root remains the working directory. The adapter
resolves the build's ELF, runner and target using the same rules as Configure
session. Auto-connect runs once after the first valid adapter snapshot; stream
reconnects do not restart acquisition. Build/probe errors remain visible in the
UI so settings can be corrected manually. No build, flash or reset is performed.
This startup option is for the native-owned adapter and cannot be combined with
`--adapter`; attached adapters remain controlled through the session UI.

Native starts its own loopback adapter on a free port and shuts it down when
the window closes. Its terminal retains readiness and session diagnostics
without browser URL or browser-server instructions.
Closing the main window or choosing **Quit ZView** (Command+Q on macOS,
Ctrl+Q on Windows and Linux) cancels pending adapter startup and keeps the UI
responsive while the owned adapter shuts down. An owned adapter that does not
exit within five seconds is terminated and reaped before ZView quits.
If the OS initiates termination without going through ZView's Quit command,
GPUI cannot defer it, so the fallback waits synchronously for cleanup.
`--python` overrides `ZVIEW_GUI_PYTHON`; otherwise it uses
`python3`. Missing dependencies or startup failures are reported in the UI.

The adapter's data root defaults to the working directory. Pass
`--data-root /path/to/workspace` when the recording, build or ELF is elsewhere.
The browser adapter's path and symlink restrictions also apply to native.
To share an explicitly selected running adapter instead:

```sh
cargo run -- --adapter http://127.0.0.1:8765
```

Closing native never stops an adapter it attached to. Native and browser clients
share the existing controlling-client rule: one client controls Live view
selection at a time. Remote adapter connections are not supported.


## Validation

```sh
cargo fmt --check
cargo test --locked
cargo clippy --locked --all-targets -- -D warnings
node --test web/startup.test.mjs
python3 -m unittest discover -s scripts -p 'test_*.py' -v
cargo +nightly clippy --locked --lib --target wasm32-unknown-unknown -- -D warnings
just web-build
```

The full-data heap-map test runs in the normal Rust suite without Python.
For native adapter integration tests, set `ZVIEW_GUI_PYTHON` to an interpreter
with this checkout's adapter installed before running
`cargo test --locked -- --include-ignored`. CI separately regenerates the
official fixture using its pinned exporter environment and compares it with
the committed JSON.

Builds and headless tests do not replace browser/native visual checks. Inspect
adapter failure/recovery, navigation, playback, heap maps, zoom, and resizing.
Firefox/Safari and hosted CI still require validation; the browser CI job uses
a rolling nightly toolchain. See [CONTRIBUTING.md](../CONTRIBUTING.md) for maintainer
conventions.

## Upgrading from 0.4.x

In 0.5, both UIs require the Python adapter for Live and Replay. Direct JSON
imports and startup with a bundled sample are no longer supported. To replay a
ZView recording, select it and its matching ELF or build in **Configure session**.
For source builds, use `just web-gui` or `just gui` instead of `just web-ui` or
`just ui`. The native executable is now named `zview-gui-rs`.

