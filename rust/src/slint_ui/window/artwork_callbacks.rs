use super::super::*;

fn load_appended_previews(
    window: slint::Weak<ListWindow>,
    request: ArtworkRequest,
    options: Vec<ArtworkOption>,
    offset: usize,
    cancelled: Arc<AtomicBool>,
) {
    for (index, option) in options.into_iter().enumerate() {
        let weak = window.clone();
        let request = request.clone();
        let cancelled = cancelled.clone();
        thread::spawn(move || {
            let result = crate::artwork::preview(&option, Some(&cancelled));
            let _ = slint::invoke_from_event_loop(move || {
                let Some(window) = weak.upgrade() else {
                    return;
                };
                if cancelled.load(Ordering::Relaxed) || !request.matches(&window) {
                    return;
                }
                if let Ok(pixels) = result {
                    let model = window.get_artwork_results();
                    if let Some(mut row) = model.row_data(offset + index) {
                        row.preview =
                            Image::from_rgba8(slint::SharedPixelBuffer::clone_from_slice(
                                pixels.as_raw(),
                                pixels.width(),
                                pixels.height(),
                            ));
                        model.set_row_data(offset + index, row);
                    }
                }
            });
        });
    }
}

pub(super) fn register_artwork_callbacks(
    window: &ListWindow,
    library: &Library,
    settings: Rc<RefCell<Value>>,
) {
    let artwork_options = Arc::new(Mutex::new(Vec::<ArtworkOption>::new()));
    let metadata_options = Arc::new(Mutex::new(Vec::<MetadataOption>::new()));
    let active_artwork_cancellation = Rc::new(RefCell::new(None::<Arc<AtomicBool>>));
    let active_for_cancel = active_artwork_cancellation.clone();
    let artwork_for_cancel = artwork_options.clone();
    let metadata_for_cancel = metadata_options.clone();
    window.on_cancel_artwork_search(move || {
        if let Some(cancelled) = active_for_cancel.borrow_mut().take() {
            cancelled.store(true, Ordering::Relaxed);
        }
        *artwork_for_cancel.lock().unwrap() = Vec::new();
        *metadata_for_cancel.lock().unwrap() = Vec::new();
    });
    let settings_for_artwork = settings.clone();
    let weak_for_artwork_search = window.as_weak();
    let options_for_artwork_search = artwork_options.clone();
    let active_for_search = active_artwork_cancellation.clone();
    let weak_for_browser_columns = window.as_weak();
    window.on_artwork_browser_columns_changed(move |columns| {
        if !matches!(columns, 2 | 3) {
            return;
        }
        let Some(window) = weak_for_browser_columns.upgrade() else {
            return;
        };
        if window.get_artwork_browser_columns() == columns {
            return;
        }
        let items = flatten_artwork_browser_rows(&window.get_artwork_browser_rows());
        window.set_artwork_browser_columns(columns);
        window.set_artwork_browser_rows(ModelRc::new(VecModel::from(group_artwork_browser_items(
            items,
            columns as usize,
        ))));
        window.set_artwork_browser_focus_serial(
            window.get_artwork_browser_focus_serial().wrapping_add(1),
        );
    });
    let artwork_browser_history = Rc::new(RefCell::new(HashMap::<String, i32>::new()));
    let weak_for_browse_artwork = window.as_weak();
    let artwork_browser_history_for_browse = artwork_browser_history.clone();
    window.on_browse_artwork_folder(move |folder| {
        let Some(window) = weak_for_browse_artwork.upgrade() else {
            return;
        };
        let path = expand_user_path(folder.trim());
        let path = match path.canonicalize() {
            Ok(path) if path.is_dir() => path,
            Ok(_) => {
                set_status(
                    &window,
                    "La ruta no es una carpeta.",
                    "The path is not a folder.",
                );
                return;
            }
            Err(error) => {
                set_status_error(
                    &window,
                    "No se pudo abrir la carpeta: ",
                    "Could not open folder: ",
                    error,
                );
                return;
            }
        };
        let path_text = path.to_string_lossy().into_owned();
        if window.get_artwork_browsing() {
            let previous = window.get_artwork_folder().to_string();
            let index = window.get_artwork_browser_focus_index();
            if !previous.is_empty() && index >= 0 {
                artwork_browser_history_for_browse
                    .borrow_mut()
                    .insert(previous, index);
            }
        }
        let restored_index = artwork_browser_history_for_browse
            .borrow()
            .get(&path_text)
            .copied()
            .unwrap_or(0);
        window.set_artwork_folder(path_text.clone().into());
        window.set_artwork_parent_folder(
            path.parent()
                .filter(|parent| *parent != path)
                .map(|parent| parent.to_string_lossy().into_owned())
                .unwrap_or_default()
                .into(),
        );
        window.set_artwork_browser_selected_path("".into());
        window.set_artwork_browser_selected_name("".into());
        window.set_artwork_browser_selected_info("".into());
        window.set_artwork_browser_selected_error("".into());
        window.set_artwork_browser_selected_valid(false);
        window.set_artwork_browser_selected_preview(Image::default());
        window.set_artwork_browser_rows(ModelRc::new(VecModel::from(
            Vec::<ArtworkBrowserRow>::new(),
        )));
        window.set_artwork_browser_item_count(0);
        window.set_artwork_browser_focus_index(-1);
        window.set_artwork_browser_focus_serial(
            window.get_artwork_browser_focus_serial().wrapping_add(1),
        );
        window.set_artwork_browser_toolbar_focus_index(-1);
        window.set_artwork_browser_toolbar_focus_serial(
            window
                .get_artwork_browser_toolbar_focus_serial()
                .wrapping_add(1),
        );
        set_status(&window, "Leyendo carpeta…", "Reading folder…");
        let new_game_path_mode = window.get_umu_directory_picker_target() == "new-game-path";
        let new_game_uses_umu = window.get_new_game_use_umu();
        let weak = weak_for_browse_artwork.clone();
        thread::spawn(move || {
            let result = if new_game_path_mode {
                load_new_game_browser_items(&path, new_game_uses_umu)
            } else {
                load_artwork_browser_items(&path)
            };
            let _ = slint::invoke_from_event_loop(move || {
                if let Some(window) = weak.upgrade() {
                    if !window.get_artwork_browsing()
                        || window.get_artwork_folder().as_str() != path_text
                    {
                        return;
                    }
                    match result {
                        Ok(items) => {
                            let first = if items.is_empty() {
                                -1
                            } else {
                                restored_index.clamp(0, items.len() as i32 - 1)
                            };
                            window.set_artwork_browser_item_count(items.len() as i32);
                            let selected = (!new_game_path_mode)
                                .then(|| {
                                    usize::try_from(first)
                                        .ok()
                                        .and_then(|index| items.get(index))
                                        .filter(|item| !item.directory)
                                        .map(|item| (item.path.clone(), item.name.clone()))
                                })
                                .flatten();
                            let items = items
                                .into_iter()
                                .map(|item| ArtworkBrowserItem {
                                    name: item.name.into(),
                                    path: item.path.into(),
                                    directory: item.directory,
                                    preview: Image::default(),
                                    preview_loaded: false,
                                    preview_requested: false,
                                })
                                .collect::<Vec<_>>();
                            let rows = group_artwork_browser_items(
                                items,
                                window.get_artwork_browser_columns() as usize,
                            );
                            window.set_artwork_browser_rows(ModelRc::new(VecModel::from(rows)));
                            window.set_artwork_browser_focus_index(first);
                            window.set_artwork_browser_focus_serial(
                                window.get_artwork_browser_focus_serial().wrapping_add(1),
                            );
                            if let Some((path, name)) = selected {
                                window.set_artwork_browser_selected_path(path.clone().into());
                                window.set_artwork_browser_selected_name(name.into());
                                window.invoke_request_artwork_detail(path.into());
                            }
                            set_status(&window, "", "");
                        }
                        Err(error) => set_status_error(
                            &window,
                            "No se pudo leer la carpeta: ",
                            "Could not read folder: ",
                            error,
                        ),
                    }
                }
            });
        });
    });
    let weak_for_artwork_preview = window.as_weak();
    window.on_request_artwork_preview(move |index, path| {
        let Some(window) = weak_for_artwork_preview.upgrade() else {
            return;
        };
        let index = index as usize;
        let columns = window.get_artwork_browser_columns().max(1) as usize;
        let rows = window.get_artwork_browser_rows();
        let row_index = index / columns;
        let column_index = index % columns;
        let Some(row) = rows.row_data(row_index) else {
            return;
        };
        let Some(mut item) = row.items.row_data(column_index) else {
            return;
        };
        if item.path != path || item.directory || item.preview_requested || item.preview_loaded {
            return;
        }
        item.preview_requested = true;
        row.items.set_row_data(column_index, item);
        rows.set_row_data(row_index, row);
        let folder = window.get_artwork_folder().to_string();
        let path_text = path.to_string();
        let path = PathBuf::from(path.as_str());
        let weak = weak_for_artwork_preview.clone();
        thread::spawn(move || {
            let preview = decode_image(&path).ok().map(|image| {
                let image = image.thumbnail(200, 130).into_rgba8();
                let (width, height) = image.dimensions();
                (image.into_raw(), width, height)
            });
            let _ = slint::invoke_from_event_loop(move || {
                let Some(window) = weak.upgrade() else {
                    return;
                };
                if !window.get_artwork_browsing() || window.get_artwork_folder().as_str() != folder
                {
                    return;
                }
                let columns = window.get_artwork_browser_columns().max(1) as usize;
                let rows = window.get_artwork_browser_rows();
                let row_index = index / columns;
                let column_index = index % columns;
                let Some(row) = rows.row_data(row_index) else {
                    return;
                };
                let Some(mut item) = row.items.row_data(column_index) else {
                    return;
                };
                if item.path != path_text {
                    return;
                }
                item.preview_requested = false;
                if let Some((pixels, width, height)) = preview {
                    item.preview = Image::from_rgba8(
                        slint::SharedPixelBuffer::<slint::Rgba8Pixel>::clone_from_slice(
                            &pixels, width, height,
                        ),
                    );
                    item.preview_loaded = true;
                }
                row.items.set_row_data(column_index, item);
                rows.set_row_data(row_index, row);
            });
        });
    });
    let weak_for_editor_image_preview = window.as_weak();
    window.on_request_editor_image_preview(move |field, path| {
        let Some(window) = weak_for_editor_image_preview.upgrade() else {
            return;
        };
        let field = field.to_string();
        let path_text = path.to_string();
        if path_text.is_empty() {
            match field.as_str() {
                "cover" => window.set_edit_cover_preview(Image::default()),
                "banner" => window.set_edit_banner_preview(Image::default()),
                "banner_secondary" => window.set_edit_secondary_preview(Image::default()),
                _ => {}
            }
            return;
        }
        let path = PathBuf::from(&path_text);
        let weak = weak_for_editor_image_preview.clone();
        thread::spawn(move || {
            let (width, height) = if field == "cover" {
                (480, 720)
            } else {
                (560, 315)
            };
            let preview = decode_image(&path).ok().map(|decoded| {
                let pixels = decoded.thumbnail(width, height).into_rgba8();
                let (width, height) = pixels.dimensions();
                (pixels.into_raw(), width, height)
            });
            let _ = slint::invoke_from_event_loop(move || {
                let Some(window) = weak.upgrade() else {
                    return;
                };
                let current_path = match field.as_str() {
                    "cover" => {
                        let cover = window.get_edit_cover();
                        if cover.is_empty() {
                            window.get_edit_square_cover()
                        } else {
                            cover
                        }
                    }
                    "banner" => window.get_edit_banner(),
                    "banner_secondary" => window.get_edit_secondary_background(),
                    _ => return,
                };
                if current_path.as_str() != path_text {
                    return;
                }
                let image = preview
                    .map(|(pixels, width, height)| {
                        Image::from_rgba8(
                            slint::SharedPixelBuffer::<slint::Rgba8Pixel>::clone_from_slice(
                                &pixels, width, height,
                            ),
                        )
                    })
                    .unwrap_or_default();
                match field.as_str() {
                    "cover" => window.set_edit_cover_preview(image),
                    "banner" => window.set_edit_banner_preview(image),
                    "banner_secondary" => window.set_edit_secondary_preview(image),
                    _ => {}
                }
            });
        });
    });
    let weak_for_square_crop_preview = window.as_weak();
    window.on_request_square_crop_preview(move |source_text, position| {
        let Some(window) = weak_for_square_crop_preview.upgrade() else {
            return;
        };
        let source = expand_user_path(source_text.trim());
        if !source.is_file() {
            window.set_square_crop_preview(Image::default());
            return;
        }
        let source_text = source_text.to_string();
        let game = window.get_edit_id().to_string();
        let serial = window.get_square_crop_preview_serial().wrapping_add(1);
        window.set_square_crop_preview_serial(serial);
        window.set_square_crop_preview(Image::default());
        let weak = weak_for_square_crop_preview.clone();
        thread::spawn(move || {
            let result = crate::artwork::square_crop_preview(
                &source,
                position.clamp(0, 100) as u8,
            );
            let _ = slint::invoke_from_event_loop(move || {
                let Some(window) = weak.upgrade() else {
                    return;
                };
                if window.get_square_crop_preview_serial() != serial
                    || window.get_edit_id().as_str() != game
                    || window.get_edit_cover().as_str() != source_text
                    || window.get_editor_page() != "square-crop"
                {
                    return;
                }
                match result {
                    Ok(pixels) => window.set_square_crop_preview(Image::from_rgba8(
                        slint::SharedPixelBuffer::clone_from_slice(
                            pixels.as_raw(),
                            pixels.width(),
                            pixels.height(),
                        ),
                    )),
                    Err(error) => window.set_save_message(error.into()),
                }
            });
        });
    });
    let artwork_cache_for_square_crop = library.artwork_cache_dir();
    let weak_for_square_crop = window.as_weak();
    window.on_create_square_cover(move || {
        let Some(window) = weak_for_square_crop.upgrade() else {
            return;
        };
        if window.get_square_cover_cropping() {
            return;
        }
        let original_source = window.get_edit_cover().to_string();
        let source = expand_user_path(original_source.trim());
        if !source.is_file() {
            set_status(
                &window,
                "Selecciona primero una portada vertical válida.",
                "Choose a valid portrait cover first.",
            );
            return;
        }
        let game = window.get_edit_id().to_string();
        let position = window.get_square_crop_position().clamp(0, 100) as u8;
        let serial = window.get_square_crop_operation_serial().wrapping_add(1);
        window.set_square_crop_operation_serial(serial);
        window.set_square_cover_cropping(true);
        let cache = artwork_cache_for_square_crop.clone();
        let weak = weak_for_square_crop.clone();
        thread::spawn(move || {
            let result = crate::artwork::create_square_cover(&source, &cache, position);
            let _ = slint::invoke_from_event_loop(move || {
                let Some(window) = weak.upgrade() else {
                    return;
                };
                if window.get_square_crop_operation_serial() != serial {
                    return;
                }
                window.set_square_cover_cropping(false);
                if window.get_edit_id().as_str() != game
                    || window.get_edit_cover().as_str() != original_source
                    || window.get_editor_page() != "square-crop"
                {
                    return;
                }
                match result {
                    Ok(path) => {
                        set_artwork_path(&window, "square_cover", &path);
                        window.set_square_crop_preview(Image::default());
                        window.set_editor_page("overview".into());
                        window.set_save_message("".into());
                    }
                    Err(error) => set_status_error(
                        &window,
                        "No se pudo crear la cover cuadrada: ",
                        "Could not create the square cover: ",
                        error,
                    ),
                }
            });
        });
    });
    let weak_for_artwork_detail = window.as_weak();
    window.on_request_artwork_detail(move |path| {
        let Some(window) = weak_for_artwork_detail.upgrade() else {
            return;
        };
        if window.get_artwork_browser_selected_path() != path {
            return;
        }
        window.set_artwork_browser_selected_info("".into());
        window.set_artwork_browser_selected_error("".into());
        window.set_artwork_browser_selected_valid(false);
        window.set_artwork_browser_selected_preview(Image::default());
        let folder = window.get_artwork_folder().to_string();
        let english = window.get_english_ui();
        let path_text = path.to_string();
        let path = PathBuf::from(path.as_str());
        let weak = weak_for_artwork_detail.clone();
        thread::spawn(move || {
            let (preview, info, error) = match decode_image(&path) {
                Ok(decoded) => {
                    let bytes = std::fs::metadata(&path)
                        .map(|metadata| metadata.len())
                        .unwrap_or(0);
                    let info = format!(
                        "{} × {} px\n{:.1} KiB",
                        decoded.width(),
                        decoded.height(),
                        bytes as f64 / 1024.0
                    );
                    let image = decoded.thumbnail(560, 440).into_rgba8();
                    let (width, height) = image.dimensions();
                    (Some((image.into_raw(), width, height)), info, String::new())
                }
                Err(_) => (
                    None,
                    String::new(),
                    if english {
                        "No preview available for this image.".to_owned()
                    } else {
                        "No hay vista previa para esta imagen.".to_owned()
                    },
                ),
            };
            let _ = slint::invoke_from_event_loop(move || {
                let Some(window) = weak.upgrade() else {
                    return;
                };
                let valid = preview.is_some();
                if window.get_artwork_browsing()
                    && window.get_artwork_folder().as_str() == folder
                    && window.get_artwork_browser_selected_path() == path_text
                {
                    window.set_artwork_browser_selected_preview(
                        preview
                            .map(|(pixels, width, height)| {
                                Image::from_rgba8(
                                    slint::SharedPixelBuffer::<slint::Rgba8Pixel>::clone_from_slice(
                                        &pixels, width, height,
                                    ),
                                )
                            })
                            .unwrap_or_default(),
                    );
                    window.set_artwork_browser_selected_info(info.into());
                    window.set_artwork_browser_selected_error(error.into());
                    window.set_artwork_browser_selected_valid(valid);
                }
            });
        });
    });
    let artwork_cache_for_import = library.artwork_cache_dir();
    let weak_for_import_artwork = window.as_weak();
    let active_for_import_artwork = active_artwork_cancellation.clone();
    window.on_import_artwork(move || {
        let Some(window) = weak_for_import_artwork.upgrade() else {
            return;
        };
        if window.get_picking_category_icon() {
            window.set_icon_path(window.get_artwork_browser_selected_path());
            window.invoke_close_artwork_browser();
            return;
        }
        if window.get_artwork_importing() {
            return;
        }
        let Some(request) = ArtworkRequest::start(&window) else {
            return;
        };
        let location = window.get_artwork_location().trim().to_owned();
        if location.is_empty() {
            return;
        }
        let field = request.field.clone();
        let path = expand_user_path(&location);
        let is_url = location.starts_with("http://") || location.starts_with("https://");
        let cache = artwork_cache_for_import.clone();
        let identity = format!("{}-{field}-{location}", request.game);
        let weak = weak_for_import_artwork.clone();
        let cancelled = Arc::new(AtomicBool::new(false));
        if let Some(previous) = active_for_import_artwork
            .borrow_mut()
            .replace(cancelled.clone())
        {
            previous.store(true, Ordering::Relaxed);
        }
        let cancelled_for_worker = cancelled.clone();
        window.set_artwork_importing(true);
        set_status(&window, "Importando imagen…", "Importing image…");
        thread::spawn(move || {
            let result = if is_url {
                crate::artwork::download_custom(
                    &location,
                    &cache,
                    &identity,
                    Some(&cancelled_for_worker),
                )
            } else {
                crate::artwork::import_local(&path, &cache)
            };
            let cancelled_for_event = cancelled_for_worker.clone();
            let _ = slint::invoke_from_event_loop(move || {
                if let Some(window) = weak.upgrade() {
                    if window.get_artwork_request_serial() == request.serial {
                        window.set_artwork_importing(false);
                    }
                    if cancelled_for_event.load(Ordering::Relaxed) || !request.matches(&window) {
                        return;
                    }
                    match result {
                        Ok(path) => {
                            set_artwork_path(&window, &field, &path);
                            window.set_artwork_location("".into());
                            window.set_showing_artwork(false);
                            window.set_showing_editor(true);
                            window.set_save_message("".into());
                        }
                        Err(error) => set_status_error(
                            &window,
                            "No se pudo importar la imagen: ",
                            "Could not import image: ",
                            error,
                        ),
                    }
                }
            });
        });
    });
    let weak_for_clear_artwork = window.as_weak();
    window.on_clear_artwork(move |field| {
        let Some(window) = weak_for_clear_artwork.upgrade() else {
            return;
        };
        if window.get_artwork_importing()
            || window.get_edit_id().is_empty()
            || !matches!(
                field.as_str(),
                "cover" | "square_cover" | "logo" | "banner" | "banner_secondary"
            )
        {
            return;
        }
        set_artwork_path(&window, &field, "");
        window.set_showing_artwork(false);
        window.set_showing_editor(true);
        window.set_save_message("".into());
    });
    let weak_for_swap_edit_backgrounds = window.as_weak();
    window.on_swap_edit_backgrounds(move || {
        let Some(window) = weak_for_swap_edit_backgrounds.upgrade() else {
            return;
        };
        if window.get_artwork_importing()
            || window.get_edit_id().is_empty()
            || window.get_edit_banner().is_empty()
            || window.get_edit_secondary_background().is_empty()
        {
            return;
        }
        let banner = window.get_edit_banner();
        let secondary = window.get_edit_secondary_background();
        window.set_edit_banner(secondary);
        window.set_edit_secondary_background(banner);
        window.set_showing_artwork(false);
        window.set_showing_editor(true);
        window.set_save_message("".into());
    });
    window.on_search_artwork(move |provider, query, field, page| {
        let Some(window) = weak_for_artwork_search.upgrade() else {
            return;
        };
        let append = provider.as_str() == "wallhaven" && page > 1;
        let request = if append {
            Some(ArtworkRequest {
                serial: window.get_artwork_request_serial(),
                game: window.get_edit_id().to_string(),
                provider: provider.to_string(),
                field: field.to_string(),
                query: query.to_string(),
            })
        } else {
            ArtworkRequest::start(&window)
        };
        let Some(request) = request else {
            return;
        };
        let cancelled = if append {
            active_for_search
                .borrow()
                .clone()
                .unwrap_or_else(|| Arc::new(AtomicBool::new(false)))
        } else {
            if let Some(previous) = active_for_search.borrow_mut().take() {
                previous.store(true, Ordering::Relaxed);
            }
            Arc::new(AtomicBool::new(false))
        };
        *active_for_search.borrow_mut() = Some(cancelled.clone());
        let settings = settings_for_artwork.borrow().clone();
        let game_id = window.get_artwork_game_id().to_string();
        let weak = weak_for_artwork_search.clone();
        let options = options_for_artwork_search.clone();
        let offset = options.lock().unwrap().len();
        if let Some(window) = weak.upgrade() {
            set_status(
                &window,
                if append {
                    "Cargando más fondos…"
                } else {
                    "Buscando imágenes…"
                },
                if append {
                    "Loading more wallpapers…"
                } else {
                    "Searching for artwork…"
                },
            );
            window.set_artwork_page_loading(append);
            if !append {
                window.set_artwork_results(ModelRc::new(VecModel::from(Vec::<ArtworkRow>::new())));
                window.set_artwork_page(1);
                window.set_artwork_last_page(1);
                *options.lock().unwrap() = Vec::new();
            }
        }
        let cancelled_for_worker = cancelled.clone();
        thread::spawn(move || {
            let result = match provider.as_str() {
                "wallhaven" => crate::artwork::search_wallhaven(
                    &query,
                    page.max(1) as u32,
                    Some(&cancelled_for_worker),
                ),
                "steam" => crate::artwork::search_steam(&query, Some(&cancelled_for_worker))
                    .map(|rows| (rows, 0, 0)),
                "steamgriddb" => if !game_id.is_empty() {
                    crate::artwork::search_for_game(
                        settings
                            .get("steamgriddb_key")
                            .and_then(Value::as_str)
                            .unwrap_or_default(),
                        &game_id,
                        &field,
                        Some(&cancelled_for_worker),
                    )
                } else {
                    crate::artwork::search_games(
                        settings
                            .get("steamgriddb_key")
                            .and_then(Value::as_str)
                            .unwrap_or_default(),
                        &query,
                        Some(&cancelled_for_worker),
                    )
                }
                .map(|rows| (rows, 0, 0)),
                "igdb" => crate::artwork::search_igdb(
                    settings
                        .get("igdb_client_id")
                        .and_then(Value::as_str)
                        .unwrap_or_default(),
                    settings
                        .get("igdb_client_secret")
                        .and_then(Value::as_str)
                        .unwrap_or_default(),
                    &query,
                    Some(&cancelled_for_worker),
                )
                .map(|rows| (rows, 0, 0)),
                _ => crate::artwork::search(
                    settings
                        .get("steamgriddb_key")
                        .and_then(Value::as_str)
                        .unwrap_or_default(),
                    &query,
                    &field,
                    Some(&cancelled_for_worker),
                )
                .map(|rows| (rows, 0, 0)),
            };
            let cancelled_for_event = cancelled_for_worker.clone();
            let _ = slint::invoke_from_event_loop(move || {
                if let Some(window) = weak.upgrade() {
                    if cancelled_for_event.load(Ordering::Relaxed) || !request.matches(&window) {
                        cancelled_for_event.store(true, Ordering::Relaxed);
                        return;
                    }
                    match result {
                        Ok((found, current_page, last_page)) => {
                            window.set_artwork_page_loading(false);
                            window.set_artwork_page(if provider.as_str() == "wallhaven" {
                                current_page as i32
                            } else {
                                1
                            });
                            window.set_artwork_last_page(if provider.as_str() == "wallhaven" {
                                last_page as i32
                            } else {
                                1
                            });
                            if window.get_artwork_navigation_target() == 12
                                && (provider.as_str() != "wallhaven" || current_page >= last_page)
                            {
                                window.set_artwork_navigation_target(11);
                                window.set_artwork_navigation_serial(
                                    window.get_artwork_navigation_serial().wrapping_add(1),
                                );
                            }
                            let has_game_choices = found
                                .first()
                                .is_some_and(|option| option.provider == "steamgriddb-game");
                            let has_results = !found.is_empty();
                            let new_rows = found
                                .iter()
                                .map(|option| ArtworkRow {
                                    name: option.name.clone().into(),
                                    preview: Image::default(),
                                    game_choice: option.provider == "steamgriddb-game",
                                })
                                .collect::<Vec<_>>();
                            if append {
                                let model = window.get_artwork_results();
                                if let Some(rows) =
                                    model.as_any().downcast_ref::<VecModel<ArtworkRow>>()
                                {
                                    rows.extend(new_rows);
                                } else {
                                    let mut rows = (0..model.row_count())
                                        .filter_map(|index| model.row_data(index))
                                        .collect::<Vec<_>>();
                                    rows.extend(new_rows);
                                    window.set_artwork_results(ModelRc::new(VecModel::from(rows)));
                                }
                            } else {
                                window.set_artwork_results(ModelRc::new(VecModel::from(new_rows)));
                            }
                            if found
                                .first()
                                .is_none_or(|option| option.provider != "steamgriddb-game")
                            {
                                if append {
                                    load_appended_previews(
                                        window.as_weak(),
                                        request.clone(),
                                        found.clone(),
                                        offset,
                                        cancelled_for_event.clone(),
                                    );
                                } else {
                                    load_previews(
                                        window.as_weak(),
                                        request.clone(),
                                        found.clone(),
                                        cancelled_for_event.clone(),
                                    );
                                }
                            }
                            if append {
                                options.lock().unwrap().extend(found);
                            } else {
                                *options.lock().unwrap() = found;
                            }
                            window.set_artwork_results_focus_index(if has_results && !append {
                                0
                            } else {
                                -1
                            });
                            if !append {
                                window.set_artwork_results_focus_serial(
                                    window.get_artwork_results_focus_serial().wrapping_add(1),
                                );
                            }
                            if !has_results && !append {
                                set_status(
                                    &window,
                                    "No se encontraron resultados.",
                                    "No results found.",
                                );
                            } else if has_game_choices {
                                set_status(
                                    &window,
                                    "Selecciona un juego para buscar sus imágenes.",
                                    "Select a game to find its artwork.",
                                );
                            } else {
                                set_status(
                                    &window,
                                    "Selecciona una imagen para cargarla en el editor.",
                                    "Select an image to load into the editor.",
                                );
                            }
                        }
                        Err(error) => {
                            window.set_artwork_page_loading(false);
                            if !append {
                                *options.lock().unwrap() = Vec::new();
                            }
                            window.set_save_message(localize_provider_error(&window, error).into());
                        }
                    }
                }
            });
        });
    });
    let options_for_choose = artwork_options.clone();
    let active_for_choose = active_artwork_cancellation.clone();
    let weak_for_choose = window.as_weak();
    let weak_for_choose_field = window.as_weak();
    let artwork_cache = library.artwork_cache_dir();
    window.on_choose_artwork(move |index| {
        let Some(window) = weak_for_choose.upgrade() else {
            return;
        };
        if index < 0 || index as usize >= window.get_artwork_results().row_count() {
            return;
        }
        if let Some(cancelled) = active_for_choose.borrow_mut().take() {
            cancelled.store(true, Ordering::Relaxed);
        }
        let Some(request) = ArtworkRequest::start(&window) else {
            return;
        };
        let Some(option) = options_for_choose
            .lock()
            .unwrap()
            .get(index.max(0) as usize)
            .cloned()
        else {
            return;
        };
        let field = weak_for_choose_field
            .upgrade()
            .map(|window| window.get_artwork_field().to_string())
            .unwrap_or_default();
        if option.provider == "steamgriddb-game" {
            window.set_artwork_game_id(option.game_id.into());
            window.invoke_search_artwork(
                "steamgriddb".into(),
                window.get_artwork_query(),
                field.into(),
                1,
            );
            return;
        }
        let cancelled = Arc::new(AtomicBool::new(false));
        *active_for_choose.borrow_mut() = Some(cancelled.clone());
        let cancelled_for_worker = cancelled.clone();
        let weak = weak_for_choose.clone();
        let root = artwork_cache.clone();
        thread::spawn(move || {
            let result = crate::artwork::download(&option, &root, Some(&cancelled_for_worker));
            let cancelled_for_event = cancelled_for_worker.clone();
            let _ = slint::invoke_from_event_loop(move || {
                if let Some(window) = weak.upgrade() {
                    if cancelled_for_event.load(Ordering::Relaxed) || !request.matches(&window) {
                        cancelled_for_event.store(true, Ordering::Relaxed);
                        return;
                    }
                    match result {
                        Ok(path) => {
                            set_artwork_path(&window, &field, &path);
                            window.set_showing_artwork(false);
                            window.set_showing_editor(true);
                            window.set_save_message("".into());
                        }
                        Err(error) => {
                            window.set_save_message(localize_provider_error(&window, error).into())
                        }
                    }
                }
            });
        });
    });
    let metadata_options_for_search = metadata_options.clone();
    let weak_for_metadata_search = window.as_weak();
    window.on_search_metadata(move |provider, query| {
        let Some(window) = weak_for_metadata_search.upgrade() else {
            return;
        };
        let Some(request) = ArtworkRequest::start(&window) else {
            return;
        };
        let weak = weak_for_metadata_search.clone();
        let options = metadata_options_for_search.clone();
        let language = language_code(window.get_language().as_str()).to_owned();
        if let Some(window) = weak.upgrade() {
            set_status(&window, "Buscando ficha…", "Searching for metadata…");
            window.set_artwork_results(ModelRc::new(VecModel::from(Vec::<ArtworkRow>::new())));
        }
        thread::spawn(move || {
            let result = if provider == "steam-metadata" {
                crate::metadata::steam_search(&query)
            } else {
                crate::metadata::wikidata_search(&query, &language)
            };
            let _ = slint::invoke_from_event_loop(move || {
                if let Some(window) = weak.upgrade() {
                    if !request.matches(&window) {
                        return;
                    }
                    match result {
                        Ok(found) => {
                            let rows = found
                                .iter()
                                .map(|option| ArtworkRow {
                                    name: format!("{} · {}", option.name, option.description)
                                        .into(),
                                    preview: Image::default(),
                                    game_choice: false,
                                })
                                .collect::<Vec<_>>();
                            *options.lock().unwrap() = found;
                            window.set_artwork_results(ModelRc::new(VecModel::from(rows)));
                            set_status(
                                &window,
                                "Selecciona una ficha para cargarla en el editor.",
                                "Select a metadata result to load into the editor.",
                            );
                        }
                        Err(error) => {
                            *options.lock().unwrap() = Vec::new();
                            window.set_save_message(localize_provider_error(&window, error).into());
                        }
                    }
                }
            });
        });
    });
    let metadata_options_for_choose = metadata_options.clone();
    let weak_for_metadata_choose = window.as_weak();
    let metadata_cache = library.metadata_cache_dir();
    window.on_choose_metadata(move |index| {
        let Some(window) = weak_for_metadata_choose.upgrade() else {
            return;
        };
        if index < 0 || index as usize >= window.get_artwork_results().row_count() {
            return;
        }
        let Some(request) = ArtworkRequest::start(&window) else {
            return;
        };
        let Some(option) = metadata_options_for_choose
            .lock()
            .unwrap()
            .get(index.max(0) as usize)
            .cloned()
        else {
            return;
        };
        let provider = weak_for_metadata_choose
            .upgrade()
            .map(|window| window.get_artwork_provider().to_string())
            .unwrap_or_default();
        let language = language_code(window.get_language().as_str()).to_owned();
        let weak = weak_for_metadata_choose.clone();
        let cache = metadata_cache.clone();
        thread::spawn(move || {
            let result = if provider == "steam-metadata" {
                crate::metadata::steam(&option.id)
            } else {
                crate::metadata::wikidata_fetch(&option.id, &language, &cache)
            };
            let _ = slint::invoke_from_event_loop(move || {
                if let Some(window) = weak.upgrade() {
                    if !request.matches(&window) {
                        return;
                    }
                    match result {
                        Ok(metadata) => {
                            if let Some(value) = metadata.get("title").and_then(Value::as_str) {
                                window.set_edit_title(value.into());
                            }
                            if let Some(value) = metadata.get("description").and_then(Value::as_str)
                            {
                                window.set_edit_description(value.into());
                                window.set_edit_synopsis(
                                    metadata
                                        .get("synopsis")
                                        .and_then(Value::as_str)
                                        .unwrap_or(value)
                                        .into(),
                                );
                            }
                            for key in [
                                "release_date",
                                "developers",
                                "publishers",
                                "genres",
                                "platforms",
                            ] {
                                let value = metadata_text(&metadata, key).into();
                                match key {
                                    "release_date" => window.set_edit_release_date(value),
                                    "developers" => window.set_edit_developers(value),
                                    "publishers" => window.set_edit_publishers(value),
                                    "genres" => window.set_edit_genres(value),
                                    _ => window.set_edit_platforms(value),
                                }
                            }
                            window.set_edit_metadata_source(
                                metadata_text(&metadata, "source").into(),
                            );
                            window.set_edit_entity_id(metadata_text(&metadata, "entity_id").into());
                            window.set_edit_steam_appid(
                                metadata_text(&metadata, "steam_appid").into(),
                            );
                            window.set_showing_artwork(false);
                            window.set_showing_editor(true);
                            window.set_save_message("".into());
                        }
                        Err(error) => {
                            window.set_save_message(localize_provider_error(&window, error).into())
                        }
                    }
                }
            });
        });
    });
}
