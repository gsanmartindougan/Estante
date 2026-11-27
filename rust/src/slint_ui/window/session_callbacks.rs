use super::super::*;

pub(super) fn register_play_callback(
    window: &ListWindow,
    library_root: PathBuf,
    visible_for_play: Rc<RefCell<Vec<Game>>>,
    session_active: Arc<AtomicBool>,
    session_events_tx: mpsc::Sender<SessionEvent>,
    settings: Rc<RefCell<Value>>,
    filters: Rc<RefCell<(String, String)>>,
    saver_paths: Rc<RefCell<Vec<String>>>,
) {
    let active_for_play = session_active.clone();
    let events_for_play = session_events_tx.clone();
    let settings_for_play = settings.clone();
    let filters_for_play = filters.clone();
    let saver_paths_for_play = saver_paths.clone();
    let weak_for_play = window.as_weak();
    let launch_generation = Arc::new(AtomicU64::new(0));
    window.on_play_selected(move || {
        let Some(window) = weak_for_play.upgrade() else {
            return;
        };
        if !window.get_library_active() {
            return;
        }
        let visible = visible_for_play.borrow();
        let Some(game) = visible.get(window.get_selected_index() as usize) else {
            return;
        };
        if active_for_play.swap(true, Ordering::Relaxed) {
            return;
        }
        window.set_session_title(game.title().into());
        window.set_session_id(game.id().into());
        let cover = window.get_games().row_data(window.get_selected_index() as usize).map(|row| {
            if row.cover_image.size().width > 0 {
                row.cover_image
            } else {
                row.square_cover_image
            }
        }).unwrap_or_default();
        window.set_session_cover(cover);
        window.set_launch_background(window.get_selected_background_image());
        window.set_launching_game(true);
        let status = if window.get_english_ui() {
            format!("Starting {}…", game.title())
        } else {
            format!("Iniciando {}…", game.title())
        };
        window.set_save_message(status.into());

        let banner = if window.get_background_source() == "global" {
            crate::resolve_background_setting(window.get_global_background().as_str())
        } else {
            game.field("banner").unwrap_or_default().to_owned()
        };
        let background_size = background_sizes(background_viewport_size(
            (
                window.get_background_width().max(1) as u32,
                window.get_background_height().max(1) as u32,
            ),
            window.window().scale_factor(),
        ))
        .1;
        let request = launch_generation.fetch_add(1, Ordering::Release).wrapping_add(1);
        if !banner.is_empty() {
            let generation = launch_generation.clone();
            let weak = window.as_weak();
            thread::spawn(move || {
                let Some(pixels) = load_background_pixels(clean_image_path(&banner), false, &mut None, background_size) else { return; };
                let pixels = blur_background_image(&pixels, 20);
                let _ = weak.upgrade_in_event_loop(move |window| {
                    if window.get_launching_game() && background_request_is_current(&generation, request) {
                        window.set_launch_background(Image::from_rgba8(SharedPixelBuffer::clone_from_slice(
                            pixels.as_raw(), pixels.width(), pixels.height(),
                        )));
                    }
                });
            });
        }
        let behavior_for_play = settings_for_play
            .borrow()
            .get("playing_behavior")
            .and_then(Value::as_str)
            .unwrap_or("none")
            .to_owned();
        let (query, category) = filters_for_play.borrow().clone();
        let saver_paths = saver_paths_for_play.borrow().clone();
        match Library::open(library_root.clone()).launch(game) {
            Ok((mut child, token)) => {
                window.set_game_session_active(true);
                let game_id = game.id().to_owned();
                let game = game.clone();
                let launcher_pid = child.id();
                let started = chrono_utc_now();
                let began = Instant::now();
                let root = library_root.clone();
                let events = events_for_play.clone();
                thread::spawn(move || {
                    let mut child_code = None;
                    let mut child_exited = false;
                    let mut observed_game = false;
                    let mut started_notified = false;
                    loop {
                        if !child_exited {
                            match child.try_wait() {
                                Ok(Some(status)) => {
                                    child_code = status.code();
                                    child_exited = true;
                                }
                                Ok(None) => (),
                                Err(_) => child_exited = true,
                            }
                        }
                        let processes =
                            Library::matching_game_processes(&game, launcher_pid, &token);
                        if !started_notified
                            && !processes.is_empty()
                            && began.elapsed() >= Duration::from_secs(25)
                        {
                            let _ = events.send(SessionEvent::Started(behavior_for_play.clone()));
                            started_notified = true;
                            match behavior_for_play.as_str() {
                                "tray" => (),
                                "screensaver" if !saver_paths.is_empty() => {
                                    let _ = events.send(SessionEvent::Screensaver);
                                }
                                "hide" => {
                                    let handoff = crate::supervisor::Handoff {
                                        game_id: game_id.clone(),
                                        launcher_pid,
                                        token: token.clone(),
                                        root: root.clone(),
                                        started_at: started.clone(),
                                        started_uptime: crate::supervisor::uptime_seconds().unwrap_or_default() - began.elapsed().as_secs_f64(),
                                        restore: json!({"query": query, "category": category, "selected": game_id}),
                                    };
                                    match crate::supervisor::prepare(handoff) {
                                        Ok(folder) => {
                                            let (ack, acknowledged) = mpsc::channel();
                                            if events.send(SessionEvent::Handoff(folder.clone(), ack)).is_ok()
                                                && acknowledged.recv_timeout(Duration::from_secs(3)).unwrap_or(false)
                                            {
                                                break;
                                            }
                                            let _ = std::fs::write(folder.join("cancel"), []);
                                        }
                                        Err(error) => { let _ = events.send(SessionEvent::Warning(error)); }
                                    }
                                }
                                _ => (),
                            }
                        }
                        observed_game |= !processes.is_empty();
                        let launch_failed =
                            !observed_game && began.elapsed() >= Duration::from_secs(90);
                        if child_exited
                            && processes.is_empty()
                            && (observed_game || launch_failed || game.kind() == "local"
                                || child_code.is_some_and(|code| code != 0))
                        {
                            let seconds = began.elapsed().as_secs();
                            let mut library = Library::open(root);
                            let result = library
                                .record_session(&game_id, seconds, &started, child_code)
                                .map_err(|error| error.to_string());
                            let _ = events.send(SessionEvent::Finished(result));
                            break;
                        }
                        thread::sleep(Duration::from_millis(500));
                    }
                });
            }
            Err(error) => {
                active_for_play.store(false, Ordering::Relaxed);
                window.set_game_session_active(false);
                window.set_launching_game(false);
                set_status_error(&window, "No se pudo iniciar: ", "Could not start: ", error);
            }
        }
    });
}

