mod artwork_callbacks;
mod connectivity_callbacks;
mod pointer;
mod runtime_timer;
mod session_callbacks;
mod settings_callbacks;

use artwork_callbacks::register_artwork_callbacks;
use connectivity_callbacks::register_connectivity_callbacks;
use pointer::register_pointer_callbacks;
use runtime_timer::{RuntimeTimerContext, start_runtime_timer};
use session_callbacks::{register_exit_and_tray_callbacks, register_play_callback};
use settings_callbacks::{SettingsSaveContext, register_settings_callbacks};

use super::*;

fn umu_prefix_component(title: &str) -> String {
    let mut component = String::new();
    let mut separator = false;
    for character in title.trim().chars() {
        if character.is_alphanumeric() {
            if separator && !component.is_empty() {
                component.push('-');
            }
            component.extend(character.to_lowercase());
            separator = false;
        } else if !component.is_empty() {
            separator = true;
        }
    }
    if component.is_empty() {
        "game".into()
    } else {
        component
    }
}

pub(super) fn build_window(
    library: Library,
    poll_devices: bool,
    restore: Option<Value>,
) -> Result<(ListWindow, slint::Timer), Box<dyn Error>> {
    let games = library.games();
    let (settings, can_save, settings_error) = match library.settings() {
        Ok(settings) => (settings, true, None),
        Err(error) => (Value::Object(Map::new()), false, Some(error.to_string())),
    };
    let saver_paths = Rc::new(RefCell::new(screensaver_paths(&settings, &games)));
    let window = ListWindow::new()?;
    let (connectivity_requests, connectivity_states) = crate::connectivity::start_worker();
    register_connectivity_callbacks(&window, connectivity_requests.clone());
    update_system_clock(&window);
    update_battery_status(&window);
    register_pointer_callbacks(&window);
    let home = std::env::var_os("HOME")
        .map(PathBuf::from)
        .filter(|path| path.is_dir())
        .unwrap_or_else(|| PathBuf::from("/"));
    let pictures = xdg_user_dir(&home, "XDG_PICTURES_DIR", "Pictures").unwrap_or_default();
    let downloads = xdg_user_dir(&home, "XDG_DOWNLOAD_DIR", "Downloads").unwrap_or_default();
    let artwork_start = if pictures.as_os_str().is_empty() {
        home.clone()
    } else {
        pictures.clone()
    };
    window.set_artwork_home(home.to_string_lossy().into_owned().into());
    window.set_artwork_pictures(pictures.to_string_lossy().into_owned().into());
    window.set_artwork_downloads(downloads.to_string_lossy().into_owned().into());
    window.set_artwork_folder(artwork_start.to_string_lossy().into_owned().into());
    let proton_data = xdg_user_dir(&home, "XDG_DATA_HOME", ".local/share")
        .filter(|path| path.is_absolute())
        .unwrap_or_else(|| home.join(".local/share"));
    let proton_tools = crate::proton::discover(&home, &proton_data);
    let mut proton_options = std::iter::once("Proton predeterminado de UMU Launcher".to_owned())
        .chain(proton_tools.iter().map(|tool| tool.label.clone()))
        .collect::<Vec<_>>();
    let mut proton_paths = std::iter::once(String::new())
        .chain(
            proton_tools
                .iter()
                .map(|tool| tool.path.to_string_lossy().into_owned()),
        )
        .collect::<Vec<_>>();
    let default_proton_path = settings
        .get("umu_default_proton_path")
        .and_then(Value::as_str)
        .unwrap_or_default()
        .to_owned();
    let default_proton_index = proton_paths
        .iter()
        .position(|path| path == &default_proton_path)
        .unwrap_or_else(|| {
            if !default_proton_path.is_empty() {
                let label = Path::new(&default_proton_path)
                    .file_name()
                    .and_then(|name| name.to_str())
                    .filter(|name| !name.is_empty())
                    .unwrap_or("Proton");
                proton_options.push(format!("{label} (guardado, no detectado)"));
                proton_paths.push(default_proton_path.clone());
                proton_paths.len() - 1
            } else {
                0
            }
        });
    window.set_umu_proton_options(ModelRc::new(VecModel::from(
        proton_options
            .into_iter()
            .map(Into::into)
            .collect::<Vec<slint::SharedString>>(),
    )));
    window.set_umu_proton_paths(ModelRc::new(VecModel::from(
        proton_paths
            .into_iter()
            .map(Into::into)
            .collect::<Vec<slint::SharedString>>(),
    )));
    window.set_umu_default_proton_index(default_proton_index as i32);
    window.set_umu_default_proton_path(default_proton_path.into());
    window.set_system_language(language_code("system").into());
    window.set_language(
        setting_choice(&settings, "language", "system", &["system", "es", "en"]).into(),
    );
    window.set_date_format(
        setting_choice(&settings, "date_format", "dmy", &["dmy", "mdy", "ymd"]).into(),
    );
    window.set_update_install_supported(crate::updates::appimage_path().is_some());
    window.set_check_updates_on_start(
        settings
            .get("check_updates_on_start")
            .and_then(Value::as_bool)
            .unwrap_or(false),
    );
    window.set_steamgriddb_key(
        settings
            .get("steamgriddb_key")
            .and_then(Value::as_str)
            .unwrap_or_default()
            .into(),
    );
    window.set_igdb_client_id(
        settings
            .get("igdb_client_id")
            .and_then(Value::as_str)
            .unwrap_or_default()
            .into(),
    );
    window.set_igdb_client_secret(
        settings
            .get("igdb_client_secret")
            .and_then(Value::as_str)
            .unwrap_or_default()
            .into(),
    );
    window.window().set_fullscreen(
        settings
            .get("start_fullscreen")
            .and_then(Value::as_bool)
            .unwrap_or(true),
    );
    let color_theme = match settings.get("ui_theme").and_then(Value::as_str) {
        Some("combination-176") => "combination-176",
        Some("combination-143") => "combination-143",
        Some("combination-189") => "combination-189",
        Some("combination-181") => "combination-181",
        Some("combination-178") => "combination-178",
        Some("combination-165") => "combination-165",
        Some("combination-224") => "combination-224",
        Some("combination-213") => "combination-213",
        Some("combination-139") => "combination-139",
        Some("combination-142") => "combination-142",
        Some("combination-144") => "combination-144",
        Some("combination-164") => "combination-164",
        Some("combination-229") => "combination-229",
        Some("combination-125") => "combination-125",
        _ => "default",
    };
    window.set_color_theme(color_theme.into());
    let pastel = settings.get("ui_color_mode").and_then(Value::as_str) != Some("system");
    window.global::<Theme>().set_pastel(pastel);
    window.set_pastel_theme(pastel);
    let categories = library.categories(&games);
    let activities = games
        .iter()
        .map(|game| {
            (
                game.id().to_owned(),
                (
                    library.activity_summary(game),
                    library.activity_history_summary(game),
                ),
            )
        })
        .collect::<HashMap<_, _>>();
    sync_recent_games_widget(&window, &library, &games);
    sync_umu_profiles(&window, &settings, &games);
    let all_games = Rc::new(RefCell::new(games.clone()));
    let all_categories = Rc::new(RefCell::new(categories.clone()));
    let all_activities = Rc::new(RefCell::new(activities.clone()));
    set_categories(&window, &library, &categories);
    window.set_new_game_category_choices(ModelRc::new(VecModel::from(
        categories
            .iter()
            .filter(|name| name.as_str() != "Todos")
            .map(|name| EditCategory {
                name: name.as_str().into(),
                checked: false,
            })
            .collect::<Vec<_>>(),
    )));
    let filters = Rc::new(RefCell::new((
        restore
            .as_ref()
            .and_then(|state| state.get("query"))
            .and_then(Value::as_str)
            .unwrap_or_default()
            .to_owned(),
        restore
            .as_ref()
            .and_then(|state| state.get("category"))
            .and_then(Value::as_str)
            .filter(|category| categories.iter().any(|value| value == category))
            .map(str::to_owned)
            .unwrap_or_else(|| library.primary_category().unwrap_or_default().to_owned()),
    )));
    let filtered_games = Rc::new(RefCell::new(games.clone()));
    set_filtered_games(
        &window,
        &games,
        &categories,
        &activities,
        &filters,
        &filtered_games,
    );
    if let Some(selected_id) = restore
        .as_ref()
        .and_then(|state| state.get("selected"))
        .and_then(Value::as_str)
        && let Some(index) = filtered_games
            .borrow()
            .iter()
            .position(|game| game.id() == selected_id)
    {
        window.set_selected_index(index as i32);
    }
    window.set_list_side(
        setting_choice(
            &settings,
            "list_side",
            "bottom",
            &["left", "right", "top", "bottom"],
        )
        .into(),
    );
    window.set_library_layout(
        normalize_slint_layout(string_setting(&settings, "layout", "list")).into(),
    );
    window.set_grid_zoom(setting_number(&settings, "grid_zoom", 100, 50, 200));
    window.set_grid_page_size(setting_number(&settings, "grid_page_size", 10, 1, 100));
    window.set_grid_minimal(nested_bool(&settings, "minimal_views", "grid", false));
    window.set_grid_dim(nested_number(
        &settings,
        "background_dim",
        "grid",
        50,
        0,
        100,
    ));
    window.set_grid_blur(nested_number(
        &settings,
        "background_blur",
        "grid",
        0,
        0,
        40,
    ));
    window.set_grid_hero_position(
        nested_choice(
            &settings,
            "hero_positions",
            "grid",
            "full",
            &["full", "top", "lower"],
        )
        .into(),
    );
    window.set_grid_background_split(
        nested_choice(
            &settings,
            "background_splits",
            "grid",
            "single",
            &["single", "horizontal", "vertical", "diagonal"],
        )
        .into(),
    );
    window.set_grid_cover_format(
        nested_choice(
            &settings,
            "cover_formats",
            "grid",
            "portrait",
            &["portrait", "square"],
        )
        .into(),
    );
    window.set_grid_cover_radius(nested_number(&settings, "cover_radii", "grid", 12, 0, 40));
    window.set_grid_launcher_details(nested_bool(
        &settings,
        "show_launcher_details",
        "grid",
        true,
    ));
    window.set_grid_show_game_information(nested_bool(
        &settings,
        "show_game_information",
        "grid",
        true,
    ));
    let grid_ring = settings
        .get("selection_rings")
        .and_then(|rings| rings.get("grid"));
    window.set_grid_ring_enabled(
        grid_ring
            .and_then(|ring| ring.get("focus_ring_enabled"))
            .and_then(Value::as_bool)
            .unwrap_or(true),
    );
    let grid_ring_color = grid_ring
        .and_then(|ring| ring.get("focus_ring_color"))
        .and_then(Value::as_str)
        .filter(|value| valid_color(value))
        .unwrap_or("#ffffff");
    window.set_grid_ring_color_text(grid_ring_color.into());
    window.set_grid_ring_color(parse_color(grid_ring_color));
    window.set_grid_ring_width(nested_ring_number(grid_ring, "focus_ring_width", 3, 0, 12));
    window.set_grid_ring_radius(nested_ring_number(
        grid_ring,
        "focus_ring_radius",
        18,
        0,
        50,
    ));
    let list_artwork = match settings.get("list_artwork").and_then(Value::as_str) {
        Some("portrait") => "portrait",
        Some("square") => "square",
        Some("cover") => nested_choice(
            &settings,
            "cover_formats",
            "list",
            "portrait",
            &["portrait", "square", "logo"],
        ),
        _ => "logo",
    };
    window.set_list_artwork(list_artwork.into());
    window.set_list_artwork_radius(setting_number(&settings, "list_artwork_radius", 12, 0, 40));
    window.set_focus_zoom(setting_number(&settings, "list_focus_zoom", 150, 100, 250));
    window.set_cover_zoom(setting_number(&settings, "list_cover_zoom", 100, 50, 175));
    window.set_hero_position(
        nested_choice(
            &settings,
            "hero_positions",
            "list",
            "full",
            &["full", "top", "lower"],
        )
        .into(),
    );
    window.set_background_split(
        nested_choice(
            &settings,
            "background_splits",
            "list",
            "single",
            &["single", "horizontal", "vertical", "diagonal"],
        )
        .into(),
    );
    window.set_background_source(
        setting_choice(&settings, "background_source", "game", &["game", "global"]).into(),
    );
    window.set_global_background(
        settings
            .get("global_background")
            .and_then(Value::as_str)
            .unwrap_or("bundled:6.png")
            .into(),
    );
    window.set_background_fill(
        setting_choice(&settings, "background_fill", "blur", &["blur", "dominant"]).into(),
    );
    let background_config = Rc::new(RefCell::new((
        window.get_background_split().to_string(),
        window.get_blur(),
    )));
    let background_generation = Arc::new(AtomicU64::new(0));
    let background_pending = Arc::new(Mutex::new(None::<BackgroundRequest>));
    let (wake_worker, wakeups) = mpsc::sync_channel(1);
    let worker_generation = background_generation.clone();
    let worker_pending = background_pending.clone();
    let worker_window = window.as_weak();
    thread::spawn(move || {
        while wakeups.recv().is_ok() {
            let Some(request) = worker_pending.lock().unwrap().take() else {
                continue;
            };
            if !background_request_is_current(&worker_generation, request.generation) {
                continue;
            }
            let pixels = background_pixels(
                &request.game,
                &request.split,
                request.blur,
                &request.position,
                request.size,
                request.global,
                request.fill_mode,
                request.fallback_color,
            );
            if !background_request_is_current(&worker_generation, request.generation) {
                continue;
            }
            let generation = worker_generation.clone();
            let window = worker_window.clone();
            let request_generation = request.generation;
            let _ = slint::invoke_from_event_loop(move || {
                if background_request_is_current(&generation, request_generation)
                    && let Some(window) = window.upgrade()
                {
                    let image = pixels
                        .map(|pixels| {
                            Image::from_rgba8(SharedPixelBuffer::clone_from_slice(
                                pixels.as_raw(),
                                pixels.width(),
                                pixels.height(),
                            ))
                        })
                        .unwrap_or_default();
                    window.set_selected_background_image(image);
                }
            });
        }
    });
    let update_generation = background_generation.clone();
    let update_pending = background_pending.clone();
    let update_background = Rc::new(
        move |window: &ListWindow, index: i32, config: &(String, i32), games: &[Game]| {
            let Some(game) = games.get(index.max(0) as usize).cloned() else {
                update_generation.fetch_add(1, Ordering::AcqRel);
                window.set_selected_background_image(Image::default());
                return;
            };
            let generation = update_generation.fetch_add(1, Ordering::AcqRel) + 1;
            let position = if window.get_library_layout().as_str() == "grid" {
                window.get_grid_hero_position()
            } else {
                window.get_hero_position()
            };
            let fallback = window.global::<Theme>().get_window().color();
            let request = BackgroundRequest {
                generation,
                game,
                split: config.0.clone(),
                blur: config.1,
                position: position.to_string(),
                size: background_viewport_size(
                    (
                        window.get_background_width().max(1) as u32,
                        window.get_background_height().max(1) as u32,
                    ),
                    window.window().scale_factor(),
                ),
                global: (window.get_background_source() == "global").then(|| {
                    crate::resolve_background_setting(window.get_global_background().as_str())
                }),
                fill_mode: window.get_background_fill().to_string(),
                fallback_color: [fallback.red(), fallback.green(), fallback.blue()],
            };
            *update_pending.lock().unwrap() = Some(request);
            let _ = wake_worker.try_send(());
        },
    );
    window.set_dim(nested_number(
        &settings,
        "background_dim",
        "list",
        78,
        0,
        100,
    ));
    window.set_blur(nested_number(
        &settings,
        "background_blur",
        "list",
        0,
        0,
        40,
    ));
    background_config.borrow_mut().1 = window.get_blur();
    if window.get_library_layout().as_str() == "grid" {
        *background_config.borrow_mut() = (
            window.get_grid_background_split().to_string(),
            window.get_grid_blur(),
        );
    }
    window.set_minimal(
        settings
            .get("minimal_views")
            .and_then(|views| views.get("list"))
            .and_then(Value::as_bool)
            .or_else(|| settings.get("list_minimal").and_then(Value::as_bool))
            .unwrap_or(false),
    );
    window.set_launcher_details(nested_bool(
        &settings,
        "show_launcher_details",
        "list",
        true,
    ));
    window.set_show_game_information(nested_bool(
        &settings,
        "show_game_information",
        "list",
        true,
    ));
    window.set_show_detail_cover(nested_bool(&settings, "show_detail_cover", "list", true));
    window.set_cover_format(
        nested_choice(
            &settings,
            "cover_formats",
            "list",
            "portrait",
            &["portrait", "square", "logo"],
        )
        .into(),
    );
    window.set_cover_radius(nested_number(&settings, "cover_radii", "list", 12, 0, 40));
    let mut ring_values = Map::new();
    for key in [
        "focus_ring_enabled",
        "focus_ring_color",
        "focus_ring_width",
        "focus_ring_radius",
    ] {
        if let Some(value) = settings
            .get("selection_rings")
            .and_then(|rings| rings.get("list"))
            .and_then(|ring| ring.get(key))
            .or_else(|| settings.get(key))
        {
            ring_values.insert(key.into(), value.clone());
        }
    }
    let ring_value = Value::Object(ring_values);
    let ring = Some(&ring_value);
    window.set_ring_enabled(
        ring.and_then(|ring| ring.get("focus_ring_enabled"))
            .and_then(Value::as_bool)
            .unwrap_or(true),
    );
    window.set_ring_color_text(
        ring.and_then(|ring| ring.get("focus_ring_color"))
            .and_then(Value::as_str)
            .unwrap_or("#ffffff")
            .into(),
    );
    window.set_ring_width(nested_ring_number(ring, "focus_ring_width", 3, 0, 12));
    window.set_ring_radius(nested_ring_number(ring, "focus_ring_radius", 18, 0, 50));
    window.set_screensaver_dim(setting_number(&settings, "screensaver_dim", 35, 0, 100));
    window.set_playing_behavior(
        setting_choice(
            &settings,
            "playing_behavior",
            "none",
            &["none", "hide", "screensaver", "tray"],
        )
        .into(),
    );
    window.set_screensaver_enabled(
        settings
            .get("screensaver_enabled")
            .and_then(Value::as_bool)
            .unwrap_or(false),
    );
    window.set_start_steam_on_start(
        settings
            .get("start_steam_on_start")
            .and_then(Value::as_bool)
            .unwrap_or(false),
    );
    window.set_start_fullscreen(
        settings
            .get("start_fullscreen")
            .and_then(Value::as_bool)
            .unwrap_or(true),
    );
    window.set_start_faugus_on_start(
        settings
            .get("start_faugus_on_start")
            .and_then(Value::as_bool)
            .unwrap_or(false),
    );
    window.set_start_heroic_on_start(
        settings
            .get("start_heroic_on_start")
            .and_then(Value::as_bool)
            .unwrap_or(false),
    );
    window.set_close_steam_on_exit(
        settings
            .get("close_steam_on_exit")
            .and_then(Value::as_bool)
            .unwrap_or(false),
    );
    window.set_close_faugus_on_exit(
        settings
            .get("close_faugus_on_exit")
            .and_then(Value::as_bool)
            .unwrap_or(false),
    );
    window.set_close_heroic_on_exit(
        settings
            .get("close_heroic_on_exit")
            .and_then(Value::as_bool)
            .unwrap_or(false),
    );
    window.set_controller_type(
        setting_choice(
            &settings,
            "controller_type",
            "xbox",
            &["xbox", "sony", "nintendo"],
        )
        .into(),
    );
    window.set_onscreen_keyboard(
        setting_choice(
            &settings,
            "onscreen_keyboard",
            "auto",
            &["auto", "system", "cosmic", "kde", "builtin", "disabled"],
        )
        .into(),
    );
    window.set_keyboard_fallback(
        settings
            .get("keyboard_fallback")
            .and_then(Value::as_bool)
            .unwrap_or(true),
    );
    window.set_screensaver_idle_value(setting_number(
        &settings,
        "screensaver_idle_value",
        5,
        1,
        60,
    ));
    window.set_screensaver_idle_unit(
        setting_choice(
            &settings,
            "screensaver_idle_unit",
            "minutes",
            &["seconds", "minutes"],
        )
        .into(),
    );
    window.set_screensaver_slide_value(setting_number(
        &settings,
        "screensaver_slide_value",
        15,
        1,
        60,
    ));
    window.set_screensaver_slide_unit(
        setting_choice(
            &settings,
            "screensaver_slide_unit",
            "seconds",
            &["seconds", "minutes"],
        )
        .into(),
    );
    window.set_screensaver_source(
        setting_choice(
            &settings,
            "screensaver_source",
            "games",
            &["games", "application"],
        )
        .into(),
    );
    window.set_screensaver_background(
        settings
            .get("screensaver_background")
            .and_then(Value::as_str)
            .unwrap_or("bundled:6.png")
            .into(),
    );
    window.set_show_session_history(
        settings
            .get("show_session_history")
            .and_then(Value::as_bool)
            .unwrap_or(true),
    );
    window.set_show_last_played_widget(bool_setting(&settings, "show_last_played_widget", true));
    window.set_ring_color(parse_color(
        ring.and_then(|ring| ring.get("focus_ring_color"))
            .and_then(Value::as_str)
            .unwrap_or("#ffffff"),
    ));
    let weak_for_color = window.as_weak();
    window.on_ring_color_changed(move |color| {
        if valid_color(&color) {
            if let Some(window) = weak_for_color.upgrade() {
                window.set_ring_color(parse_color(&color));
            }
        }
    });
    let weak_for_grid_color = window.as_weak();
    window.on_grid_ring_color_changed(move |color| {
        if valid_color(&color) {
            if let Some(window) = weak_for_grid_color.upgrade() {
                window.set_grid_ring_color(parse_color(&color));
            }
        }
    });
    let weak_for_screensaver = window.as_weak();
    let (screensaver_image_generation, screensaver_image_requests) =
        start_screensaver_image_worker(&window);
    let generation_for_dismiss = screensaver_image_generation.clone();
    let requests_for_dismiss = screensaver_image_requests.clone();
    window.on_dismiss_screensaver(move || {
        if let Some(window) = weak_for_screensaver.upgrade() {
            window.set_screensaver_active(false);
            cancel_screensaver_image_request(&generation_for_dismiss, &requests_for_dismiss);
        }
    });
    let last_activity = Rc::new(RefCell::new(Instant::now()));
    let activity_for_ui = last_activity.clone();
    window.on_user_activity(move || *activity_for_ui.borrow_mut() = Instant::now());
    let loaded_image_rows = Rc::new(RefCell::new(std::collections::HashSet::new()));
    let image_rows_for_selection = loaded_image_rows.clone();
    let (row_image_generation, row_image_requests) = start_row_image_worker(&window);
    let generation_for_selection = row_image_generation.clone();
    let requests_for_selection = row_image_requests.clone();
    let visible_for_selection = filtered_games.clone();
    let config_for_selection = background_config.clone();
    let background_for_selection = update_background.clone();
    let weak_for_selection = window.as_weak();
    window.on_selection_changed(move |index| {
        if let Some(window) = weak_for_selection.upgrade() {
            window.set_selected_cover_portrait(Image::default());
            window.set_selected_cover_square(Image::default());
            window.set_selected_cover_logo(Image::default());
            window.set_selected_cover(Image::default());
            update_row_images(
                &window,
                &mut image_rows_for_selection.borrow_mut(),
                &generation_for_selection,
                &requests_for_selection,
            );
            let visible = visible_for_selection.borrow();
            let config = config_for_selection.borrow();
            background_for_selection(&window, index, &config, &visible);
            sync_letter_index(&window, &visible);
        }
    });
    let image_rows_for_layout = loaded_image_rows.clone();
    let generation_for_layout = row_image_generation.clone();
    let requests_for_layout = row_image_requests.clone();
    let weak_for_layout = window.as_weak();
    let layout_background_config = background_config.clone();
    let background_for_layout = update_background.clone();
    let visible_for_layout = filtered_games.clone();
    window.on_library_layout_changed(move || {
        if let Some(window) = weak_for_layout.upgrade() {
            let mut config = layout_background_config.borrow_mut();
            if window.get_library_layout().as_str() == "grid" {
                config.0 = window.get_grid_background_split().to_string();
                config.1 = window.get_grid_blur();
            } else {
                config.0 = window.get_background_split().to_string();
                config.1 = window.get_blur();
            }
            update_row_images(
                &window,
                &mut image_rows_for_layout.borrow_mut(),
                &generation_for_layout,
                &requests_for_layout,
            );
            let visible = visible_for_layout.borrow();
            background_for_layout(&window, window.get_selected_index(), &config, &visible);
        }
    });
    window.invoke_selection_changed(window.get_selected_index());
    let visible_for_config = filtered_games.clone();
    let config_for_change = background_config.clone();
    let background_for_change = update_background.clone();
    let weak_for_config = window.as_weak();
    window.on_background_config_changed(move |split, blur| {
        let mut config = config_for_change.borrow_mut();
        config.0 = split.to_string();
        config.1 = blur;
        if let Some(window) = weak_for_config.upgrade() {
            let visible = visible_for_config.borrow();
            background_for_change(&window, window.get_selected_index(), &config, &visible);
        }
    });
    if let Some(error) = settings_error {
        set_status_error(
            &window,
            "No se pudieron leer los ajustes: ",
            "Could not read settings: ",
            error,
        );
    }

    let settings = Rc::new(RefCell::new(settings));
    register_artwork_callbacks(&window, &library, settings.clone());
    let ui_settings_for_save = Rc::new(RefCell::new(ui_settings_snapshot(&window)));
    let root = library.data_dir().to_path_buf();
    let category_draft = Rc::new(RefCell::new(None::<CategoryDraftDirectory>));
    let category_draft_operations = Rc::new(RefCell::new(Vec::<CategoryDraftOperation>::new()));
    let category_filter_before_draft = Rc::new(RefCell::new(None::<String>));
    let category_edit_before_draft = Rc::new(RefCell::new(None::<String>));
    let category_icon_request_generation = Rc::new(std::cell::Cell::new(0_u64));
    let games_for_search = all_games.clone();
    let categories_for_search = all_categories.clone();
    let activities_for_search = all_activities.clone();
    let filters_for_search = filters.clone();
    let visible_for_search = filtered_games.clone();
    let weak_for_search = window.as_weak();
    window.on_search_changed(move |query| {
        filters_for_search.borrow_mut().0 = query.to_string();
        if let Some(window) = weak_for_search.upgrade() {
            set_filtered_games(
                &window,
                &games_for_search.borrow(),
                &categories_for_search.borrow(),
                &activities_for_search.borrow(),
                &filters_for_search,
                &visible_for_search,
            );
        }
    });
    let weak_for_erase = window.as_weak();
    window.on_erase_last_character(move || {
        if let Some(window) = weak_for_erase.upgrade() {
            send_key(&window, slint::platform::Key::Backspace, false);
        }
    });
    let weak = window.as_weak();
    window.on_move_text_cursor(move |right| {
        if let Some(window) = weak.upgrade() {
            send_key(
                &window,
                if right {
                    slint::platform::Key::RightArrow
                } else {
                    slint::platform::Key::LeftArrow
                },
                false,
            );
        }
    });
    let weak_for_type = window.as_weak();
    window.on_type_key(move |key| {
        if let Some(window) = weak_for_type.upgrade() {
            let text: slint::SharedString = key;
            window
                .window()
                .dispatch_event(slint::platform::WindowEvent::KeyPressed { text: text.clone() });
            window
                .window()
                .dispatch_event(slint::platform::WindowEvent::KeyReleased { text });
        }
    });
    let games_for_category = all_games.clone();
    let categories_for_category = all_categories.clone();
    let activities_for_category = all_activities.clone();
    let filters_for_category = filters.clone();
    let visible_for_category = filtered_games.clone();
    let weak_for_category = window.as_weak();
    window.on_category_changed(move |category| {
        if let Some(window) = weak_for_category.upgrade() {
            let index = categories_for_category
                .borrow()
                .iter()
                .position(|value| value.as_str() == category.as_str())
                .map_or(0, |index| index as i32 + 1);
            window.set_category_index(index);
        }
        filters_for_category.borrow_mut().1 = if category == "Todos" {
            String::new()
        } else {
            categories_for_category
                .borrow()
                .iter()
                .find(|value| value.as_str() == category.as_str())
                .cloned()
                .unwrap_or_default()
        };
        if let Some(window) = weak_for_category.upgrade() {
            set_filtered_games(
                &window,
                &games_for_category.borrow(),
                &categories_for_category.borrow(),
                &activities_for_category.borrow(),
                &filters_for_category,
                &visible_for_category,
            );
        }
    });
    let games_for_last_played = all_games.clone();
    let categories_for_last_played = all_categories.clone();
    let activities_for_last_played = all_activities.clone();
    let filters_for_last_played = filters.clone();
    let visible_for_last_played = filtered_games.clone();
    let weak_for_last_played = window.as_weak();
    window.on_open_recent_game(move |game_id| {
        let Some(window) = weak_for_last_played.upgrade() else {
            return;
        };
        let game_id = game_id.to_string();
        if game_id.is_empty() {
            return;
        }
        *filters_for_last_played.borrow_mut() = (String::new(), String::new());
        window.set_search_query("".into());
        set_filtered_games(
            &window,
            &games_for_last_played.borrow(),
            &categories_for_last_played.borrow(),
            &activities_for_last_played.borrow(),
            &filters_for_last_played,
            &visible_for_last_played,
        );
        if let Some(index) = visible_for_last_played
            .borrow()
            .iter()
            .position(|game| game.id() == game_id)
        {
            window.set_selected_index(index as i32);
            window.invoke_selection_changed(index as i32);
            window.set_focus_library_request(true);
        }
    });
    let visible_for_letter = filtered_games.clone();
    let weak_for_letter = window.as_weak();
    window.on_letter_changed(move |letter| {
        let index = visible_for_letter
            .borrow()
            .iter()
            .position(|game| crate::title_initial(game.title()).to_string() == letter.as_str());
        if let (Some(window), Some(index)) = (weak_for_letter.upgrade(), index) {
            window.set_selected_index(index as i32);
        }
    });
    let weak = window.as_weak();
    let member_games = all_games.clone();
    window.on_refresh_members(move || {
        let Some(window) = weak.upgrade() else {
            return;
        };
        if !window.get_showing_settings() || window.get_settings_section() != 2 {
            return;
        }
        let category = window.get_managed_category();
        let query = crate::normalize_search(window.get_member_query().trim());
        let rows = member_games
            .borrow()
            .iter()
            .filter(|game| {
                !category.is_empty()
                    && (query.is_empty() || crate::normalize_search(game.title()).contains(&query))
            })
            .map(|game| CategoryMember {
                id: game.id().into(),
                title: game.title().into(),
                checked: game
                    .categories()
                    .iter()
                    .any(|name| name == category.as_str()),
            })
            .collect::<Vec<_>>();
        window.set_category_members(ModelRc::new(VecModel::from(rows)));
    });
    let games_for_category_manager = all_games.clone();
    let categories_for_category_manager = all_categories.clone();
    let activities_for_category_manager = all_activities.clone();
    let visible_for_category_manager = filtered_games.clone();
    let filters_for_category_manager = filters.clone();
    let category_root = root.clone();
    let category_draft_for_manager = category_draft.clone();
    let category_operations_for_manager = category_draft_operations.clone();
    let category_filter_before_manager = category_filter_before_draft.clone();
    let category_edit_before_manager = category_edit_before_draft.clone();
    let weak_for_category_manager = window.as_weak();
    window.on_manage_category(move |action, name, previous| {
        let Some(window) = weak_for_category_manager.upgrade() else {
            return;
        };
        if category_draft_for_manager.borrow().is_none() {
            match CategoryDraftDirectory::create(&category_root) {
                Ok(draft) => *category_draft_for_manager.borrow_mut() = Some(draft),
                Err(error) => {
                    set_status_error(
                        &window,
                        "No se pudo preparar el borrador de categorías: ",
                        "Could not prepare the category draft: ",
                        error,
                    );
                    return;
                }
            }
        }
        let draft_root = category_draft_for_manager
            .borrow()
            .as_ref()
            .expect("category draft was initialized")
            .path
            .clone();
        let mut library = Library::open(draft_root);
        let mut operation = CategoryDraftOperation {
            action: action.to_string(),
            name: name.to_string(),
            previous: previous.to_string(),
            credit: None,
        };
        let result = apply_category_draft_operation(&mut library, &operation);
        if let Err(error) = result {
            set_status_error(
                &window,
                "No se pudo actualizar la categoría: ",
                "Could not update category: ",
                error,
            );
            return;
        }
        if action == "icon" {
            if let Some(path) = library.category_icon_path(&name) {
                operation.previous = path.to_string_lossy().into_owned();
            }
        }
        if category_operations_for_manager.borrow().is_empty() {
            *category_filter_before_manager.borrow_mut() =
                Some(filters_for_category_manager.borrow().1.clone());
            *category_edit_before_manager.borrow_mut() =
                Some(window.get_managed_category().to_string());
        }
        category_operations_for_manager.borrow_mut().push(operation);
        if action == "rename" && filters_for_category_manager.borrow().1 == previous.as_str() {
            filters_for_category_manager.borrow_mut().1 = name.to_string();
        } else if action == "delete" && filters_for_category_manager.borrow().1 == name.as_str() {
            filters_for_category_manager.borrow_mut().1.clear();
        }
        let games = library.games();
        let categories = library.categories(&games);
        let activities = games
            .iter()
            .map(|game| {
                (
                    game.id().to_owned(),
                    (
                        library.activity_summary(game),
                        library.activity_history_summary(game),
                    ),
                )
            })
            .collect::<HashMap<_, _>>();
        *games_for_category_manager.borrow_mut() = games;
        *categories_for_category_manager.borrow_mut() = categories.clone();
        *activities_for_category_manager.borrow_mut() = activities;
        if action == "rename"
            && window.get_category_default_selection().to_string() == previous.as_str()
        {
            window.set_category_default_selection(name.clone());
        }
        set_categories(&window, &library, &categories);
        let selected = window
            .get_categories()
            .iter()
            .position(|item| item.as_str() == name.as_str())
            .unwrap_or(if name.is_empty() { 0 } else { 1 })
            .min(window.get_categories().row_count().saturating_sub(1))
            as i32;
        window.set_category_edit_index(selected);
        window.set_category_index(
            categories_for_category_manager
                .borrow()
                .iter()
                .position(|category| category == &filters_for_category_manager.borrow().1)
                .map_or(0, |index| index as i32 + 1),
        );
        set_filtered_games(
            &window,
            &games_for_category_manager.borrow(),
            &categories_for_category_manager.borrow(),
            &activities_for_category_manager.borrow(),
            &filters_for_category_manager,
            &visible_for_category_manager,
        );
        window.invoke_refresh_members();
        window.set_category_name("".into());
        window.invoke_save_settings();
    });
    let edit_original = Rc::new(RefCell::new(None::<Game>));
    let original_for_begin = edit_original.clone();
    let visible_for_begin = filtered_games.clone();
    let weak_for_begin = window.as_weak();
    window.on_begin_edit(move || {
        let Some(window) = weak_for_begin.upgrade() else {
            return;
        };
        if window.get_game_session_active() || window.get_import_scanning() {
            return;
        }
        window.set_focus_library_request(false);
        let Some(game) = visible_for_begin
            .borrow()
            .get(window.get_selected_index().max(0) as usize)
            .cloned()
        else {
            return;
        };
        window.set_artwork_request_serial(window.get_artwork_request_serial().wrapping_add(1));
        populate_editor(&window, &game);
        *original_for_begin.borrow_mut() = Some(game);
        window.set_editor_page("overview".into());
        window.set_showing_editor(true);
        window.set_save_message("".into());
    });
    let games_for_profile_edit = all_games.clone();
    let original_for_profile_edit = edit_original.clone();
    let weak_for_profile_edit = window.as_weak();
    window.on_edit_umu_profile_game(move |id| {
        let Some(window) = weak_for_profile_edit.upgrade() else {
            return;
        };
        if window.get_game_session_active() || window.get_import_scanning() {
            return;
        }
        let Some(game) = games_for_profile_edit
            .borrow()
            .iter()
            .find(|game| {
                game.id() == id.as_str()
                    && game.kind() == "local"
                    && game.field("launch_mode") == Some("umu")
            })
            .cloned()
        else {
            return;
        };
        window.set_focus_library_request(false);
        window.set_showing_settings(false);
        window.set_artwork_request_serial(window.get_artwork_request_serial().wrapping_add(1));
        populate_editor(&window, &game);
        *original_for_profile_edit.borrow_mut() = Some(game);
        window.set_editor_page("overview".into());
        window.set_showing_editor(true);
        window.set_save_message("".into());
    });
    let original_for_cancel = edit_original.clone();
    let weak_for_cancel = window.as_weak();
    window.on_cancel_edit(move || {
        let Some(window) = weak_for_cancel.upgrade() else {
            return;
        };
        let returning_to_categories = window.get_picking_category_icon();
        window.set_artwork_request_serial(window.get_artwork_request_serial().wrapping_add(1));
        window.set_showing_editor(false);
        window.set_editor_page("overview".into());
        window.set_showing_artwork(false);
        window.set_showing_activity(false);
        window.set_artwork_browsing(false);
        window.set_confirming_remove(false);
        window.set_picking_category_icon(false);
        window.set_save_message("".into());
        window.set_edit_id("".into());
        original_for_cancel.borrow_mut().take();
        if returning_to_categories {
            window.set_showing_settings(true);
        } else {
            window.set_focus_library_request(true);
        }
    });
    let weak_for_back = window.as_weak();
    let settings_snapshot_for_back = ui_settings_for_save.clone();
    let category_draft_for_back = category_draft.clone();
    let category_operations_for_back = category_draft_operations.clone();
    let category_filter_for_back = category_filter_before_draft.clone();
    let category_edit_for_back = category_edit_before_draft.clone();
    let category_icon_generation_for_back = category_icon_request_generation.clone();
    let category_root_for_back = root.clone();
    let games_for_back = all_games.clone();
    let categories_for_back = all_categories.clone();
    let activities_for_back = all_activities.clone();
    let filters_for_back = filters.clone();
    let visible_for_back = filtered_games.clone();
    let background_config_for_back = background_config.clone();
    let update_background_for_back = update_background.clone();
    window.on_back(move || {
        let Some(window) = weak_for_back.upgrade() else {
            return;
        };
        window.set_gamepad_toolbar_focus(false);
        if window.get_keyboard_visible() {
            window.set_keyboard_visible(false);
        } else if window.get_confirming_remove() {
            window.set_confirming_remove(false);
        } else if !window.get_umu_directory_picker_target().is_empty()
            && window.get_showing_artwork()
            && window.get_artwork_browsing()
        {
            let parent = window.get_artwork_parent_folder();
            if parent.is_empty() {
                window.set_umu_directory_picker_target("".into());
                window.set_artwork_browsing(false);
                window.set_showing_artwork(false);
            } else {
                window.invoke_browse_artwork_folder(parent);
            }
        } else if window.get_showing_artwork() && window.get_artwork_browsing() {
            let parent = window.get_artwork_parent_folder();
            if parent.is_empty() {
                window.invoke_close_artwork_browser();
            } else {
                window.invoke_browse_artwork_folder(parent);
            }
        } else if window.get_picking_category_icon() {
            window.invoke_close_artwork_browser();
        } else if window.get_showing_artwork() || window.get_showing_activity() {
            window.set_showing_artwork(false);
            window.set_showing_activity(false);
            window.set_showing_editor(true);
        } else if window.get_showing_editor() {
            if window.get_editor_page() != "overview" {
                window.set_editor_page("overview".into());
            } else {
                window.invoke_cancel_edit();
            }
        } else {
            let was_modal = !window.get_library_active();
            if window.get_showing_settings() {
                category_icon_generation_for_back
                    .set(category_icon_generation_for_back.get().wrapping_add(1));
                window.set_icon_busy(false);
                window.set_icon_results(ModelRc::default());
                category_operations_for_back.borrow_mut().clear();
                category_draft_for_back.borrow_mut().take();

                let snapshot = settings_snapshot_for_back.borrow().clone();
                window.set_settings_restoring(true);
                restore_ui_settings_snapshot(&window, &snapshot);
                window.set_settings_restoring(false);
                let active_background_mode = if window.get_library_layout().as_str() == "grid" {
                    "grid"
                } else {
                    "list"
                };
                *background_config_for_back.borrow_mut() = (
                    nested_choice(
                        &snapshot,
                        "background_splits",
                        active_background_mode,
                        "single",
                        &["single", "horizontal", "vertical", "diagonal"],
                    )
                    .to_owned(),
                    nested_number(
                        &snapshot,
                        "background_blur",
                        active_background_mode,
                        0,
                        0,
                        40,
                    ),
                );

                let category_selection = category_edit_for_back
                    .borrow_mut()
                    .take()
                    .unwrap_or_else(|| window.get_managed_category().to_string());
                let category_filter = category_filter_for_back
                    .borrow_mut()
                    .take()
                    .unwrap_or_else(|| filters_for_back.borrow().1.clone());
                let library = Library::open(category_root_for_back.clone());
                let games = library.games();
                let categories = library.categories(&games);
                let activities = games
                    .iter()
                    .map(|game| {
                        (
                            game.id().to_owned(),
                            (
                                library.activity_summary(game),
                                library.activity_history_summary(game),
                            ),
                        )
                    })
                    .collect::<HashMap<_, _>>();
                let category_filter = if category_filter.is_empty()
                    || categories
                        .iter()
                        .any(|category| category == &category_filter)
                {
                    category_filter
                } else {
                    library.primary_category().unwrap_or_default().to_owned()
                };
                filters_for_back.borrow_mut().1 = category_filter.clone();
                *games_for_back.borrow_mut() = games;
                *categories_for_back.borrow_mut() = categories.clone();
                *activities_for_back.borrow_mut() = activities;
                set_categories(&window, &library, &categories);
                window.set_category_index(
                    categories
                        .iter()
                        .position(|category| category == &category_filter)
                        .map_or(0, |index| index as i32 + 1),
                );
                window.set_category_edit_index(
                    categories
                        .iter()
                        .position(|category| category == &category_selection)
                        .map_or(0, |index| index as i32 + 1),
                );
                window.set_category_name("".into());
                window.set_icon_path("".into());
                window.set_icon_query("".into());
                window.invoke_refresh_members();
                set_filtered_games(
                    &window,
                    &games_for_back.borrow(),
                    &categories_for_back.borrow(),
                    &activities_for_back.borrow(),
                    &filters_for_back,
                    &visible_for_back,
                );
                let visible = visible_for_back.borrow();
                let background = background_config_for_back.borrow();
                update_background_for_back(
                    &window,
                    window.get_selected_index(),
                    &background,
                    &visible,
                );
                window.set_save_message("".into());
            }
            window.set_showing_editor(false);
            window.set_showing_settings(false);
            window.set_showing_add_game(false);
            if !was_modal && !window.get_search_query().is_empty() {
                window.set_search_query("".into());
                window.invoke_search_changed("".into());
            }
            window.set_focus_library_request(true);
        }
    });
    let weak_for_category = window.as_weak();
    window.on_edit_category_toggled(move |index, checked| {
        let Some(window) = weak_for_category.upgrade() else {
            return;
        };
        let mut choices = window
            .get_edit_category_choices()
            .iter()
            .collect::<Vec<_>>();
        let Some(choice) = choices.get_mut(index as usize) else {
            return;
        };
        choice.checked = checked;
        let selected = choices
            .iter()
            .filter(|choice| choice.checked)
            .map(|choice| choice.name.to_string())
            .collect::<Vec<_>>();
        window.set_edit_categories(selected.join(", ").into());
        window.set_edit_category_choices(ModelRc::new(VecModel::from(choices)));
    });
    let weak_for_new_category = window.as_weak();
    window.on_new_game_category_toggled(move |index, checked| {
        let Some(window) = weak_for_new_category.upgrade() else {
            return;
        };
        let mut choices = window
            .get_new_game_category_choices()
            .iter()
            .collect::<Vec<_>>();
        let Some(choice) = choices.get_mut(index as usize) else {
            return;
        };
        choice.checked = checked;
        window.set_new_game_category_choices(ModelRc::new(VecModel::from(choices)));
    });
    let games_for_edit = all_games.clone();
    let categories_for_edit = all_categories.clone();
    let activities_for_edit = all_activities.clone();
    let visible_for_edit = filtered_games.clone();
    let filters_for_edit = filters.clone();
    let root_for_edit = root.clone();
    let weak_for_edit = window.as_weak();
    window.on_save_game(move || {
        let Some(window) = weak_for_edit.upgrade() else {
            return;
        };
        if window.get_confirming_remove() {
            return;
        }
        let Some(original) = edit_original.borrow().clone() else {
            return;
        };
        let game_id = original.id().to_owned();
        let mut library = Library::open(root_for_edit.clone());
        let result = library
            .games()
            .into_iter()
            .find(|game| game.id() == game_id)
            .ok_or_else(|| "El juego ya no está en la biblioteca.".to_owned())
            .and_then(|current| edited_game(&window, &original, &current))
            .and_then(|updated| {
                library
                    .update_game(&game_id, &updated)
                    .map_err(|error| error.to_string())
            });
        match result {
            Ok(()) => {
                let library = Library::open(root_for_edit.clone());
                let fresh_games = library.games();
                if let Some(saved_game) = fresh_games
                    .iter()
                    .find(|game| game.id() == game_id)
                    .cloned()
                {
                    *edit_original.borrow_mut() = Some(saved_game);
                }
                let fresh_categories = library.categories(&fresh_games);
                let fresh_activities = fresh_games
                    .iter()
                    .map(|game| {
                        (
                            game.id().to_owned(),
                            (
                                library.activity_summary(game),
                                library.activity_history_summary(game),
                            ),
                        )
                    })
                    .collect::<HashMap<_, _>>();
                *games_for_edit.borrow_mut() = fresh_games;
                *categories_for_edit.borrow_mut() = fresh_categories.clone();
                *activities_for_edit.borrow_mut() = fresh_activities;
                set_categories(&window, &library, &fresh_categories);
                if let Ok(settings) = library.settings() {
                    sync_umu_profiles(&window, &settings, &games_for_edit.borrow());
                }
                set_filtered_games(
                    &window,
                    &games_for_edit.borrow(),
                    &categories_for_edit.borrow(),
                    &activities_for_edit.borrow(),
                    &filters_for_edit,
                    &visible_for_edit,
                );
                window.set_save_message("".into());
            }
            Err(error) => set_status_error(
                &window,
                "No se pudo guardar automáticamente: ",
                "Could not save automatically: ",
                error,
            ),
        }
    });
    let weak_for_game_autosave = window.as_weak();
    window.on_game_draft_changed(move || {
        if let Some(window) = weak_for_game_autosave.upgrade() {
            window.invoke_save_game();
        }
    });
    let weak_for_new_prefix_path = window.as_weak();
    window.on_update_new_umu_prefix_path(move |title, profile_id| {
        let Some(window) = weak_for_new_prefix_path.upgrade() else {
            return;
        };
        if title.trim().is_empty() {
            window.set_new_umu_prefix_path("".into());
            return;
        }
        let profiles = window.get_umu_prefix_profiles();
        let Some(profile) = profiles
            .iter()
            .find(|profile| profile.id.as_str() == profile_id.as_str())
        else {
            return;
        };
        let prefix_path = PathBuf::from(profile.path.as_str()).join(umu_prefix_component(&title));
        window.set_new_umu_prefix_path(prefix_path.to_string_lossy().into_owned().into());
    });
    let games_for_add = all_games.clone();
    let categories_for_add = all_categories.clone();
    let activities_for_add = all_activities.clone();
    let visible_for_add = filtered_games.clone();
    let filters_for_add = filters.clone();
    let root_for_add = root.clone();
    let weak_for_add = window.as_weak();
    window.on_add_game(move || {
        let Some(window) = weak_for_add.upgrade() else {
            return;
        };
        let mut library = Library::open(root_for_add.clone());
        let selected_categories = window
            .get_new_game_category_choices()
            .iter()
            .filter(|choice| choice.checked)
            .map(|choice| choice.name.to_string())
            .collect::<Vec<_>>();
        let result = if window.get_new_game_use_umu() {
            library.add_umu_game_with_categories(
                &window.get_new_title(),
                &window.get_new_path(),
                &window.get_new_arguments(),
                &window.get_new_cwd(),
                &window.get_new_umu_proton_path(),
                &window.get_new_umu_prefix_profile(),
                &window.get_new_umu_prefix_path(),
                &selected_categories,
                window.get_new_umu_mangohud(),
                window.get_new_umu_gamemode(),
                window.get_new_umu_wayland_driver(),
                &window.get_new_umu_pre_launch_script(),
                &window.get_new_umu_post_launch_script(),
            )
        } else {
            library.add_local_with_categories(
                &window.get_new_title(),
                &window.get_new_path(),
                &window.get_new_arguments(),
                &window.get_new_cwd(),
                &selected_categories,
            )
        };
        match result {
            Ok(()) => {
                let library = Library::open(root_for_add.clone());
                let fresh_games = library.games();
                let fresh_categories = library.categories(&fresh_games);
                let fresh_activities = fresh_games
                    .iter()
                    .map(|game| {
                        (
                            game.id().to_owned(),
                            (
                                library.activity_summary(game),
                                library.activity_history_summary(game),
                            ),
                        )
                    })
                    .collect::<HashMap<_, _>>();
                *games_for_add.borrow_mut() = fresh_games;
                *categories_for_add.borrow_mut() = fresh_categories.clone();
                *activities_for_add.borrow_mut() = fresh_activities;
                set_categories(&window, &library, &fresh_categories);
                window.set_new_game_category_choices(ModelRc::new(VecModel::from(
                    fresh_categories
                        .iter()
                        .filter(|name| name.as_str() != "Todos")
                        .map(|name| EditCategory {
                            name: name.as_str().into(),
                            checked: false,
                        })
                        .collect::<Vec<_>>(),
                )));
                if let Ok(settings) = library.settings() {
                    sync_umu_profiles(&window, &settings, &games_for_add.borrow());
                }
                window.set_search_query("".into());
                filters_for_add.borrow_mut().0.clear();
                filters_for_add.borrow_mut().1.clear();
                set_filtered_games(
                    &window,
                    &games_for_add.borrow(),
                    &categories_for_add.borrow(),
                    &activities_for_add.borrow(),
                    &filters_for_add,
                    &visible_for_add,
                );
                window.set_showing_add_game(false);
                set_status(&window, "Juego añadido.", "Game added.");
            }
            Err(error) => {
                set_status_error(&window, "No se pudo añadir: ", "Could not add: ", error)
            }
        }
    });
    let games_for_remove = all_games.clone();
    let categories_for_remove = all_categories.clone();
    let activities_for_remove = all_activities.clone();
    let visible_for_remove = filtered_games.clone();
    let filters_for_remove = filters.clone();
    let root_for_remove = root.clone();
    let weak_for_remove = window.as_weak();
    window.on_remove_game(move || {
        let Some(window) = weak_for_remove.upgrade() else {
            return;
        };
        if !window.get_confirming_remove() {
            return;
        }
        let game_id = window.get_edit_id().to_string();
        if game_id.is_empty() {
            return;
        }
        let result = Library::open(root_for_remove.clone()).remove_game(&game_id);
        match result {
            Ok(()) => {
                let library = Library::open(root_for_remove.clone());
                let fresh_games = library.games();
                let fresh_categories = library.categories(&fresh_games);
                let fresh_activities = fresh_games
                    .iter()
                    .map(|game| {
                        (
                            game.id().to_owned(),
                            (
                                library.activity_summary(game),
                                library.activity_history_summary(game),
                            ),
                        )
                    })
                    .collect::<HashMap<_, _>>();
                *games_for_remove.borrow_mut() = fresh_games;
                *categories_for_remove.borrow_mut() = fresh_categories.clone();
                *activities_for_remove.borrow_mut() = fresh_activities;
                set_categories(&window, &library, &fresh_categories);
                if let Ok(settings) = library.settings() {
                    sync_umu_profiles(&window, &settings, &games_for_remove.borrow());
                }
                set_filtered_games(
                    &window,
                    &games_for_remove.borrow(),
                    &categories_for_remove.borrow(),
                    &activities_for_remove.borrow(),
                    &filters_for_remove,
                    &visible_for_remove,
                );
                window.set_confirming_remove(false);
                window.set_showing_editor(false);
                set_status(
                    &window,
                    "Juego quitado de la biblioteca.",
                    "Game removed from library.",
                );
            }
            Err(error) => {
                set_status_error(&window, "No se pudo quitar: ", "Could not remove: ", error)
            }
        }
    });
    let library_root = library.data_dir().to_path_buf();
    let session_active = Arc::new(AtomicBool::new(false));
    let (session_events_tx, session_events_rx) = mpsc::channel::<SessionEvent>();
    let options = Rc::new(RefCell::new(Vec::<crate::category_icons::IconOption>::new()));
    let weak = window.as_weak();
    let icon_cache = library.category_icons_dir();
    let icon_events = session_events_tx.clone();
    window.on_search_icons(move || {
        let Some(window) = weak.upgrade() else {
            return;
        };
        if window.get_icon_busy() {
            return;
        }
        let provider = window.get_icon_provider().to_string();
        let query = window.get_icon_query().to_string();
        if query.trim().is_empty() && provider != "estante" {
            return;
        }
        window.set_icon_results(ModelRc::default());
        window.set_icon_busy(true);
        let cache = icon_cache.clone();
        let events = icon_events.clone();
        thread::spawn(move || {
            let result = crate::category_icons::search(&provider, &query, &cache);
            let _ = events.send(SessionEvent::IconResults(provider, query, result));
        });
    });
    let weak = window.as_weak();
    let icon_cache = library.category_icons_dir();
    let icon_events = session_events_tx.clone();
    let icon_choices = options.clone();
    let icon_generation_for_choose = category_icon_request_generation.clone();
    window.on_choose_icon(move |index| {
        let Some(window) = weak.upgrade() else {
            return;
        };
        if window.get_icon_busy() || window.get_icon_results().row_data(index as usize).is_none() {
            return;
        }
        let Some(option) = icon_choices.borrow().get(index as usize).cloned() else {
            return;
        };
        let target = window.get_managed_category().to_string();
        let generation = icon_generation_for_choose.get().wrapping_add(1);
        icon_generation_for_choose.set(generation);
        window.set_icon_busy(true);
        let cache = icon_cache.clone();
        let events = icon_events.clone();
        thread::spawn(move || {
            let result = crate::category_icons::download(&option, &cache);
            let _ = events.send(SessionEvent::IconDownloaded(
                generation, target, option, result,
            ));
        });
    });
    let launcher_states = Rc::new(VecModel::from(vec![
        slint::SharedString::from("checking");
        LAUNCHERS.len()
    ]));
    window.set_launcher_states(launcher_states.clone().into());
    let weak = window.as_weak();
    let action_states = launcher_states.clone();
    let launcher_events = session_events_tx.clone();
    let pending = Rc::new(RefCell::new([None; LAUNCHERS.len()]));
    let launcher_pending = pending.clone();
    window.on_operate_launcher(move |index| {
        let Some(window) = weak.upgrade() else {
            return;
        };
        let index = index as usize;
        let Some(client) = LAUNCHERS.get(index).copied() else {
            return;
        };
        if window.get_game_session_active() || window.get_import_scanning() {
            return;
        }
        let opening = match action_states.row_data(index).as_deref() {
            Some("open") => false,
            Some("closed" | "error" | "timeout") => true,
            _ => return,
        };
        launcher_pending.borrow_mut()[index] =
            Some((opening, Instant::now() + Duration::from_secs(45)));
        action_states.set_row_data(index, if opening { "opening" } else { "closing" }.into());
        let events = launcher_events.clone();
        thread::spawn(move || {
            let _ = events.send(SessionEvent::LauncherAction(
                index,
                crate::launchers::operate(client, opening),
            ));
        });
    });
    let tray_handle = Arc::new(Mutex::new(None::<ksni::blocking::Handle<EstanteTray>>));
    let tray_hidden = Arc::new(AtomicBool::new(false));
    let tray_starting = Arc::new(AtomicBool::new(false));
    let active_for_import = session_active.clone();
    let import_root = library_root.clone();
    let import_events = session_events_tx.clone();
    let cancel = Arc::new(AtomicBool::new(false));
    let cancel_request = cancel.clone();
    window.on_cancel_import(move || cancel_request.store(true, Ordering::Release));
    let scrape_cancel = cancel.clone();
    let scan_cancel = cancel.clone();
    let weak_for_scrape = window.as_weak();
    let root_for_scrape = import_root.clone();
    let events_for_scrape = import_events.clone();
    let settings_for_scrape = settings.clone();
    window.on_scrape_library(move |replace, selected, info| {
        let Some(window) = weak_for_scrape.upgrade() else {
            return;
        };
        if window.get_import_scanning() || window.get_game_session_active() {
            return;
        }
        let fields: Vec<_> = crate::metadata::ARTWORK_FIELDS
            .iter()
            .copied()
            .zip(selected.iter())
            .filter_map(|(field, checked)| checked.then_some(field))
            .collect();
        if fields.is_empty() && !info {
            return;
        }
        let cancel = scrape_cancel.clone();
        cancel.store(false, Ordering::Release);
        window.set_import_scanning(true);
        set_status(
            &window,
            "Buscando imágenes y fichas…",
            "Fetching artwork and metadata…",
        );
        let root = root_for_scrape.clone();
        let events = events_for_scrape.clone();
        let key = settings_for_scrape.borrow()["steamgriddb_key"]
            .as_str()
            .unwrap_or_default()
            .to_owned();
        let language = if window.get_english_ui() { "en" } else { "es" };
        thread::spawn(move || {
            let result =
                crate::scraping::run(root, key, language.into(), replace, cancel, &fields, info)
                    .map(|(updated, issues, messages)| {
                        ImportOutcome::Scraped(updated, issues, messages)
                    });
            let _ = events.send(SessionEvent::ImportFinished(result));
        });
    });
    let weak_for_import = window.as_weak();
    window.on_scan_imports(move |provider| {
        let Some(window) = weak_for_import.upgrade() else {
            return;
        };
        if window.get_import_scanning() || active_for_import.load(Ordering::Relaxed) {
            return;
        }
        let cancel = scan_cancel.clone();
        cancel.store(false, Ordering::Release);
        window.set_import_scanning(true);
        let provider = provider.to_string();
        let english = window.get_english_ui();
        let provider_label = match provider.as_str() {
            "steam" => "Steam",
            "faugus" => "Faugus",
            "heroic" => "Heroic",
            "recomp" => "RecompLauncher",
            "all" => {
                if english {
                    "all launchers"
                } else {
                    "todos los lanzadores"
                }
            }
            "restore" => {
                if english {
                    "excluded games"
                } else {
                    "juegos excluidos"
                }
            }
            _ => provider.as_str(),
        };
        window.set_save_message(
            if provider == "restore" {
                if english {
                    "Restoring excluded games…".to_owned()
                } else {
                    "Restaurando juegos excluidos…".to_owned()
                }
            } else if english {
                format!("Scanning {provider_label}…")
            } else {
                format!("Escaneando {provider_label}…")
            }
            .into(),
        );
        let root = import_root.clone();
        let events = import_events.clone();
        thread::spawn(move || {
            let result = if provider == "restore" {
                Library::open(root)
                    .restore_excluded_imports()
                    .map(ImportOutcome::Restored)
                    .map_err(|error| error.to_string())
            } else {
                let mut library = Library::open(root);
                scan_import_provider(&mut library, &provider, &cancel)
                    .map(|(added, total)| ImportOutcome::Scanned { added, total })
            };
            let _ = events.send(SessionEvent::ImportFinished(result));
        });
    });
    let update_release = Arc::new(Mutex::new(None::<crate::updates::Release>));
    let weak_for_update_check = window.as_weak();
    let release_for_update_check = update_release.clone();
    window.on_check_updates(move || {
        let Some(window) = weak_for_update_check.upgrade() else {
            return;
        };
        if window.get_update_checking() || window.get_update_installing() {
            return;
        }
        window.set_update_checking(true);
        window.set_update_available(false);
        window.set_update_status(if window.get_english_ui() {
            "Checking for public releases…".into()
        } else {
            "Buscando versiones públicas…".into()
        });
        *release_for_update_check.lock().unwrap() = None;
        let weak = window.as_weak();
        let release = release_for_update_check.clone();
        thread::spawn(move || {
            let result = crate::updates::latest_release();
            let _ = slint::invoke_from_event_loop(move || {
                if let Some(window) = weak.upgrade() {
                    window.set_update_checking(false);
                    match result {
                        Ok(Some(value)) => {
                            let status = if window.get_english_ui() {
                                if crate::updates::appimage_path().is_some() {
                                    format!("Version {} is available. Verified download is ready to install.", value.version)
                                } else {
                                    format!("Version {} is available: {}", value.version, value.url)
                                }
                            } else if crate::updates::appimage_path().is_some() {
                                format!("Versión {} disponible. Descarga verificada lista para instalar.", value.version)
                            } else {
                                format!("Versión {} disponible: {}", value.version, value.url)
                            };
                            window.set_update_status(status.into());
                            window.set_update_available(true);
                            *release.lock().unwrap() = Some(value);
                        }
                        Ok(None) => {
                            window.set_update_status(if window.get_english_ui() {
                                "Estante is up to date.".into()
                            } else {
                                "Estante está actualizado.".into()
                            });
                        }
                        Err(error) => {
                            window.set_update_status(
                                if window.get_english_ui() {
                                    format!("Could not check for updates: {error}")
                                } else {
                                    format!("No se pudo comprobar: {error}")
                                }
                                .into(),
                            );
                        }
                    }
                }
            });
        });
    });
    let weak_for_update_install = window.as_weak();
    window.on_install_update(move || {
        let Some(window) = weak_for_update_install.upgrade() else {
            return;
        };
        if window.get_update_checking() || window.get_update_installing() {
            return;
        }
        let Some(release) = update_release.lock().unwrap().clone() else {
            return;
        };
        let Some(path) = crate::updates::appimage_path() else {
            window.set_update_status(if window.get_english_ui() {
                "Integrated updates are only available in the AppImage.".into()
            } else {
                "La actualización integrada solo funciona desde el AppImage.".into()
            });
            return;
        };
        window.set_update_installing(true);
        window.set_update_status(if window.get_english_ui() {
            "Downloading and verifying the update…".into()
        } else {
            "Descargando y verificando la actualización…".into()
        });
        let weak = window.as_weak();
        thread::spawn(move || {
            let result = crate::updates::install_appimage(&release, &path);
            let _ = slint::invoke_from_event_loop(move || {
                if let Some(window) = weak.upgrade() {
                    window.set_update_installing(false);
                    let status = match result {
                        Ok(version) => {
                            window.set_update_available(false);
                            if window.get_english_ui() {
                                format!("Estante {version} installed. Close and reopen the application.")
                            } else {
                                format!("Estante {version} instalado. Cierra y vuelve a abrir la aplicación.")
                            }
                        }
                        Err(error) => if window.get_english_ui() {
                            format!("Could not install update: {error}")
                        } else {
                            format!("No se pudo instalar: {error}")
                        },
                    };
                    window.set_update_status(status.into());
                }
            });
        });
    });
    let preview_events = session_events_tx.clone();
    window.on_preview_screensaver(move || {
        let _ = preview_events.send(SessionEvent::Screensaver);
    });
    register_play_callback(
        &window,
        library_root.clone(),
        filtered_games.clone(),
        session_active.clone(),
        session_events_tx.clone(),
        settings.clone(),
        filters.clone(),
        saver_paths.clone(),
    );
    register_exit_and_tray_callbacks(
        &window,
        session_active.clone(),
        session_events_tx.clone(),
        tray_handle.clone(),
        tray_hidden.clone(),
        tray_starting.clone(),
        screensaver_image_generation.clone(),
        screensaver_image_requests.clone(),
    );
    register_settings_callbacks(
        &window,
        SettingsSaveContext {
            can_save,
            weak_window: window.as_weak(),
            root: root.clone(),
            settings: settings.clone(),
            ui_settings: ui_settings_for_save.clone(),
            saver_paths: saver_paths.clone(),
            games: all_games.clone(),
            categories: all_categories.clone(),
            activities: all_activities.clone(),
            filters: filters.clone(),
            visible_games: filtered_games.clone(),
            category_draft: category_draft.clone(),
            category_operations: category_draft_operations.clone(),
            category_filter_before_draft: category_filter_before_draft.clone(),
            category_edit_before_draft: category_edit_before_draft.clone(),
        },
    );

    let timer = start_runtime_timer(
        &window,
        poll_devices,
        RuntimeTimerContext {
            root: library.data_dir().to_path_buf(),
            category_draft: category_draft.clone(),
            category_operations: category_draft_operations.clone(),
            category_filter_before_draft: category_filter_before_draft.clone(),
            category_edit_before_draft: category_edit_before_draft.clone(),
            category_icon_generation: category_icon_request_generation.clone(),
            games: all_games.clone(),
            categories: all_categories.clone(),
            activities: all_activities.clone(),
            filters: filters.clone(),
            visible_games: filtered_games.clone(),
            session_active: session_active.clone(),
            session_events_tx: session_events_tx.clone(),
            session_events_rx,
            connectivity_states,
            launcher_states: launcher_states.clone(),
            launcher_pending: pending.clone(),
            icon_options: options.clone(),
            import_cancel: cancel.clone(),
            tray_handle: tray_handle.clone(),
            tray_hidden: tray_hidden.clone(),
            tray_starting: tray_starting.clone(),
            saver_paths: saver_paths.clone(),
            settings: settings.clone(),
            screensaver_generation: screensaver_image_generation.clone(),
            screensaver_requests: screensaver_image_requests.clone(),
            last_activity: last_activity.clone(),
            connectivity_requests: connectivity_requests.clone(),
        },
    );
    if window.get_check_updates_on_start() && restore.is_none() {
        window.invoke_check_updates();
    }
    Ok((window, timer))
}
