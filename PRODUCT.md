# Product

<!-- impeccable:product-schema 1 -->

<!-- The init questions received no answer. Entries below are inferred from repository documentation and remain unconfirmed. -->

## Platform

desktop

## Users

Inferred: Linux players who want to browse and launch games from Steam, Faugus, Heroic, Recomp, and local sources through one keyboard- or controller-navigable library.

## Product Purpose

Inferred: Estante organizes a game library across launchers and local entries, with list and grid browsing, search, categories, editing, and game launch. Success means users can find and start their games from one library while retaining the existing launch behavior of imported games.

## Positioning

Inferred: Estante combines multiple game sources in one Rust and Slint desktop application, while allowing manually added Windows games to use UMU Launcher with selectable Proton builds and configurable prefix profiles.

## Operating Context

Inferred: The application runs as a Linux desktop program and supports keyboard and controller navigation. Imported games continue to use their current launchers. UMU Launcher is an external dependency and is not installed by Estante. Library and settings data are stored under `$XDG_DATA_HOME/estante` (usually `~/.local/share/estante`).

## Capabilities and Constraints

Inferred: Features include list and grid views, importing, search, categories, editing, per-game backgrounds, covers and logos, session history, a screensaver, and a status bar with time, date, and battery when exposed by the device. Manually added Windows games run with `umu-run`; users can select an installed Proton build or leave `PROTONPATH` unset for UMU's default. Named prefix profiles can be created and assigned as defaults, and each manually added game has its own editable `WINEPREFIX`. Existing library formats and settings remain under the XDG data directory. The primary project uses Rust and Slint; the Qt frontend is maintained separately in `estante-qt-legacy`.

## Evidence on Hand

Inferred repository evidence: `README.md`, `README.en.md`, `design/interface-spec.md`, `design/ui-inventory.md`, and the image and vector assets under `assets/` and `design/`. The repository documents product features and includes interface and brand material; it does not establish user research, testimonials, or customer claims.

## Product Principles

- Inferred: Keep games from different sources discoverable in one library.
- Inferred: Support both keyboard and controller use.
- Inferred: Preserve imported games' existing launchers.
- Inferred: Keep launch configuration for manually added Windows games explicit and user-controlled.
