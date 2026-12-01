use super::super::*;

fn icon_preview(bytes: &[u8]) -> slint::Image {
    let Ok(pixels) = image::load_from_memory(bytes) else {
        return slint::Image::default();
    };
    let pixels = pixels.into_rgba8();
    slint::Image::from_rgba8(slint::SharedPixelBuffer::<slint::Rgba8Pixel>::clone_from_slice(
        pixels.as_raw(),
        pixels.width(),
        pixels.height(),
    ))
}

pub(super) struct RuntimeTimerContext {
    pub(super) root: PathBuf,
    pub(super) category_draft: Rc<RefCell<Option<CategoryDraftDirectory>>>,
    pub(super) category_operations: Rc<RefCell<Vec<CategoryDraftOperation>>>,
    pub(super) category_filter_before_draft: Rc<RefCell<Option<String>>>,
    pub(super) category_edit_before_draft: Rc<RefCell<Option<String>>>,
    pub(super) category_icon_generation: Rc<std::cell::Cell<u64>>,
    pub(super) games: Rc<RefCell<Vec<Game>>>,
    pub(super) categories: Rc<RefCell<Vec<String>>>,
    pub(super) activities: Rc<RefCell<HashMap<String, (String, String)>>>,
    pub(super) filters: Rc<RefCell<(String, String)>>,
    pub(super) visible_games: Rc<RefCell<Vec<Game>>>,
    pub(super) session_active: Arc<AtomicBool>,
    pub(super) session_events_tx: mpsc::Sender<SessionEvent>,
    pub(super) session_events_rx: mpsc::Receiver<SessionEvent>,
    pub(super) connectivity_states: mpsc::Receiver<crate::connectivity::State>,
    pub(super) launcher_states: Rc<VecModel<slint::SharedString>>,
    pub(super) launcher_pending: Rc<RefCell<[Option<(bool, Instant)>; LAUNCHERS.len()]>>,
    pub(super) icon_options: Rc<RefCell<Vec<crate::category_icons::IconOption>>>,
    pub(super) import_cancel: Arc<AtomicBool>,
    pub(super) tray_handle: Arc<Mutex<Option<ksni::blocking::Handle<EstanteTray>>>>,
    pub(super) tray_hidden: Arc<AtomicBool>,
    pub(super) tray_starting: Arc<AtomicBool>,
    pub(super) saver_paths: Rc<RefCell<Vec<String>>>,
    pub(super) settings: Rc<RefCell<Value>>,
    pub(super) screensaver_generation: Arc<AtomicU64>,
    pub(super) screensaver_requests: PendingScreensaverImageRequest,
    pub(super) last_activity: Rc<RefCell<Instant>>,
    pub(super) connectivity_requests: mpsc::Sender<crate::connectivity::Request>,
}

