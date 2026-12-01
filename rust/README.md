# Estante Rust/Slint

Estante's primary Linux application is the Rust/Slint frontend. Run it from the
repository root with `./run.sh` or with:

```sh
cargo run --manifest-path rust/Cargo.toml
```

Install from the checkout with `./install.sh`; it builds the release binary
when needed and installs the desktop entry and bundled backgrounds.

The app reads the existing `library.json` and `settings.json` in
`$XDG_DATA_HOME/estante` (default `~/.local/share/estante`), preserves unknown
JSON fields and writes updates atomically. Set `ESTANTE_DATA_DIR` to use a
separate profile.

The Slint frontend includes Steam, Faugus and Heroic imports, local `.sh` and
AppImage entries, editing, filtering, categories, and the Grid and List layouts.
It also supports metadata and artwork search, including Wallhaven for 16:9
backgrounds (see the [artwork backend manual](../docs/backend-manual.md)), SDL2
gamepad navigation, the built-in search keyboard, session history, the idle
slideshow and configured while-playing behavior. It does not require Python at
runtime.

Manually added Windows games run through UMU Launcher's `umu-run`. Choose an
installed Proton version or let UMU Launcher use its default Proton
(by leaving `PROTONPATH` unset). Multiple named prefix
profiles are supported, with one selected as the default. Changing the default
does not change a game's existing profile assignment. Each manually added game
also has its own `WINEPREFIX` path, suggested under the selected profile folder
using the game name. Edit the path or choose a folder with Estante's built-in
browser; UMU creates the prefix structure there on first launch. Proton
discovery includes
Steam libraries and system paths such as `/usr/share/steam/compatibilitytools.d`
(used by CachyOS). Imported Steam, Faugus,
Heroic and Recomp games keep their current launchers. UMU Launcher is an
external dependency; see its
[official installation guide](https://github.com/Open-Wine-Components/umu-launcher#installing)
and [official repository](https://github.com/Open-Wine-Components/umu-launcher).
Estante does not install UMU Launcher automatically.

Build the release binary and source archive from the repository root:

```sh
cargo build --offline --release --manifest-path rust/Cargo.toml
python3 packaging/build-release.py
```

The Qt legacy frontend is maintained separately in the sibling
`estante-qt-legacy` project. It shares the existing data format and
`$XDG_DATA_HOME/estante` directory; do not run both frontends against the same
library at the same time.
