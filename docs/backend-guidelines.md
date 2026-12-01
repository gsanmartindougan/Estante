# Backend guidelines

These guidelines cover Rust network and media integrations in Estante's
desktop application. They do not describe a server API.

## Ownership and flow

- Keep provider search, response mapping, download validation, and image decoding
  in `rust/src/artwork.rs`.
- Keep UI event wiring and background-thread dispatch in
  `rust/src/slint_ui/window/artwork_callbacks.rs`; keep provider choices and
  localization in `rust/ui/list.slint`.
- Reuse `ArtworkOption` and the existing preview/download flow instead of
  creating provider-specific UI pipelines.

## Network and input handling

- Use the existing cancellable `curl` helper for remote requests and parse JSON
  with `serde_json`. Keep network work off the UI thread.
- Encode user query text with the existing URL encoder. Treat provider responses
  as untrusted: validate required fields, identifiers, HTTPS hosts, and decoded
  image data before storing or previewing it.
- Allow image and thumbnail hosts explicitly in `artwork_bytes`; do not let a
  provider response choose arbitrary download hosts.
- Preserve provider-specific safe defaults. Wallhaven search uses SFW results,
  general category, 16:9 ratio, and at least 1920×1080; it needs no API key for
  this public search. Never put credentials in logs.
- Surface HTTP, JSON, cancellation, and image-decoding failures through the
  existing provider error path. Do not add a dependency when the shared helper
  already covers the request.

## Verification and documentation

- Run `git diff --check` and the release build:
  `cargo build --offline --locked --release --manifest-path rust/Cargo.toml`.
- Update `docs/backend-manual.md` when provider functions or their behavior
  change. The manual identifies its coverage instead of implying it documents
  every part of the application.
