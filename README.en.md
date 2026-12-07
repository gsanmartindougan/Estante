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

All 40 clips can be played right here with GitHub controls. Each video is 20 seconds long with burned-in captions; these are edits from real application captures. The original MP4 files remain available in `brand/promo/` to download.

<details>
<summary>View all 40 videos: 10 topics, two languages and two formats</summary>

<details>
<summary>Introduction</summary>

**ES · landscape**

https://github.com/user-attachments/assets/08efc21d-5e06-436a-9f4a-cf547204cd92

**ES · portrait**

https://github.com/user-attachments/assets/79c13e40-a21c-4987-935a-7da1ff8093e4

**EN · landscape**

https://github.com/user-attachments/assets/dc051d5f-1322-459c-9148-aae5048c967b

**EN · portrait**

https://github.com/user-attachments/assets/62c7f765-a002-484c-bf0c-800be37ccea7

</details>

<details>
<summary>Bring your games together</summary>

**ES · landscape**

https://github.com/user-attachments/assets/bc794337-b62f-4bd2-b691-c55cf5d84d4c

**ES · portrait**

https://github.com/user-attachments/assets/e718953d-b331-44e8-b1cf-e3df3426abf8

**EN · landscape**

https://github.com/user-attachments/assets/d21b63cb-d2f5-447d-a745-40b9818f4688

**EN · portrait**

https://github.com/user-attachments/assets/353e82fe-b003-4e26-927d-ea391e015cff

</details>

<details>
<summary>Organization</summary>

**ES · landscape**

https://github.com/user-attachments/assets/4042ec77-4bbd-40c3-a8f3-c9a7f512f625

**ES · portrait**

https://github.com/user-attachments/assets/15a406c7-35c2-4440-b103-6707160f8480

**EN · landscape**

https://github.com/user-attachments/assets/aea65c7a-5b6e-4685-b403-5c314e575d71

**EN · portrait**

https://github.com/user-attachments/assets/90fd44a0-f20b-4f8d-8bc4-29911c652abb

</details>

<details>
<summary>Two ways to browse</summary>

**ES · landscape**

https://github.com/user-attachments/assets/c72c520b-4392-46b2-85a5-7b322c93a0c8

**ES · portrait**

https://github.com/user-attachments/assets/856cd295-c156-4687-8ce3-2d096e4242dc

**EN · landscape**

https://github.com/user-attachments/assets/f293207f-92d4-488f-bc6a-e6f87c3d1afb

**EN · portrait**

https://github.com/user-attachments/assets/5244a492-8392-4dd2-bae5-e005d00a3645

</details>

<details>
<summary>Personalization</summary>

**ES · landscape**

https://github.com/user-attachments/assets/93481c2e-6800-4793-9176-bced653f4b0e

**ES · portrait**

https://github.com/user-attachments/assets/69af3037-6930-44bf-b11a-21d56528207e

**EN · landscape**

https://github.com/user-attachments/assets/4add55bd-2916-424a-a3a9-563c06222c65

**EN · portrait**

https://github.com/user-attachments/assets/d32378dc-dab6-48ae-a159-a6cab08c9b88

</details>

<details>
<summary>Controls</summary>

**ES · landscape**

https://github.com/user-attachments/assets/7d0db80b-1a10-422e-a97c-d2a5588bb4f8

**ES · portrait**

https://github.com/user-attachments/assets/4071e7fd-bf78-4dfc-95b3-2c55e2d78a8c

**EN · landscape**

https://github.com/user-attachments/assets/3f8ce2ae-7bbe-4d8f-8146-4727e7037ca6

**EN · portrait**

https://github.com/user-attachments/assets/c5ba542c-6618-4b68-9053-f350108dcd1a

</details>

<details>
<summary>Activity</summary>

**ES · landscape**

https://github.com/user-attachments/assets/e93d80b2-b78c-43f8-98f8-ceca9b29a344

**ES · portrait**

https://github.com/user-attachments/assets/b5923da7-5c62-4164-9375-05f3c49b2d9e

**EN · landscape**

https://github.com/user-attachments/assets/35bf4e73-1c98-4f12-929a-033e4be7f145

**EN · portrait**

https://github.com/user-attachments/assets/2fe05d70-da55-498e-8707-8680f3c48693

</details>

<details>
<summary>During and between games</summary>

**ES · landscape**

https://github.com/user-attachments/assets/6650d6e4-22ad-4abd-a858-5a32e86e8a45

**ES · portrait**

https://github.com/user-attachments/assets/4a482d2f-f174-427d-8ae8-e6d03b61b4eb

**EN · landscape**

https://github.com/user-attachments/assets/d83d7531-f276-4cd1-96da-7a163cfc1f1e

**EN · portrait**

https://github.com/user-attachments/assets/0f9d71c1-a564-43e0-99e3-e52ff1ccb598

</details>

<details>
<summary>Installation and updates</summary>

**ES · landscape**

https://github.com/user-attachments/assets/6177cba2-f8cd-48f0-9ef6-536ee14c6457

**ES · portrait**

https://github.com/user-attachments/assets/674a1547-1e81-4ebb-927e-b30e32b9fc3c

**EN · landscape**

https://github.com/user-attachments/assets/7ebf58ea-685c-480d-a11e-84e7522f1b69

**EN · portrait**

https://github.com/user-attachments/assets/60cac83e-0ed7-4e55-9108-cde615562ae2

</details>

<details>
<summary>Artwork and game details</summary>

**ES · landscape**

https://github.com/user-attachments/assets/47fda6cb-811f-45c7-9614-a22bcd7e2b8c

**ES · portrait**

https://github.com/user-attachments/assets/6936ba02-4320-4dca-bd4f-06161b6ed056

**EN · landscape**

https://github.com/user-attachments/assets/a9bdac00-599d-43b7-a560-eeeec94c6618

**EN · portrait**

https://github.com/user-attachments/assets/51e3608b-30ae-424e-a246-9184d358672d

</details>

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