pub(super) fn start_runtime_timer(
    window: &ListWindow,
    poll_devices: bool,
    context: RuntimeTimerContext,
) -> slint::Timer {
    let RuntimeTimerContext {
        root,
        category_draft,
        category_operations,
        category_filter_before_draft,
        category_edit_before_draft,
        category_icon_generation: category_icon_request_generation,
        games: all_games,
        categories: all_categories,
        activities: all_activities,
        filters,
        visible_games: filtered_games,
        session_active,
        session_events_tx,
        session_events_rx,
        connectivity_states,
        launcher_states,
        launcher_pending,
        icon_options: options,
        import_cancel: cancel,
        tray_handle,
        tray_hidden,
        tray_starting,
        saver_paths,
        settings,
        screensaver_generation: screensaver_image_generation,
        screensaver_requests: screensaver_image_requests,
        last_activity,
        connectivity_requests,
    } = context;
    let gamepad = Rc::new(RefCell::new(if poll_devices {
        crate::controls::Gamepad::open().ok()
    } else {
        None
    }));
    let gamepad_for_timer = gamepad.clone();
    let timer_window = window.as_weak();
    let root_for_timer = root;
    let category_draft_for_timer = category_draft.clone();
    let category_operations_for_timer = category_operations.clone();
    let pending = launcher_pending;
    let cancel = cancel;
    let category_filter_before_timer = category_filter_before_draft.clone();
    let category_edit_before_timer = category_edit_before_draft.clone();
    let category_icon_generation_for_timer = category_icon_request_generation.clone();
    let games_for_timer = all_games.clone();
    let categories_for_timer = all_categories.clone();
    let activities_for_timer = all_activities.clone();
    let filters_for_timer = filters.clone();
    let visible_for_timer = filtered_games.clone();
    let active_for_timer = session_active.clone();
    let tray_handle_for_timer = tray_handle.clone();
    let tray_hidden_for_timer = tray_hidden.clone();
    let tray_starting_for_timer = tray_starting.clone();
    let saver_paths_for_timer = saver_paths.clone();
    let settings_for_timer = settings.clone();
    let screensaver_generation_for_timer = screensaver_image_generation.clone();
    let screensaver_requests_for_timer = screensaver_image_requests.clone();
    let activity_for_timer = last_activity.clone();
    let connectivity_for_timer = connectivity_requests.clone();
    let mut saver_index = 0usize;
    let mut saver_next = None;
    let mut gamepad_retry_at = Instant::now();
    let mut gamepad_connected = false;
    let mut virtual_cursor_active = false;
    let mut virtual_cursor_position = (0.0_f32, 0.0_f32);
    let mut virtual_cursor_tick = Instant::now();
    let mut keyboard_provider: Option<String> = None;
    let status_events = session_events_tx.clone();
    let mut checking_launchers = false;
    let mut launcher_scan_at = Instant::now();
    let mut status_clock_refresh_at = Instant::now();
    let mut battery_refresh_at = Instant::now();
    let mut connectivity_refresh_at = Instant::now();
    let mut bluetooth_devices_for_timer = Vec::<crate::connectivity::BluetoothDevice>::new();
    let timer = slint::Timer::default();
    timer.start(
        slint::TimerMode::Repeated,
        Duration::from_millis(16),
        move || {
            let Some(window) = timer_window.upgrade() else {
                return;
            };
            let now = Instant::now();
            if now.duration_since(status_clock_refresh_at) >= Duration::from_secs(1) {
                update_system_clock(&window);
                status_clock_refresh_at = now;
            }
            if now.duration_since(battery_refresh_at) >= Duration::from_secs(30) {
                update_battery_status(&window);
                battery_refresh_at = now;
            }
            if window.get_showing_settings()
                && window.get_settings_section() == 5
                && !window.get_connectivity_busy()
                && now.duration_since(connectivity_refresh_at) >= Duration::from_secs(10)
            {
                window.set_connectivity_busy(true);
                let _ = connectivity_for_timer.send(crate::connectivity::Request::Refresh);
                connectivity_refresh_at = now;
            }
            while let Ok(state) = connectivity_states.try_recv() {
                window.set_wifi_available(state.wifi_available);
                window.set_wifi_hardware_enabled(state.wifi_hardware_enabled);
                window.set_wifi_enabled(state.wifi_enabled);
                window.set_wifi_connected(state.wifi_connected);
                window.set_bluetooth_available(state.bluetooth_available);
                window.set_bluetooth_enabled(state.bluetooth_enabled);
                window.set_bluetooth_discoverable(state.bluetooth_discoverable);
                window.set_bluetooth_pairable(state.bluetooth_pairable);
                window.set_bluetooth_scanning(false);
                if bluetooth_devices_for_timer != state.bluetooth_devices {
                    let devices = state
                        .bluetooth_devices
                        .iter()
                        .map(|device| BluetoothDevice {
                            name: device.name.clone().into(),
                            address: device.address.clone().into(),
                            paired: device.paired,
                            connected: device.connected,
                        })
                        .collect::<Vec<_>>();
                    window.set_bluetooth_devices(ModelRc::from(Rc::new(VecModel::from(devices))));
                    bluetooth_devices_for_timer = state.bluetooth_devices.clone();
                }
                window.set_connectivity_error(state.error.into());
                window.set_connectivity_loaded(true);
                window.set_connectivity_busy(false);
            }
            while let Ok(event) = session_events_rx.try_recv() {
                match event {
                    SessionEvent::Started(behavior) => {
                        window.set_launching_game(false);
                        set_status(&window, "Juego en ejecución", "Game running");
                        if behavior == "tray" {
                            window.invoke_to_tray();
                        }
                    }
                    SessionEvent::TrayStarted(result) => {
                        tray_starting_for_timer.store(false, Ordering::Relaxed);
                        match result {
                            Ok(handle) => match window.window().hide() {
                                Ok(()) => {
                                    *tray_handle_for_timer.lock().unwrap() = Some(handle);
                                    tray_hidden_for_timer.store(true, Ordering::Relaxed);
                                    window.set_screensaver_active(false);
                                    cancel_screensaver_image_request(
                                        &screensaver_generation_for_timer,
                                        &screensaver_requests_for_timer,
                                    );
                                    *activity_for_timer.borrow_mut() = Instant::now();
                                }
                                Err(error) => {
                                    handle.shutdown().wait();
                                    set_status_error(
                                        &window,
                                        "No se pudo ocultar la ventana: ",
                                        "Could not hide the window: ",
                                        error,
                                    );
                                }
                            },
                            Err(error) => set_status_error(
                                &window,
                                "No hay bandeja del sistema disponible: ",
                                "No system tray is available: ",
                                error,
                            ),
                        }
                    }
                    SessionEvent::RestoreFromTray => {
                        if let Some(handle) = tray_handle_for_timer.lock().unwrap().take() {
                            handle.shutdown().wait();
                        }
                        tray_hidden_for_timer.store(false, Ordering::Relaxed);
                        window.set_screensaver_active(false);
                        cancel_screensaver_image_request(
                            &screensaver_generation_for_timer,
                            &screensaver_requests_for_timer,
                        );
                        saver_next = None;
                        *activity_for_timer.borrow_mut() = Instant::now();
                        if let Err(error) = window.show() {
                            set_status_error(
                                &window,
                                "No se pudo restaurar Estante: ",
                                "Could not restore Estante: ",
                                error,
                            );
                        }
                        window.window().set_minimized(false);
                        window.window().set_fullscreen(window.get_start_fullscreen());
                        window.set_focus_library_request(true);
                    }
                    SessionEvent::ExitFromTray => {
                        if active_for_timer.load(Ordering::Relaxed) {
                            set_status(
                                &window,
                                "Hay una partida en ejecución; espera a que termine para cerrar Estante.",
                                "A game is running; wait for it to finish before closing Estante.",
                            );
                        } else {
                            if let Some(handle) = tray_handle_for_timer.lock().unwrap().take() {
                                handle.shutdown().wait();
                            }
                            let _ = slint::quit_event_loop();
                        }
                    }
                    SessionEvent::Screensaver => {
                        if let Some(path) = saver_paths_for_timer.borrow().first() {
                            saver_index = 0;
                            window.set_screensaver_active(true);
                            request_screensaver_image(
                                &window,
                                path,
                                &screensaver_generation_for_timer,
                                &screensaver_requests_for_timer,
                            );
                            saver_next = Some(Instant::now() + screensaver_slide(&settings_for_timer.borrow()));
                        }
                    }
                    SessionEvent::LauncherAction(index, result) => {
                        if let Err(error) = result {
                            pending.borrow_mut()[index] = None;
                            launcher_states.set_row_data(index, "error".into());
                            set_status_error(&window, "No se pudo gestionar el lanzador: ", "Launcher action failed: ", error);
                        }
                        launcher_scan_at = Instant::now();
                    }
                    SessionEvent::LauncherSnapshot(result) => {
                        checking_launchers = false;
                        let Ok(running) = result else { continue; };
                        for (index, client) in LAUNCHERS.iter().enumerate() {
                            let open = running.contains(client);
                            let mut pending = pending.borrow_mut();
                            let state = match pending[index] {
                                Some((expected, until)) if open != expected && Instant::now() < until => {
                                    if expected { "opening" } else { "closing" }
                                }
                                Some((expected, _)) if open != expected => { pending[index] = None; "timeout" }
                                _ => { pending[index] = None; if open { "open" } else { "closed" } }
                            };
                            if launcher_states.row_data(index).as_deref() != Some(state) {
                                launcher_states.set_row_data(index, state.into());
                            }
                        }
                    }
                    SessionEvent::IconResults(provider, query, result) => {
                        if !window.get_showing_settings() || window.get_settings_section() != 2 {
                            window.set_icon_busy(false);
                            continue;
                        }
                        window.set_icon_busy(false);
                        if window.get_icon_query() != query || window.get_icon_provider() != provider { continue; }
                        match result {
                            Ok(found) => {
                                let labels = found.iter().map(|item| format!("{} · {} · {}", item.name, item.author, item.license).into()).collect::<Vec<_>>();
                                let previews = found.iter().map(|item| item.preview_png.map(icon_preview).unwrap_or_default()).collect::<Vec<_>>();
                                if found.is_empty() { set_status(&window, "Sin resultados.", "No results."); }
                                *options.borrow_mut() = found;
                                window.set_icon_results(ModelRc::new(VecModel::from(labels)));
                                window.set_icon_result_icons(ModelRc::new(VecModel::from(previews)));
                            }
                            Err(error) => set_status_error(&window, "Error al buscar iconos: ", "Icon search failed: ", error),
                        }
                    }
                    SessionEvent::IconDownloaded(generation, target, option, result) => {
                        if generation != category_icon_generation_for_timer.get() {
                            continue;
                        }
                        window.set_icon_busy(false);
                        if !window.get_showing_settings() || window.get_settings_section() != 2 {
                            continue;
                        }
                        let result = result.and_then(|path| {
                            let credit = json!({"name": option.name, "source": option.source, "author": option.author, "license": option.license, "provider": option.provider});
                            if category_draft_for_timer.borrow().is_none() {
                                let draft = CategoryDraftDirectory::create(&root_for_timer)
                                    .map_err(|error| error.to_string())?;
                                *category_draft_for_timer.borrow_mut() = Some(draft);
                            }
                            let draft_root = category_draft_for_timer
                                .borrow()
                                .as_ref()
                                .expect("category draft was initialized")
                                .path
                                .clone();
                            let operation = CategoryDraftOperation {
                                action: "icon".to_owned(),
                                name: target.clone(),
                                previous: path.to_string_lossy().into_owned(),
                                credit: Some(credit),
                            };
                            let mut library = Library::open(draft_root);
                            apply_category_draft_operation(&mut library, &operation)
                                .map_err(|error| error.to_string())?;
                            if category_operations_for_timer.borrow().is_empty() {
                                *category_filter_before_timer.borrow_mut() =
                                    Some(filters_for_timer.borrow().1.clone());
                                *category_edit_before_timer.borrow_mut() =
                                    Some(window.get_managed_category().to_string());
                            }
                            category_operations_for_timer
                                .borrow_mut()
                                .push(operation);
                            Ok(library)
                        });
                        match result {
                            Ok(library) => {
                                set_categories(&window, &library, &categories_for_timer.borrow());
                                window.invoke_save_settings();
                            }
                            Err(error) => set_status_error(&window, "No se pudo preparar el icono: ", "Could not prepare icon: ", error),
                        }
                    }
                    SessionEvent::ImportFinished(result) => {
                        window.set_import_scanning(false);
                        let library = Library::open(root_for_timer.clone());
                        let fresh_games = library.games();
                        let fresh_categories = library.categories(&fresh_games);
                        let fresh_activities = fresh_games
                            .iter()
                            .map(|game| (
                                game.id().to_owned(),
                                (library.activity_summary(game), library.activity_history_summary(game)),
                            ))
                            .collect::<HashMap<_, _>>();
                        *games_for_timer.borrow_mut() = fresh_games.clone();
                        *categories_for_timer.borrow_mut() = fresh_categories.clone();
                        *activities_for_timer.borrow_mut() = fresh_activities;
                        set_categories(&window, &library, &fresh_categories);
                        set_filtered_games(
                            &window,
                            &fresh_games,
                            &categories_for_timer.borrow(),
                            &activities_for_timer.borrow(),
                            &filters_for_timer,
                            &visible_for_timer,
                        );
                        let message = match result {
                            Ok(ImportOutcome::Scraped(updated, issues, messages)) => {
                                let mut summary = if window.get_english_ui() {
                                    format!("{updated} games updated · {issues} issues")
                                } else {
                                    format!("{updated} juegos actualizados · {issues} incidencias")
                                };
                                for message in messages { summary.push_str(" · "); summary.push_str(&message); }
                                summary
                            }
                            Ok(ImportOutcome::Restored(count)) => {
                                if window.get_english_ui() {
                                    format!("{count} games restored.")
                                } else {
                                    format!("{count} juegos restaurados.")
                                }
                            }
                            Ok(ImportOutcome::Scanned { added, total }) => {
                                if cancel.load(Ordering::Acquire) {
                                    if window.get_english_ui() { format!("Scan cancelled: {added} new, {total} found.") } else { format!("Escaneo cancelado: {added} nuevos, {total} encontrados.") }
                                } else if window.get_english_ui() {
                                    format!("Scan complete: {added} new, {total} found.")
                                } else {
                                    format!("Escaneo completado: {added} nuevos, {total} encontrados.")
                                }
                            }
                            Err(error) => {
                                if window.get_english_ui() {
                                    format!("Import failed: {error}")
                                } else {
                                    format!("No se pudo importar: {error}")
                                }
                            }
                        };
                        window.set_save_message(message.into());
                    }
                    SessionEvent::Warning(error) => {
                        set_status_error(
                            &window,
                            "No se pudo ocultar Estante; la partida seguirá supervisada: ",
                            "Could not hide Estante; the game remains supervised: ",
                            error,
                        );
                    }
                    SessionEvent::Handoff(folder, acknowledged) => {
                        let handed_off = std::fs::write(folder.join("handoff"), []).is_ok();
                        let _ = acknowledged.send(handed_off);
                        if handed_off {
                            SUPERVISOR_HANDOFF_EXIT.store(true, Ordering::Relaxed);
                            let _ = slint::quit_event_loop();
                        } else {
                            let _ = std::fs::write(folder.join("cancel"), []);
                            set_status(
                                &window,
                                "No se pudo transferir la supervisión de la partida; Estante seguirá abierto.",
                                "Could not hand off game supervision; Estante will stay open.",
                            );
                        }
                    }
                    SessionEvent::Finished(result) => {
                    window.set_screensaver_active(false);
                    cancel_screensaver_image_request(
                        &screensaver_generation_for_timer,
                        &screensaver_requests_for_timer,
                    );
                    saver_next = None;
                    active_for_timer.store(false, Ordering::Relaxed);
                    window.set_game_session_active(false);
                    window.set_launching_game(false);
                    {
                        let library = Library::open(root_for_timer.clone());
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
                        sync_recent_games_widget(&window, &library, &fresh_games);
                        *games_for_timer.borrow_mut() = fresh_games.clone();
                        *categories_for_timer.borrow_mut() = fresh_categories.clone();
                        *activities_for_timer.borrow_mut() = fresh_activities;
                        set_categories(&window, &library, &fresh_categories);
                        set_filtered_games(
                            &window,
                            &fresh_games,
                            &categories_for_timer.borrow(),
                            &activities_for_timer.borrow(),
                            &filters_for_timer,
                            &visible_for_timer,
                        );
                        match result {
                            Ok(()) => set_status(
                                &window,
                                "Partida finalizada; actividad guardada.",
                                "Game finished; activity saved.",
                            ),
                            Err(error) => set_status_error(
                                &window,
                                "Partida finalizada; no se pudo guardar la actividad: ",
                                "Game finished; could not save activity: ",
                                error,
                            ),
                        }
                    }
                }
                }
            }
            if window.get_screensaver_active()
                && saver_next.is_some_and(|deadline| Instant::now() >= deadline)
                && !saver_paths_for_timer.borrow().is_empty()
            {
                let paths = saver_paths_for_timer.borrow();
                saver_index = (saver_index + 1) % paths.len();
                request_screensaver_image(
                    &window,
                    &paths[saver_index],
                    &screensaver_generation_for_timer,
                    &screensaver_requests_for_timer,
                );
                saver_next = Some(Instant::now() + screensaver_slide(&settings_for_timer.borrow()));
            }
            let current_settings = settings_for_timer.borrow();
            if current_settings
                .get("screensaver_enabled")
                .and_then(Value::as_bool)
                .unwrap_or(false)
                && !window.get_screensaver_active()
                && !tray_hidden_for_timer.load(Ordering::Relaxed)
                && !active_for_timer.load(Ordering::Relaxed)
                && activity_for_timer.borrow().elapsed() >= screensaver_idle(&current_settings)
                && !saver_paths_for_timer.borrow().is_empty()
            {
                saver_index = 0;
                let paths = saver_paths_for_timer.borrow();
                window.set_screensaver_active(true);
                request_screensaver_image(
                    &window,
                    &paths[saver_index],
                    &screensaver_generation_for_timer,
                    &screensaver_requests_for_timer,
                );
                saver_next = Some(Instant::now() + screensaver_slide(&current_settings));
            }
            drop(current_settings);
            if poll_devices && !checking_launchers && Instant::now() >= launcher_scan_at {
                checking_launchers = true;
                launcher_scan_at = Instant::now() + Duration::from_secs(3);
                let events = status_events.clone();
                thread::spawn(move || { let _ = events.send(SessionEvent::LauncherSnapshot(crate::launchers::running_clients())); });
            }
            let settings_cursor_mode = window.get_showing_settings()
                && window.get_controller_input_active()
                && !window.get_keyboard_visible();
            let mut cursor_axis = (0.0_f32, 0.0_f32);
            let mut scroll_axis = (0.0_f32, 0.0_f32);
            let actions = {
                let mut gamepad = gamepad_for_timer.borrow_mut();
                if poll_devices && gamepad.is_none() && Instant::now() >= gamepad_retry_at {
                    gamepad_retry_at = Instant::now() + Duration::from_secs(2);
                    *gamepad = crate::controls::Gamepad::open().ok();
                }
                let actions = gamepad
                    .as_mut()
                    .map(|gamepad| {
                        let actions = gamepad.poll(
                            !window.window().is_minimized()
                                && !tray_hidden_for_timer.load(Ordering::Relaxed),
                            settings_cursor_mode,
                        );
                        cursor_axis = gamepad.cursor_axis();
                        scroll_axis = gamepad.scroll_axis();
                        actions
                    })
                    .unwrap_or_default();
                let connected = gamepad
                    .as_ref()
                    .is_some_and(crate::controls::Gamepad::is_connected);
                if connected != gamepad_connected {
                    gamepad_connected = connected;
                    window.set_controller_input_active(connected);
                }
                actions
            };
            if settings_cursor_mode && gamepad_connected {
                let now = Instant::now();
                let elapsed = now.duration_since(virtual_cursor_tick).as_secs_f32().min(0.05);
                virtual_cursor_tick = now;
                let scale = window.window().scale_factor();
                let size = window.window().size();
                let width = size.width as f32 / scale;
                let height = size.height as f32 / scale;
                if !virtual_cursor_active {
                    virtual_cursor_position = (width / 2.0, height / 2.0);
                    virtual_cursor_active = true;
                } else {
                    virtual_cursor_position.0 =
                        (virtual_cursor_position.0 + cursor_axis.0 * 900.0 * elapsed)
                            .clamp(0.0, width);
                    virtual_cursor_position.1 =
                        (virtual_cursor_position.1 + cursor_axis.1 * 900.0 * elapsed)
                            .clamp(0.0, height);
                }
                window.set_virtual_cursor_x(virtual_cursor_position.0);
                window.set_virtual_cursor_y(virtual_cursor_position.1);
                window.set_virtual_cursor_visible(true);
                let _ = window
                    .window()
                    .dispatch_event_with_result(WindowEvent::PointerMoved {
                        position: LogicalPosition::new(
                            virtual_cursor_position.0,
                            virtual_cursor_position.1,
                        ),
                    });
                let delta_x = -scroll_axis.0 * 900.0 * elapsed;
                let delta_y = -scroll_axis.1 * 900.0 * elapsed;
                if delta_x != 0.0 || delta_y != 0.0 {
                    let _ = window.window().dispatch_event_with_result(
                        WindowEvent::PointerScrolled {
                            position: LogicalPosition::new(
                                virtual_cursor_position.0,
                                virtual_cursor_position.1,
                            ),
                            delta_x,
                            delta_y,
                        },
                    );
                }
            } else {
                virtual_cursor_active = false;
                window.set_virtual_cursor_visible(false);
                virtual_cursor_tick = Instant::now();
            }
            for action in actions {
                if action == "home" {
                    let _ = status_events.send(SessionEvent::RestoreFromTray);
                    continue;
                }
                if !settings_cursor_mode {
                    let _ = window
                        .window()
                        .with_winit_window(|native_window| native_window.set_cursor_visible(false));
                }
                window.set_controller_input_active(true);
                *activity_for_timer.borrow_mut() = Instant::now();
                if keyboard_provider.is_some() && (action == "back" || action == "search") {
                    if let Some(provider) = keyboard_provider.take() { let _ = crate::system_keyboard::hide(&provider); }
                    continue;
                }
                if !window.get_keyboard_visible() && ((action == "search"
                    && (window.get_library_active() || window.get_text_input_focused())) || action == "confirm" && window.get_text_input_focused())
                {
                    if !window.get_text_input_focused() {
                        window.invoke_focus_search();
                    }
                    let current_settings = settings_for_timer.borrow();
                    let mode = current_settings
                        .get("onscreen_keyboard")
                        .and_then(Value::as_str)
                        .unwrap_or("auto");
                    let fallback = current_settings
                        .get("keyboard_fallback")
                        .and_then(Value::as_bool)
                        .unwrap_or(true);
                    if let Some(provider) = keyboard_provider.take() {
                        let _ = crate::system_keyboard::hide(&provider);
                    }
                    match mode {
                        "disabled" => window.set_keyboard_visible(false),
                        "builtin" => window.set_keyboard_visible(true),
                        _ => match crate::system_keyboard::open(mode) {
                            Ok(provider) => {
                                window.set_keyboard_visible(false);
                                keyboard_provider = Some(provider);
                            }
                            Err(error) if fallback => {
                                window.set_keyboard_visible(true);
                                window.set_save_message(
                                    if window.get_english_ui() {
                                        format!("{error} Estante's keyboard will be used instead.")
                                    } else {
                                        format!("{error} Se usará el teclado de Estante.")
                                    }
                                    .into(),
                                );
                            }
                            Err(error) => {
                                window.set_keyboard_visible(false);
                                set_status_error(
                                    &window,
                                    "No se pudo abrir el teclado del sistema: ",
                                    "Could not open the system keyboard: ",
                                    error,
                                );
                            }
                        },
                    }
                    continue;
                }
                if action == "confirm" && settings_cursor_mode && virtual_cursor_active {
                    let position = LogicalPosition::new(
                        virtual_cursor_position.0,
                        virtual_cursor_position.1,
                    );
                    let _ = window
                        .window()
                        .dispatch_event_with_result(WindowEvent::PointerPressed {
                            position,
                            button: PointerEventButton::Left,
                        });
                    let _ = window
                        .window()
                        .dispatch_event_with_result(WindowEvent::PointerReleased {
                            position,
                            button: PointerEventButton::Left,
                        });
                    window.set_controller_input_active(true);
                    continue;
                }
                if window.get_screensaver_active() {
                    window.set_screensaver_active(false);
                    saver_next = None;
                } else if action == "exit" && active_for_timer.load(Ordering::Relaxed) {
                    set_status(
                        &window,
                        "Hay una partida en ejecución; espera a que termine para cerrar Estante.",
                        "A game is running; wait for it to finish before closing Estante.",
                    );
                } else {
                    if matches!(action, "back" | "exit" | "save")
                        && let Some(provider) = keyboard_provider.take()
                    {
                        let _ = crate::system_keyboard::hide(&provider);
                    }
                    handle_action(&window, action);
                    window.set_controller_input_active(true);
                }
            }
        },
    );
    timer
}
