use super::*;

pub(super) fn load_previews(
    window: slint::Weak<ListWindow>,
    request: ArtworkRequest,
    options: Vec<ArtworkOption>,
    cancelled: Arc<AtomicBool>,
) {
    for worker in 0..8 {
        let pending = options
            .iter()
            .cloned()
            .enumerate()
            .skip(worker)
            .step_by(8)
            .collect::<Vec<_>>();
        let weak = window.clone();
        let request = request.clone();
        let cancelled = cancelled.clone();
        thread::spawn(move || {
            for (index, option) in pending {
                if cancelled.load(std::sync::atomic::Ordering::Relaxed) {
                    break;
                }
                let result = crate::artwork::preview(&option, Some(&cancelled));
                let weak = weak.clone();
                let request = request.clone();
                let cancelled = cancelled.clone();
                let _ = slint::invoke_from_event_loop(move || {
                    let Some(window) = weak.upgrade() else {
                        return;
                    };
                    if cancelled.load(std::sync::atomic::Ordering::Relaxed)
                        || !request.matches(&window)
                    {
                        cancelled.store(true, std::sync::atomic::Ordering::Relaxed);
                        return;
                    }
                    if let Ok(pixels) = result {
                        let model = window.get_artwork_results();
                        if let Some(mut row) = model.row_data(index) {
                            row.preview =
                                Image::from_rgba8(slint::SharedPixelBuffer::clone_from_slice(
                                    pixels.as_raw(),
                                    pixels.width(),
                                    pixels.height(),
                                ));
                            model.set_row_data(index, row);
                        }
                    }
                });
            }
        });
    }
}

#[derive(Clone)]
pub(super) struct ArtworkRequest {
    pub(super) serial: i32,
    pub(super) game: String,
    pub(super) provider: String,
    pub(super) field: String,
    pub(super) query: String,
}

impl ArtworkRequest {
    pub(super) fn start(window: &ListWindow) -> Option<Self> {
        if !window.get_showing_artwork() || window.get_edit_id().is_empty() {
            return None;
        }
        let serial = window.get_artwork_request_serial().wrapping_add(1);
        window.set_artwork_request_serial(serial);
        Some(Self {
            serial,
            game: window.get_edit_id().to_string(),
            provider: window.get_artwork_provider().to_string(),
            field: window.get_artwork_field().to_string(),
            query: window.get_artwork_query().to_string(),
        })
    }

    pub(super) fn matches(&self, window: &ListWindow) -> bool {
        window.get_showing_artwork()
            && self.serial == window.get_artwork_request_serial()
            && self.game == window.get_edit_id().as_str()
            && self.provider == window.get_artwork_provider().as_str()
            && self.field == window.get_artwork_field().as_str()
            && self.query == window.get_artwork_query().as_str()
    }
}

pub(super) fn scan_import_provider(
    library: &mut Library,
    provider: &str,
    cancel: &AtomicBool,
) -> Result<(usize, usize), String> {
    let providers: &[&str] = match provider {
        "steam" => &["steam"],
        "faugus" => &["faugus"],
        "heroic" => &["heroic"],
        "recomp" => &["recomp"],
        "all" => &["steam", "faugus", "heroic", "recomp"],
        _ => return Err("Origen no válido.".into()),
    };
    let mut result = (0usize, 0usize);
    for source in providers {
        if cancel.load(Ordering::Acquire) {
            break;
        }
        let (added, total) = match *source {
            "steam" => library.scan_steam(),
            "faugus" => library.scan_faugus(),
            "heroic" => library.scan_heroic(),
            _ => library.scan_recomp(),
        }
        .map_err(|error| error.to_string())?;
        result.0 += added;
        result.1 += total;
    }
    if providers.contains(&"heroic") {
        let mut artwork_updates = Vec::new();
        for game in library
            .games()
            .into_iter()
            .filter(|game| game.kind() == "heroic")
        {
            if cancel.load(Ordering::Acquire) {
                break;
            }
            let Some(artwork) = game.data().get("heroic_artwork").and_then(Value::as_object) else {
                continue;
            };
            let mut updated = Map::new();
            for field in ["cover", "square_cover", "banner", "logo"] {
                if game.field(field).is_some_and(|path| !path.is_empty()) {
                    continue;
                }
                let Some(url) = artwork.get(field).and_then(Value::as_str) else {
                    continue;
                };
                if let Ok(path) = crate::artwork::download_custom(
                    url,
                    &library.data_dir().join("covers"),
                    &format!("{}-{field}", game.id()),
                    Some(cancel),
                ) {
                    updated.insert(field.to_owned(), Value::String(path));
                }
            }
            if !updated.is_empty() {
                artwork_updates.push((game.id().to_owned(), updated));
            }
        }
        if !artwork_updates.is_empty() {
            library
                .update_games(&artwork_updates)
                .map_err(|error| error.to_string())?;
        }
    }
    Ok(result)
}