pub(super) fn register_exit_and_tray_callbacks(
    window: &ListWindow,
    session_active: Arc<AtomicBool>,
    session_events_tx: mpsc::Sender<SessionEvent>,
    tray_handle: Arc<Mutex<Option<ksni::blocking::Handle<EstanteTray>>>>,
    tray_hidden: Arc<AtomicBool>,
    tray_starting: Arc<AtomicBool>,
    screensaver_image_generation: Arc<AtomicU64>,
    screensaver_image_requests: PendingScreensaverImageRequest,
) {
    let active_for_close = session_active.clone();
    let weak_for_close = window.as_weak();
    window.on_close_window(move || {
        if active_for_close.load(Ordering::Relaxed) {
            if let Some(window) = weak_for_close.upgrade() {
                set_status(
                    &window,
                    "Hay una partida en ejecución; espera a que termine para cerrar Estante.",
                    "A game is running; wait for it to finish before closing Estante.",
                );
            }
        } else {
            slint::quit_event_loop().unwrap_or(());
        }
    });
    let active_for_native_close = session_active.clone();
    let weak_for_native_close = window.as_weak();
    window.window().on_close_requested(move || {
        if active_for_native_close.load(Ordering::Relaxed) {
            if let Some(window) = weak_for_native_close.upgrade() {
                set_status(
                    &window,
                    "Hay una partida en ejecución; espera a que termine para cerrar Estante.",
                    "A game is running; wait for it to finish before closing Estante.",
                );
            }
            slint::CloseRequestResponse::KeepWindowShown
        } else {
            let _ = slint::quit_event_loop();
            slint::CloseRequestResponse::HideWindow
        }
    });
    let weak_for_tray = window.as_weak();
    let events_for_tray = session_events_tx.clone();
    let tray_starting_for_tray = tray_starting.clone();
    let tray_handle_for_tray = tray_handle.clone();
    let tray_hidden_for_tray = tray_hidden.clone();
    let generation_for_tray = screensaver_image_generation.clone();
    let requests_for_tray = screensaver_image_requests.clone();
    window.on_to_tray(move || {
        if let Some(window) = weak_for_tray.upgrade() {
            if tray_handle_for_tray.lock().unwrap().is_some() {
                if window.window().hide().is_ok() {
                    tray_hidden_for_tray.store(true, Ordering::Relaxed);
                    window.set_screensaver_active(false);
                    cancel_screensaver_image_request(&generation_for_tray, &requests_for_tray);
                }
                return;
            }
            if tray_starting_for_tray.swap(true, Ordering::Relaxed) {
                return;
            }
            window.set_save_message(if window.get_english_ui() {
                "Connecting to the system tray…".into()
            } else {
                "Conectando con la bandeja del sistema…".into()
            });
            let events = events_for_tray.clone();
            let tray = EstanteTray {
                events: events.clone(),
                english: window.get_english_ui(),
            };
            thread::spawn(move || {
                use ksni::blocking::TrayMethods;
                let result = tray.spawn().map_err(|error| error.to_string());
                let _ = events.send(SessionEvent::TrayStarted(result));
            });
        }
    });
}
