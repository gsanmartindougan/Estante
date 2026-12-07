# Estante

Estante organizes a game library from Steam, Faugus, Heroic and local launchers.
The primary application uses Rust and Slint; Qt is no longer part of this
project.

## Features

- **List** and **Grid** views, navigable by keyboard or controller.
- Game imports, search, categories and editing.
- Per-game backgrounds, covers and logos with presentation settings.
- Session history, screensaver and a status bar with time, date and battery
  when the device exposes it.
- Launch manually added Windows games with UMU Launcher, Proton and configurable
  prefix profiles.

### Windows games with UMU Launcher

Manually added Windows games run through UMU Launcher's `umu-run`. Choose an
installed Proton version or let UMU Launcher use its default Proton
(by leaving `PROTONPATH` unset). You can create multiple named prefix
profiles and choose one as the default. Changing the default does not reassign
the profile already assigned to each game. Each manually added game also has
its own `WINEPREFIX` path, suggested under the selected profile folder using
the game name. Edit the path or choose a folder with Estante's built-in browser;
UMU creates the prefix structure there on first launch.
Estante discovers Proton builds in Steam libraries and system paths such as
`/usr/share/steam/compatibilitytools.d`, where CachyOS installs Proton-CachyOS.

Imported Steam, Faugus, Heroic and Recomp games keep their current launchers.
UMU Launcher is an external dependency. See its
[official installation guide](https://github.com/Open-Wine-Components/umu-launcher#installing)
and [official repository](https://github.com/Open-Wine-Components/umu-launcher).
Estante does not install UMU Launcher automatically.

Existing library and settings data remain under
`$XDG_DATA_HOME/estante` (usually `~/.local/share/estante`).

## Application screenshots and videos

These screenshots show the current Release build with games from the real library. The main views are in English; settings panels are shown in English as captured.

### Library views

| Grid | List |
|:---:|:---:|
| ![Estante Grid view](brand/en/exports/04-producto.png) | ![Estante List view](brand/originals/estante-list-default-en.png) |

### List wheel positions

| Top | Left | Right | Bottom |
|:---:|:---:|:---:|:---:|
| ![Wheel at top](brand/promo/media/en/carousel.png) | ![Wheel at left](brand/promo/media/en/controls.png) | ![Wheel at right](brand/promo/media/en/keyboard.png) | ![Wheel at bottom](brand/promo/media/en/playing.png) |

### Application settings

| List | Background and hero | Categories | Import and scraping |
|:---:|:---:|:---:|:---:|
| ![List settings](brand/promo/media/en/appearance.png) | ![Background settings](brand/promo/media/en/background.png) | ![Category management](brand/promo/media/en/categories.png) | ![Import and scraping](brand/promo/media/en/imports.png) |

### Promotional videos

Each video is 20 seconds long with burned-in captions. These are edits made from real application screenshots, not recordings of user interaction. Click a thumbnail to open its MP4.

| Español | English |
|:---:|:---:|
| [![Vídeo en español: dos modos](brand/promo/es/horizontal/04-apariencias.jpg)](brand/promo/es/horizontal/04-apariencias.mp4) | [![Video in English: two views](brand/promo/en/horizontal/04-apariencias.jpg)](brand/promo/en/horizontal/04-apariencias.mp4) |

<details>
<summary>All 40 videos: 10 topics, two languages and two formats</summary>

| Topic | ES · landscape | ES · portrait | EN · landscape | EN · portrait |
|---|---|---|---|---|
| Introduction | [MP4](brand/promo/es/horizontal/01-estante.mp4) | [MP4](brand/promo/es/vertical/01-estante.mp4) | [MP4](brand/promo/en/horizontal/01-estante.mp4) | [MP4](brand/promo/en/vertical/01-estante.mp4) |
| Bring your games together | [MP4](brand/promo/es/horizontal/02-biblioteca.mp4) | [MP4](brand/promo/es/vertical/02-biblioteca.mp4) | [MP4](brand/promo/en/horizontal/02-biblioteca.mp4) | [MP4](brand/promo/en/vertical/02-biblioteca.mp4) |
| Organization | [MP4](brand/promo/es/horizontal/03-organiza.mp4) | [MP4](brand/promo/es/vertical/03-organiza.mp4) | [MP4](brand/promo/en/horizontal/03-organiza.mp4) | [MP4](brand/promo/en/vertical/03-organiza.mp4) |
| Two ways to browse | [MP4](brand/promo/es/horizontal/04-apariencias.mp4) | [MP4](brand/promo/es/vertical/04-apariencias.mp4) | [MP4](brand/promo/en/horizontal/04-apariencias.mp4) | [MP4](brand/promo/en/vertical/04-apariencias.mp4) |
| Personalization | [MP4](brand/promo/es/horizontal/05-personaliza.mp4) | [MP4](brand/promo/es/vertical/05-personaliza.mp4) | [MP4](brand/promo/en/horizontal/05-personaliza.mp4) | [MP4](brand/promo/en/vertical/05-personaliza.mp4) |
| Controls | [MP4](brand/promo/es/horizontal/06-controles.mp4) | [MP4](brand/promo/es/vertical/06-controles.mp4) | [MP4](brand/promo/en/horizontal/06-controles.mp4) | [MP4](brand/promo/en/vertical/06-controles.mp4) |
| Activity | [MP4](brand/promo/es/horizontal/07-actividad.mp4) | [MP4](brand/promo/es/vertical/07-actividad.mp4) | [MP4](brand/promo/en/horizontal/07-actividad.mp4) | [MP4](brand/promo/en/vertical/07-actividad.mp4) |
| During and between games | [MP4](brand/promo/es/horizontal/08-mientras-juegas.mp4) | [MP4](brand/promo/es/vertical/08-mientras-juegas.mp4) | [MP4](brand/promo/en/horizontal/08-mientras-juegas.mp4) | [MP4](brand/promo/en/vertical/08-mientras-juegas.mp4) |
| Installation and updates | [MP4](brand/promo/es/horizontal/09-instala-actualiza.mp4) | [MP4](brand/promo/es/vertical/09-instala-actualiza.mp4) | [MP4](brand/promo/en/horizontal/09-instala-actualiza.mp4) | [MP4](brand/promo/en/vertical/09-instala-actualiza.mp4) |
| Artwork and game details | [MP4](brand/promo/es/horizontal/10-imagenes-fichas.mp4) | [MP4](brand/promo/es/vertical/10-imagenes-fichas.mp4) | [MP4](brand/promo/en/horizontal/10-imagenes-fichas.mp4) | [MP4](brand/promo/en/vertical/10-imagenes-fichas.mp4) |

</details>

## Run and install

From source:

```sh
./run.sh
```

Install the native binary to `~/.local`:

```sh
./install.sh
```

The x86_64 AppImage is available from [GitHub Releases](https://github.com/gsanmartindougan/Estante/releases).
Install Faugus separately to launch its games.

## Build and package

```sh
cargo build --offline --release --manifest-path rust/Cargo.toml
python3 packaging/build-release.py
python3 packaging/build-appimage.py --appdir-only
```

A full AppImage build also needs appimage-builder. Python is used by the install
and packaging tools and by optional brand-asset tooling. The installed
application and its normal runtime do not depend on Python.

## Qt legacy project

The Qt frontend has moved into the sibling project `estante-qt-legacy`. Its
sources, dependencies, installer and documentation are kept there; they are not
included in the primary Estante binary or source archive.