pub(super) struct ArtworkBrowserEntry {
    pub(super) name: String,
    pub(super) path: String,
    pub(super) directory: bool,
}

pub(super) fn load_artwork_browser_items(
    folder: &std::path::Path,
) -> Result<Vec<ArtworkBrowserEntry>, String> {
    let mut items = Vec::new();
    for entry in std::fs::read_dir(folder).map_err(|error| error.to_string())? {
        let Ok(entry) = entry else {
            continue;
        };
        let name = entry.file_name().to_string_lossy().into_owned();
        if name.starts_with('.') {
            continue;
        }
        let path = entry.path();
        let Ok(metadata) = entry.metadata() else {
            continue;
        };
        let directory = metadata.is_dir();
        if !directory
            && !matches!(
                path.extension()
                    .and_then(|extension| extension.to_str())
                    .map(str::to_ascii_lowercase)
                    .as_deref(),
                Some(
                    "bmp"
                        | "cur"
                        | "gif"
                        | "icns"
                        | "ico"
                        | "jfif"
                        | "jpg"
                        | "jpeg"
                        | "pbm"
                        | "pgm"
                        | "png"
                        | "ppm"
                        | "svg"
                        | "svgz"
                        | "tga"
                        | "tif"
                        | "tiff"
                        | "wbmp"
                        | "webp"
                        | "xbm"
                        | "xpm"
                )
            )
        {
            continue;
        }
        items.push(ArtworkBrowserEntry {
            name,
            path: path.to_string_lossy().into_owned(),
            directory,
        });
    }
    items.sort_by(|left, right| {
        right
            .directory
            .cmp(&left.directory)
            .then_with(|| left.name.to_lowercase().cmp(&right.name.to_lowercase()))
    });
    Ok(items)
}

pub(super) fn load_new_game_browser_items(
    folder: &std::path::Path,
    use_umu: bool,
) -> Result<Vec<ArtworkBrowserEntry>, String> {
    let mut items = Vec::new();
    for entry in std::fs::read_dir(folder).map_err(|error| error.to_string())? {
        let Ok(entry) = entry else {
            continue;
        };
        let name = entry.file_name().to_string_lossy().into_owned();
        if name.starts_with('.') {
            continue;
        }
        let path = entry.path();
        let Ok(metadata) = entry.metadata() else {
            continue;
        };
        let directory = metadata.is_dir();
        let extension = path
            .extension()
            .and_then(|extension| extension.to_str())
            .map(str::to_ascii_lowercase);
        let supported = if use_umu {
            extension.as_deref() == Some("exe")
        } else {
            matches!(extension.as_deref(), Some("sh" | "appimage"))
        };
        if !directory && !supported {
            continue;
        }
        items.push(ArtworkBrowserEntry {
            name,
            path: path.to_string_lossy().into_owned(),
            directory,
        });
    }
    items.sort_by(|left, right| {
        right
            .directory
            .cmp(&left.directory)
            .then_with(|| left.name.to_lowercase().cmp(&right.name.to_lowercase()))
    });
    Ok(items)
}

pub(super) fn group_artwork_browser_items(
    items: Vec<ArtworkBrowserItem>,
    columns: usize,
) -> Vec<ArtworkBrowserRow> {
    items
        .chunks(columns.clamp(2, 3))
        .map(|items| ArtworkBrowserRow {
            items: ModelRc::new(VecModel::from(items.to_vec())),
        })
        .collect()
}

pub(super) fn flatten_artwork_browser_rows(
    rows: &ModelRc<ArtworkBrowserRow>,
) -> Vec<ArtworkBrowserItem> {
    (0..rows.row_count())
        .filter_map(|index| rows.row_data(index))
        .flat_map(|row| {
            (0..row.items.row_count()).filter_map(move |index| row.items.row_data(index))
        })
        .collect()
}
