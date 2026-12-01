use super::super::*;

pub(super) struct SettingsSaveContext {
    pub(super) can_save: bool,
    pub(super) weak_window: slint::Weak<ListWindow>,
    pub(super) root: PathBuf,
    pub(super) settings: Rc<RefCell<Value>>,
    pub(super) ui_settings: Rc<RefCell<Value>>,
    pub(super) saver_paths: Rc<RefCell<Vec<String>>>,
    pub(super) games: Rc<RefCell<Vec<Game>>>,
    pub(super) categories: Rc<RefCell<Vec<String>>>,
    pub(super) activities: Rc<RefCell<HashMap<String, (String, String)>>>,
    pub(super) filters: Rc<RefCell<(String, String)>>,
    pub(super) visible_games: Rc<RefCell<Vec<Game>>>,
    pub(super) category_draft: Rc<RefCell<Option<CategoryDraftDirectory>>>,
    pub(super) category_operations: Rc<RefCell<Vec<CategoryDraftOperation>>>,
    pub(super) category_filter_before_draft: Rc<RefCell<Option<String>>>,
    pub(super) category_edit_before_draft: Rc<RefCell<Option<String>>>,
}

pub(super) fn register_settings_callbacks(window: &ListWindow, context: SettingsSaveContext) {
    let can_save = context.can_save;
    let weak_window = context.weak_window;
    let root = context.root;
    let settings_for_save = context.settings;
    let ui_settings_for_save_callback = context.ui_settings;
    let saver_paths_for_save = context.saver_paths;
    let games_for_save = context.games.clone();
    let games_for_category_save = context.games.clone();
    let categories_for_category_save = context.categories.clone();
    let activities_for_category_save = context.activities.clone();
    let filters_for_category_save = context.filters.clone();
    let visible_for_category_save = context.visible_games.clone();
    let category_draft = context.category_draft;
    let category_draft_operations = context.category_operations;
    let category_filter_before_draft = context.category_filter_before_draft;
    let category_edit_before_draft = context.category_edit_before_draft;
    let games_for_umu = context.games.clone();
    let root_for_default_proton = root.clone();
    let weak_for_default_proton = weak_window.clone();
    window.on_save_umu_default_proton(move |path| {
        let Some(window) = weak_for_default_proton.upgrade() else {
            return;
        };
        if !can_save {
            return;
        }
        if !window
            .get_umu_proton_paths()
            .iter()
            .any(|candidate| candidate.as_str() == path.as_str())
        {
            set_status(
                &window,
                "Selecciona una versión de Proton detectada o guardada.",
                "Select a detected or saved Proton version.",
            );
            return;
        }
        let mut settings = match Library::open(root_for_default_proton.clone()).settings() {
            Ok(value) if value.is_object() => value,
            Ok(_) => {
                set_status(
                    &window,
                    "Los ajustes deben ser un objeto JSON.",
                    "Settings must be a JSON object.",
                );
                return;
            }
            Err(error) => {
                set_status_error(
                    &window,
                    "No se pudieron leer los ajustes: ",
                    "Could not read settings: ",
                    error,
                );
                return;
            }
        };
        settings["umu_default_proton_path"] = json!(path.as_str());
        match Library::save_settings_at(&root_for_default_proton, &settings) {
            Ok(()) => set_status(
                &window,
                "Proton predeterminado de UMU guardado.",
                "Default UMU Proton saved.",
            ),
            Err(error) => set_status_error(
                &window,
                "No se pudo guardar Proton predeterminado: ",
                "Could not save default Proton: ",
                error,
            ),
        }
    });
    let root_for_umu = root.clone();
    let weak_for_umu = weak_window.clone();
    window.on_save_umu_profile(move |id, name, path, make_default| {
        let Some(window) = weak_for_umu.upgrade() else {
            return;
        };
        let mut settings = match Library::open(root_for_umu.clone()).settings() {
            Ok(value) if value.is_object() => value,
            Ok(_) => {
                set_status(
                    &window,
                    "Los ajustes deben ser un objeto JSON.",
                    "Settings must be a JSON object.",
                );
                return;
            }
            Err(error) => {
                set_status_error(
                    &window,
                    "No se pudieron leer los ajustes: ",
                    "Could not read settings: ",
                    error,
                );
                return;
            }
        };
        let mut rows = settings
            .get("umu_prefix_profiles")
            .and_then(Value::as_array)
            .cloned()
            .unwrap_or_default();
        let name = name.trim().to_owned();
        let path = path.trim().to_owned();
        if name.is_empty() || path.is_empty() || path.contains('\0') {
            set_status(
                &window,
                "Indica un nombre y una ruta válidos.",
                "Enter a valid name and path.",
            );
            return;
        }
        if rows.iter().any(|row| {
            row.get("name")
                .and_then(Value::as_str)
                .is_some_and(|other| {
                    other.eq_ignore_ascii_case(&name)
                        && row.get("id").and_then(Value::as_str) != Some(id.as_str())
                })
                || row.get("path").and_then(Value::as_str) == Some(path.as_str())
                    && row.get("id").and_then(Value::as_str) != Some(id.as_str())
        }) {
            set_status(
                &window,
                "El nombre y la ruta deben ser únicos.",
                "Profile names and paths must be unique.",
            );
            return;
        }
        let profile_id = if id.is_empty() {
            format!(
                "umu-profile-{}",
                std::time::SystemTime::now()
                    .duration_since(std::time::UNIX_EPOCH)
                    .unwrap_or_default()
                    .as_nanos()
            )
        } else {
            id.to_string()
        };
        let row = json!({"id":profile_id,"name":name,"path":path});
        if let Some(existing) = rows
            .iter_mut()
            .find(|row| row.get("id").and_then(Value::as_str) == Some(id.as_str()))
        {
            *existing = row;
        } else {
            rows.push(row);
        }
        settings["umu_prefix_profiles"] = Value::Array(rows);
        if make_default
            || settings
                .get("umu_default_prefix_profile")
                .and_then(Value::as_str)
                .is_none()
        {
            settings["umu_default_prefix_profile"] = json!(profile_id);
        }
        match Library::save_settings_at(&root_for_umu, &settings) {
            Ok(()) => {
                let games = games_for_umu.borrow();
                sync_umu_profiles(&window, &settings, &games);
                window.set_umu_profile_edit_id(profile_id.clone().into());
                window.set_umu_profile_default_checked(
                    settings["umu_default_prefix_profile"].as_str() == Some(profile_id.as_str()),
                );
                set_status(&window, "Perfil UMU guardado.", "UMU profile saved.");
            }
            Err(error) => set_status_error(
                &window,
                "No se pudo guardar el perfil: ",
                "Could not save profile: ",
                error,
            ),
        }
    });
    let root_for_umu_delete = root.clone();
    let weak_for_umu_delete = weak_window.clone();
    let games_for_umu_delete = context.games.clone();
    window.on_delete_umu_profile(move |id| {
        let Some(window) = weak_for_umu_delete.upgrade() else {
            return;
        };
        if games_for_umu_delete
            .borrow()
            .iter()
            .any(|game| game.field("umu_prefix_profile") == Some(id.as_str()))
        {
            set_status(
                &window,
                "No se puede eliminar: hay juegos que usan este perfil.",
                "Cannot delete: games use this profile.",
            );
            return;
        }
        let mut settings = match Library::open(root_for_umu_delete.clone()).settings() {
            Ok(value) => value,
            Err(error) => {
                set_status_error(
                    &window,
                    "No se pudieron leer los ajustes: ",
                    "Could not read settings: ",
                    error,
                );
                return;
            }
        };
        if let Some(rows) = settings
            .get_mut("umu_prefix_profiles")
            .and_then(Value::as_array_mut)
        {
            rows.retain(|row| row.get("id").and_then(Value::as_str) != Some(id.as_str()));
        }
        if settings
            .get("umu_default_prefix_profile")
            .and_then(Value::as_str)
            == Some(id.as_str())
        {
            settings
                .as_object_mut()
                .unwrap()
                .remove("umu_default_prefix_profile");
        }
        match Library::save_settings_at(&root_for_umu_delete, &settings) {
            Ok(()) => {
                let games = games_for_umu_delete.borrow();
                sync_umu_profiles(&window, &settings, &games);
                set_status(&window, "Perfil eliminado.", "Profile deleted.");
            }
            Err(error) => set_status_error(
                &window,
                "No se pudo eliminar el perfil: ",
                "Could not delete profile: ",
                error,
            ),
        }
    });
    let weak_for_umu_choose = weak_window.clone();
    let root_for_umu_choose = root.clone();
    window.on_choose_umu_directory(move || {
        let Some(window) = weak_for_umu_choose.upgrade() else {
            return;
        };
        let target = window.get_umu_directory_picker_target().to_string();
        if matches!(
            target.as_str(),
            "new-game-path"
                | "new-pre-launch-script"
                | "new-post-launch-script"
                | "edit-pre-launch-script"
                | "edit-post-launch-script"
                | "run-prefix-program"
        ) {
            let selected =
                std::path::PathBuf::from(window.get_artwork_browser_selected_path().to_string());
            let selected = match selected.canonicalize() {
                Ok(path) if path.is_file() => path,
                Ok(_) => {
                    set_status(
                        &window,
                        "Selecciona un archivo ejecutable.",
                        "Select an executable file.",
                    );
                    return;
                }
                Err(error) => {
                    set_status_error(
                        &window,
                        "No se pudo usar el archivo: ",
                        "Could not use file: ",
                        error,
                    );
                    return;
                }
            };
            let extension = selected
                .extension()
                .and_then(|extension| extension.to_str())
                .map(str::to_ascii_lowercase);
            let selected_path = selected.to_string_lossy().into_owned();
            let selected_command = shell_quote(&selected_path);
            match target.as_str() {
                "new-game-path" => {
                    let supported = if window.get_new_game_use_umu() {
                        extension.as_deref() == Some("exe")
                    } else {
                        matches!(extension.as_deref(), Some("sh" | "appimage"))
                    };
                    if !supported {
                        set_status(
                            &window,
                            "El archivo no coincide con el tipo de juego seleccionado.",
                            "The file does not match the selected game type.",
                        );
                        return;
                    }
                    window.set_new_path(selected_path.into());
                }
                "new-pre-launch-script" => {
                    window.set_new_umu_pre_launch_script(selected_command.into());
                }
                "new-post-launch-script" => {
                    window.set_new_umu_post_launch_script(selected_command.into());
                }
                "edit-pre-launch-script" => {
                    window.set_edit_umu_pre_launch_script(selected_command.into());
                }
                "edit-post-launch-script" => {
                    window.set_edit_umu_post_launch_script(selected_command.into());
                }
                "run-prefix-program" => {
                    if extension.as_deref() != Some("exe") {
                        set_status(
                            &window,
                            "Selecciona un archivo .exe.",
                            "Select a .exe file.",
                        );
                        return;
                    }
                    if window.get_game_session_active() {
                        set_status(
                            &window,
                            "Cierra el juego antes de ejecutar otra aplicación en el prefix.",
                            "Close the game before running another application in its prefix.",
                        );
                        return;
                    }
                    if let Err(error) = launch_umu_prefix_tool(
                        &window,
                        &root_for_umu_choose,
                        window.get_edit_id().as_str(),
                        "run-prefix-program",
                        Some(std::path::Path::new(&selected_path)),
                    ) {
                        set_status_error(
                            &window,
                            "No se pudo ejecutar el programa en el prefix: ",
                            "Could not run the program in the prefix: ",
                            error,
                        );
                        return;
                    }
                }
                _ => unreachable!(),
            }
            window.set_umu_directory_picker_target("".into());
            window.set_artwork_browsing(false);
            window.set_showing_artwork(false);
            return;
        }
        let selected = std::path::PathBuf::from(window.get_artwork_folder().to_string());
        let selected = match selected.canonicalize() {
            Ok(path) if path.is_dir() => path,
            Ok(_) => {
                set_status(
                    &window,
                    "La ruta seleccionada no es una carpeta.",
                    "The selected path is not a folder.",
                );
                return;
            }
            Err(error) => {
                set_status_error(
                    &window,
                    "No se pudo usar la carpeta: ",
                    "Could not use folder: ",
                    error,
                );
                return;
            }
        };
        let path: slint::SharedString = selected.to_string_lossy().into_owned().into();
        match target.as_str() {
            "prefix-profile" => window.set_umu_profile_edit_path(path),
            "new-prefix" => window.set_new_umu_prefix_path(path),
            "edit-prefix" => window.set_edit_umu_prefix_path(path),
            _ => {
                return;
            }
        }
        window.set_umu_directory_picker_target("".into());
        window.set_artwork_browsing(false);
        window.set_showing_artwork(false);
    });
    let weak_for_umu_tool = weak_window.clone();
    let root_for_umu_tool = root.clone();
    window.on_run_umu_prefix_tool(move |game_id, action| {
        let Some(window) = weak_for_umu_tool.upgrade() else {
            return;
        };
        if window.get_game_session_active() {
            set_status(
                &window,
                "Cierra el juego antes de abrir una herramienta del prefix.",
                "Close the game before opening a prefix tool.",
            );
            return;
        }
        if let Err(error) = launch_umu_prefix_tool(
            &window,
            &root_for_umu_tool,
            game_id.as_str(),
            action.as_str(),
            None,
        ) {
            set_status_error(
                &window,
                "No se pudo abrir la herramienta del prefix: ",
                "Could not open the prefix tool: ",
                error,
            );
        }
    });
    let save_notice_generation = Rc::new(std::cell::Cell::new(0_u64));
    let save_notice_generation_for_save = save_notice_generation.clone();
    let category_draft_for_save = category_draft.clone();
    let category_operations_for_save = category_draft_operations.clone();
    let category_filter_before_save = category_filter_before_draft.clone();
    let category_edit_before_save = category_edit_before_draft.clone();
    let category_root_for_save = root.clone();
    window.on_save_settings(move || {
        let Some(window) = weak_window.upgrade() else {
            return;
        };
        if !can_save {
            return;
        }
        if !valid_color(&window.get_ring_color_text())
            || !valid_color(&window.get_grid_ring_color_text())
        {
            set_status(
                &window,
                "El color debe ser hexadecimal (#RRGGBB o #AARRGGBB).",
                "Color must be hexadecimal (#RRGGBB or #AARRGGBB).",
            );
            return;
        }
        let mut updated = match Library::open(&root).settings() {
            Ok(value) if value.is_object() => value,
            Ok(_) => {
                set_status(
                    &window,
                    "Los ajustes deben contener un objeto JSON.",
                    "Settings must contain a JSON object.",
                );
                return;
            }
            Err(error) => {
                set_status_error(
                    &window,
                    "No se pudieron leer los ajustes: ",
                    "Could not read settings: ",
                    error,
                );
                return;
            }
        };
        let current_ui_settings = ui_settings_snapshot(&window);
        merge_changed_settings(
            &mut updated,
            &ui_settings_for_save_callback.borrow(),
            &current_ui_settings,
        );
        updated["layout"] = json!(normalize_slint_layout(window.get_library_layout().as_str()));
        if window.get_screensaver_source() == "application"
            && screensaver_paths(&updated, &games_for_save.borrow())
                .first()
                .is_none_or(|path| validate_image_file(std::path::Path::new(path)).is_err())
        {
            set_status(
                &window,
                "El fondo del salvapantallas debe ser una imagen válida.",
                "The screensaver background must be a valid image.",
            );
            return;
        }
        let pending_category_operations = category_operations_for_save.borrow().clone();
        if !pending_category_operations.is_empty() {
            let preflight = match CategoryDraftDirectory::create(&category_root_for_save) {
                Ok(draft) => draft,
                Err(error) => {
                    set_status_error(
                        &window,
                        "No se pudo validar el borrador de categorías: ",
                        "Could not validate the category draft: ",
                        error,
                    );
                    return;
                }
            };
            let mut preflight_library = Library::open(preflight.path.clone());
            for operation in &pending_category_operations {
                if let Err(error) =
                    apply_category_draft_operation(&mut preflight_library, operation)
                {
                    set_status_error(
                        &window,
                        "No se pudieron guardar las categorías: ",
                        "Could not save categories: ",
                        error,
                    );
                    return;
                }
            }
        }
        match Library::save_settings_at(&root, &updated) {
            Ok(()) => {
                let mut category_commit_error = None;
                if !pending_category_operations.is_empty() {
                    let mut category_library = Library::open(category_root_for_save.clone());
                    for operation in &pending_category_operations {
                        if let Err(error) =
                            apply_category_draft_operation(&mut category_library, operation)
                        {
                            category_commit_error = Some(error);
                            break;
                        }
                        let mut operations = category_operations_for_save.borrow_mut();
                        if !operations.is_empty() {
                            operations.remove(0);
                        }
                    }
                }
                let category_reset_error =
                    if category_commit_error.is_none() && !pending_category_operations.is_empty() {
                        let library = Library::open(category_root_for_save.clone());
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
                        *games_for_category_save.borrow_mut() = games;
                        *categories_for_category_save.borrow_mut() = categories.clone();
                        *activities_for_category_save.borrow_mut() = activities;
                        set_categories(&window, &library, &categories);
                        let category_filter = filters_for_category_save.borrow().1.clone();
                        window.set_category_index(
                            categories
                                .iter()
                                .position(|category| category == &category_filter)
                                .map_or(0, |index| index as i32 + 1),
                        );
                        set_filtered_games(
                            &window,
                            &games_for_category_save.borrow(),
                            &categories_for_category_save.borrow(),
                            &activities_for_category_save.borrow(),
                            &filters_for_category_save,
                            &visible_for_category_save,
                        );
                        category_operations_for_save.borrow_mut().clear();
                        category_filter_before_save.borrow_mut().take();
                        category_edit_before_save.borrow_mut().take();
                        let reset_error = category_draft_for_save
                            .borrow_mut()
                            .as_mut()
                            .and_then(|draft| draft.reset(&category_root_for_save).err());
                        if reset_error.is_some() {
                            category_draft_for_save.borrow_mut().take();
                        }
                        reset_error
                    } else {
                        None
                    };
                *ui_settings_for_save_callback.borrow_mut() = current_ui_settings;
                *settings_for_save.borrow_mut() = updated;
                *saver_paths_for_save.borrow_mut() =
                    screensaver_paths(&settings_for_save.borrow(), &games_for_save.borrow());
                if let Some(error) = category_commit_error {
                    set_status_error(
                        &window,
                        "Se guardaron los ajustes, pero no las categorías: ",
                        "Settings were saved, but categories were not: ",
                        error,
                    );
                } else if let Some(error) = category_reset_error {
                    set_status_error(
                        &window,
                        "Las categorías se guardaron, pero no se pudo reiniciar el borrador: ",
                        "Categories were saved, but the draft could not be reset: ",
                        error,
                    );
                } else {
                    set_status(&window, "Ajustes guardados.", "Settings saved.");
                }
                let generation = save_notice_generation_for_save.get().wrapping_add(1);
                save_notice_generation_for_save.set(generation);
                let generation_for_timer = save_notice_generation_for_save.clone();
                let weak_for_timer = window.as_weak();
                let saved_message = window.get_save_message();
                slint::Timer::single_shot(std::time::Duration::from_secs(4), move || {
                    if generation_for_timer.get() == generation {
                        if let Some(window) = weak_for_timer.upgrade() {
                            if window.get_save_message() == saved_message {
                                window.set_save_message("".into());
                            }
                        }
                    }
                });
            }
            Err(error) => {
                set_status_error(
                    &window,
                    "No se pudieron guardar: ",
                    "Could not save: ",
                    error,
                );
            }
        }
    });

    let weak_for_settings_autosave = window.as_weak();
    window.on_settings_draft_changed(move || {
        if let Some(window) = weak_for_settings_autosave.upgrade() {
            window.invoke_save_settings();
        }
    });
}

