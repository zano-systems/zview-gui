# ZView GUI

See what your Zephyr RTOS firmware is doing: thread CPU load, stack watermarks,
heaps and kernel objects, live from the target or from a recording.

ZView GUI is the browser and desktop frontend to
[ZView](https://github.com/rodrigopex/zview), which reads and decodes the data
over your debug probe. It is distributed as
[`zview-gui` on PyPI](https://pypi.org/project/zview-gui/).

![ZView GUI connected Live to an nRF52833 DK: overview, thread details, kernel objects, heap fragmentation and the theme toggle](docs/media/tour.gif)

> **Under construction.** ZView GUI is experimental and may change. Share
> feedback or report bugs in the
> [issue tracker](https://github.com/zano-systems/zview-gui/issues). The project
> is not open for code contributions at this stage.

## Quick start

You need Python 3.10 or newer and a desktop browser with WebGPU or WebGL2, with
a viewport of at least 1000 × 680. No checkout, Rust toolchain or west workspace is required.

```sh
python3 -m venv .venv-zview
.venv-zview/bin/python -m pip install zview-gui
.venv-zview/bin/zview-gui -d path/to/build   # connect Live to a Zephyr build
```

On Windows, use `py -m venv .venv-zview` and the `.venv-zview\Scripts\` executables.

The command opens the UI in your browser. Keep the terminal running; **Ctrl+C**
disconnects the probe and stops the server.

- **Live:** flash firmware built with ZView's `zview` snippet
  (`west build -b <board> app -S zview`), then pass its build directory with
  `-d`. The board, ELF and probe runner come from the build. ZView GUI never
  flashes or resets the target.
- **Replay:** run `zview-gui` without `-d`, open **Configure session** and select
  a recording and its matching ELF. Files are read from the working directory;
  pass `--data-root` for another one. The
  [benchmark recording](test-data/zview-bench-60s/README.md) is a good first try.

## Using it from a Zephyr workspace

ZView GUI is also a west module. Add it next to ZView in your manifest, install
the pinned package once, then launch from your workspace:

```sh
west packages pip --install
west build -b <board> app -S zview
west zview-gui
```

[West integration](docs/west.md) has the manifest entries, runner overrides
(for example, QEMU's gdbstub) and all command options.

## What you can see

<table>
<tr>
<td width="50%"><b>Overview</b><br>CPU usage, stack watermark and heap usage over time, with every thread sorted by load.</td>
<td width="50%"><b>Thread details</b><br>Per-thread CPU and load history, priority, entry point and stack usage.</td>
</tr>
<tr>
<td><picture><source media="(prefers-color-scheme: light)" srcset="docs/media/overview-light.png"><img alt="Overview screen" src="docs/media/overview-dark.png"></picture></td>
<td><picture><source media="(prefers-color-scheme: light)" srcset="docs/media/thread-light.png"><img alt="Thread details screen" src="docs/media/thread-dark.png"></picture></td>
</tr>
<tr>
<td><b>Kernel objects</b><br>Semaphores, mutexes, message queues, memory slabs, work queues and heaps, with their waiting threads.</td>
<td><b>Heap fragmentation</b><br>A live chunk map of a heap, plus allocated bytes and fragmentation ratio over time.</td>
</tr>
<tr>
<td><picture><source media="(prefers-color-scheme: light)" srcset="docs/media/objects-light.png"><img alt="Kernel objects screen" src="docs/media/objects-dark.png"></picture></td>
<td><picture><source media="(prefers-color-scheme: light)" srcset="docs/media/heap-light.png"><img alt="Heap details screen with fragmentation map" src="docs/media/heap-dark.png"></picture></td>
</tr>
</table>

Charts show sampled readings, not every kernel event, and gaps in the data stay
gaps. Live charts keep up to five minutes of history per screen.

### Dark and light

ZView GUI follows your system or browser appearance. The sun/moon button in the
header switches theme and remembers your choice.

| Dark | Light |
| --- | --- |
| ![Overview in the dark theme](docs/media/overview-dark.png) | ![Overview in the light theme](docs/media/overview-light.png) |

<details>
<summary><b>Desktop app (build from source)</b></summary>

The desktop app runs the same UI natively. It is built from source; no binaries
are distributed. Install [Rust](https://rustup.rs/), the
[GPUI Kit native prerequisites](https://gpui-kit.com/docs/installation) and
[just](https://just.systems/), then from a checkout:

```sh
git clone https://github.com/zano-systems/zview-gui.git
cd zview-gui
python3.12 -m venv .venv-web
.venv-web/bin/python -m pip install -r web-ui/requirements.txt
.venv-web/bin/python -m pip install --no-deps -e .
just gui --python .venv-web/bin/python
```

To connect Live at startup, add `--data-root path/to/workspace --build-dir build`.
Closing the window stops the adapter it started. See
[Development](docs/development.md#native-live-and-replay) for every option.

</details>

## More documentation

- [West integration](docs/west.md): the `west zview-gui` command in a Zephyr workspace.
- [Python adapter](web-ui/README.md): the local server, its HTTP/WebSocket contract and browser setup.
- [Development](docs/development.md): building the browser and desktop UIs, validation, upgrading from 0.4.x.
- [Contributing](CONTRIBUTING.md): versions, releases and maintainer conventions.

ZView GUI is built in Rust with [GPUI Kit](https://gpui-kit.com/) and licensed
under [Apache-2.0](LICENSE); the bundled fonts are under OFL-1.1. Backed by [Zano](https://zano.systems/).
