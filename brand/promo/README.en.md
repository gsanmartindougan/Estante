# Estante · Promotional media

Refreshed 7 December 2026 from the current Release build.

## Video gallery

The package contains 40 silent MP4 clips: 10 topics in Spanish and English, each in landscape (1920 × 1080) and portrait (1080 × 1920). Each clip is 20 seconds, H.264, 24 fps, with burned-in captions and matching UTF-8 SRT/ASS captions.

The app footage is from the current Rust/Slint Release build, using a temporary copy of the user's real library. No FigCraft or interface mockups are used as app captures. Spanish and English library screens use their matching UI language; a few settings screens reused from the current application gallery remain in English in both caption sets. No game is launched and no import, download or purchase is performed.

The original scene files in `media/en/` and `media/es/` are actual full-window application screenshots and six-second still clips made from those images. They do not record mouse/keyboard interaction. The finished videos cut between four captured app screens, with opening/closing cards and captions. They demonstrate the current List and Grid modes; List's wheel can sit at the top, bottom, left or right. Carousel and Sense are not separate current modes.

## Files

- `media/<language>/`: source screenshot PNGs, six-second screenshot clips, capture notes and `recording.json`.
- `<language>/<format>/`: 40 final MP4s, matching SRT/ASS captions, poster JPGs and per-clip JSON manifests.
- `projects/<language>/<format>/`: clean `-base.mp4` masters and FilmCraft `.fcproj` projects with editable captions.
- `qa/`: representative frame grabs from the refreshed output.
- `../originals/estante-list-default*.png`: refreshed real List-view screenshots.
- `../../landing/estante-landing/public/`: refreshed List/Grid screenshots used by the English gallery.
- `../sources/promo_plan.py`: bilingual copy and scene order.
- `../sources/render_promos.py`: composition, encoding, checks and project caption sync.

## Rebuild and verification

Run `python3 brand/sources/render_promos.py --workers 2` from the repository root. This needs FFmpeg, Pillow and installed Noto Sans Regular/Bold fonts. When FilmCraft CLI is available, the renderer also rebuilds native projects; otherwise it updates existing project captions and media size metadata while keeping their relative master paths.

The renderer fully decodes every final MP4 and checks duration, dimensions, frame rate and absence of audio. The project keeps the clean master next to each `.fcproj`. This package is not platform-specific compliance certification and nothing has been published.
