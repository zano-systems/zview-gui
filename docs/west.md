# West integration (`west zview-gui`)

In a Zephyr workspace, ZView GUI is a west module whose `west zview-gui` command
starts the [Python session adapter](../web-ui/README.md), connects Live to the
target described by the build directory, and opens the browser. The adapter
and the prebuilt browser UI ship together as the
[`zview-gui` package on PyPI](https://pypi.org/project/zview-gui/), which pins
the ZView release it is tested with. The firmware side still needs ZView's own
west module: it provides the `zview` snippet (`-S zview`) and the `west zview`
command. Match the module's tag to the ZView pin of the GUI package you are
using. The example below uses this checkout's pin (`zview==0.30.1`);
the published ZView GUI 0.6.0 package still uses ZView 0.28.1.

```yaml
manifest:
  remotes:
    - name: wkhadgar
      url-base: https://github.com/wkhadgar
    - name: zano-systems
      url-base: https://github.com/zano-systems
  projects:
    - name: zview
      remote: wkhadgar
      revision: v0.30.1  # match the ZView pin of your GUI package
      path: modules/tools/zview
      west-commands: scripts/west-commands.yml
    - name: zview-gui
      remote: zano-systems
      revision: main
      path: modules/tools/zview-gui
      west-commands: scripts/west-commands.yml
```

Use a GUI module revision whose pinned package is published on PyPI. If `main`
pins an unreleased version, select a published release tag instead. Run this
setup once, and again after `west update` moves the module to a new release:

```sh
west update zview zview-gui
west packages pip --install   # installs zview-gui==<module version> and ZView
```

No Rust or WASM toolchain is needed. `west zview-gui` runs the installed
package and warns when it is not the release the module revision expects.
Contributors who change the UI build the site from the module's sources
instead, with the WASM tools installed once:

```sh
(cd modules/tools/zview-gui && just web-setup)
west zview-gui --rebuild
```

Build with the ZView snippet and launch:

```sh
west build -b <board> app -S zview
west zview-gui                  # build dir from build.dir-fmt, cwd, or ./build
west zview-gui -d other-build --no-open --port 0
west zview-gui -r gdb -t 127.0.0.1:1234   # e.g. QEMU's gdbstub (no runners.yaml)
```

Runner, target and probe clock come from the build's `runners.yaml`
(`debug-runner` before `flash-runner`). Override them with `-r/-t/--frequency`,
the ELF with `-e`, or the sysbuild image with `--domain`. The adapter may only
read paths under its data root. That root is the west workspace when it holds
the build and the application sources, otherwise their nearest common directory;
`--data-root` overrides it. If auto-connect fails, the error is printed and the
server keeps running so you can fix the settings in **Configure…**. `--rebuild`
recompiles the WASM site incrementally into the module's `target/web` and serves
that instead of the packaged site.
It listens on `127.0.0.1:8765`, or on a free port (printed) when 8765 is taken;
an explicit `--port` that is taken is an error.
**Ctrl+C** disconnects the probe and stops the server.
While it runs, the terminal reports Live status changes (reading, lost, failed,
stopped) and read notices, coloured by level, with the page URL highlighted.
Set `NO_COLOR=1`, or `west config color.ui false`, for plain output.
Heap fragmentation maps are captured only while a heap's details are open; by
default they follow the polling period (`--period`, 0.1 s) with no cooldown, so
the fragmentation ratio updates as often as the heap statistics. Each map walks
every heap chunk over the probe, so it lowers the overall frame rate while that
view is open; `--heap-period`/`--heap-cooldown` throttle it. ZView's warnings,
such as resynced broken frames, go to its log file (printed at startup).