fn launch_umu_prefix_tool(
    window: &ListWindow,
    root: &std::path::Path,
    game_id: &str,
    action: &str,
    program: Option<&std::path::Path>,
) -> std::io::Result<()> {
    let library = Library::open(root.to_path_buf());
    let game = library
        .games()
        .into_iter()
        .find(|game| game.id() == game_id)
        .ok_or_else(|| {
            std::io::Error::new(std::io::ErrorKind::NotFound, "Game no longer exists")
        })?;
    if game.kind() != "local" || game.field("launch_mode") != Some("umu") {
        return Err(std::io::Error::new(
            std::io::ErrorKind::InvalidInput,
            "Prefix tools are available only for manually added UMU games",
        ));
    }

    let settings = library.settings()?;
    let profiles = crate::prefix_profiles::parse_prefix_profiles(&settings)
        .map_err(|error| std::io::Error::new(std::io::ErrorKind::InvalidData, error.to_string()))?;
    let profile = crate::prefix_profiles::resolve_prefix_profile(
        &settings,
        &profiles,
        game.field("umu_prefix_profile"),
    )
    .map_err(|error| std::io::Error::new(std::io::ErrorKind::InvalidData, error.to_string()))?
    .ok_or_else(|| {
        std::io::Error::new(
            std::io::ErrorKind::InvalidInput,
            "UMU prefix profile is missing",
        )
    })?;
    let mut prefix = game
        .field("umu_prefix_path")
        .filter(|path| !path.trim().is_empty())
        .map(super::super::editor::expand_user_path)
        .unwrap_or_else(|| super::super::editor::expand_user_path(&profile.path.to_string_lossy()));
    if !prefix.is_absolute() {
        prefix = root.join(prefix);
    }
    let proton =
        super::super::editor::expand_user_path(game.field("umu_proton_path").unwrap_or_default());
    let tool = match action {
        "winetricks" => crate::umu::PrefixTool::Winetricks,
        "winecfg" => crate::umu::PrefixTool::Winecfg,
        "run-prefix-program" => crate::umu::PrefixTool::Program(program.ok_or_else(|| {
            std::io::Error::new(
                std::io::ErrorKind::InvalidInput,
                "Choose a .exe program to run",
            )
        })?),
        _ => {
            return Err(std::io::Error::new(
                std::io::ErrorKind::InvalidInput,
                "Unknown UMU prefix tool",
            ));
        }
    };
    let mut command = crate::umu::build_prefix_tool_command(
        &proton,
        &prefix,
        game.field("umu_game_id").unwrap_or("umu-default"),
        game.field("umu_store").unwrap_or("none"),
        game.data()
            .get("umu_wayland_driver")
            .and_then(serde_json::Value::as_bool)
            .unwrap_or(false),
        tool,
    )?;
    if action == "run-prefix-program" {
        if let Some(parent) = program.and_then(std::path::Path::parent) {
            command.current_dir(parent);
        }
    }
    let logs = root.join("logs");
    std::fs::create_dir_all(&logs)?;
    let log = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(logs.join("launch.log"))?;
    command
        .stdin(std::process::Stdio::null())
        .stdout(std::process::Stdio::from(log.try_clone()?))
        .stderr(std::process::Stdio::from(log));
    let mut child = command.spawn()?;

    let (label, english_label) = match action {
        "winetricks" => ("Winetricks", "Winetricks"),
        "winecfg" => ("winecfg", "winecfg"),
        _ => ("El programa", "The program"),
    };
    window.set_save_message(
        if window.get_english_ui() {
            format!("Opening {english_label}…")
        } else {
            format!("Abriendo {label}…")
        }
        .into(),
    );
    let weak = window.as_weak();
    std::thread::spawn(move || {
        let (message, english) = match child.wait() {
            Ok(status) if status.success() => (
                format!("{label} terminó."),
                format!("{english_label} finished."),
            ),
            Ok(status) => {
                let code = status
                    .code()
                    .map_or("desconocido".into(), |code| code.to_string());
                let english_code = status
                    .code()
                    .map_or("unknown".into(), |code| code.to_string());
                (
                    format!("{label} terminó con código {code}."),
                    format!("{english_label} exited with code {english_code}."),
                )
            }
            Err(error) => (
                format!("No se pudo esperar a la herramienta: {error}"),
                format!("Could not wait for the tool: {error}"),
            ),
        };
        let _ = weak.upgrade_in_event_loop(move |window| set_status(&window, &message, &english));
    });
    Ok(())
}

fn shell_quote(value: &str) -> String {
    format!("'{}'", value.replace('\'', "'\\''"))
}
