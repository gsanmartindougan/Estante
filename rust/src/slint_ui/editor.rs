use super::*;

pub(super) fn populate_editor(window: &ListWindow, game: &Game) {
    let row = game_row(game, ("", ""));
    window.set_artwork_game_id("".into());
    window.set_edit_id(row.id);
    window.set_edit_is_local(game.kind() == "local");
    window.set_edit_title(row.title.clone());
    window.set_artwork_query(row.title);
    window.set_edit_description(metadata_text(game.metadata(), "description").into());
    window.set_edit_synopsis(metadata_text(game.metadata(), "synopsis").into());
    let selected_categories = comma_values(&row.categories);
    window.set_edit_categories(selected_categories.join(", ").into());
    window.set_edit_category_choices(ModelRc::new(VecModel::from(
        window
            .get_categories()
            .iter()
            .skip(1)
            .map(|name| EditCategory {
                checked: selected_categories
                    .iter()
                    .any(|selected| selected == name.as_str()),
                name,
            })
            .collect::<Vec<_>>(),
    )));
    window.set_edit_release_date(row.release_date);
    window.set_edit_developers(row.developers);
    window.set_edit_publishers(row.publishers);
    window.set_edit_genres(row.genres);
    window.set_edit_platforms(row.platforms);
    window.set_edit_metadata_source(row.metadata_source);
    window.set_edit_entity_id(row.metadata_entity_id);
    window.set_edit_steam_appid(row.steam_appid);
    window.set_edit_path(row.path);
    window.set_edit_arguments(row.arguments);
    window.set_edit_cwd(row.cwd);
    let proton_path = game.field("umu_proton_path").unwrap_or_default().to_owned();
    let mut proton_options = window.get_umu_proton_options().iter().collect::<Vec<_>>();
    let mut proton_paths = window.get_umu_proton_paths().iter().collect::<Vec<_>>();
    let proton_index = if let Some(index) = proton_paths
        .iter()
        .position(|path| !path.is_empty() && path.as_str() == proton_path.as_str())
    {
        index as i32
    } else if proton_path.is_empty() {
        0
    } else {
        let label = std::path::Path::new(&proton_path)
            .file_name()
            .and_then(|name| name.to_str())
            .filter(|name| !name.is_empty())
            .unwrap_or("Proton");
        proton_options.push(format!("{label} (guardado, no detectado)").into());
        proton_paths.push(proton_path.clone().into());
        (proton_paths.len() - 1) as i32
    };
    window.set_edit_umu_proton_path(proton_path.into());
    window.set_edit_umu_proton_options(ModelRc::new(VecModel::from(proton_options)));
    window.set_edit_umu_proton_paths(ModelRc::new(VecModel::from(proton_paths)));
    window.set_edit_umu_proton_index(proton_index);
    let prefix_profile = game
        .field("umu_prefix_profile")
        .unwrap_or_default()
        .to_owned();
    let prefix_path = game
        .field("umu_prefix_path")
        .map(str::to_owned)
        .or_else(|| {
            window
                .get_umu_prefix_profiles()
                .iter()
                .find(|profile| profile.id.as_str() == prefix_profile)
                .map(|profile| profile.path.to_string())
        })
        .unwrap_or_default();
    window.set_edit_umu_prefix_profile(prefix_profile.into());
    window.set_edit_umu_prefix_path(prefix_path.into());
    window.set_edit_umu_mangohud(
        game.data()
            .get("umu_mangohud")
            .and_then(Value::as_bool)
            .unwrap_or(false),
    );
    window.set_edit_umu_gamemode(
        game.data()
            .get("umu_gamemode")
            .and_then(Value::as_bool)
            .unwrap_or(false),
    );
    window.set_edit_umu_wayland_driver(
        game.data()
            .get("umu_wayland_driver")
            .and_then(Value::as_bool)
            .unwrap_or(false),
    );
    window.set_edit_umu_pre_launch_script(game.field("umu_pre_launch").unwrap_or_default().into());
    window
        .set_edit_umu_post_launch_script(game.field("umu_post_launch").unwrap_or_default().into());
    window.set_edit_cover(row.cover_path);
    window.set_edit_square_cover(row.square_cover_path);
    window.set_edit_logo(row.logo_path);
    window.set_edit_banner(row.banner_path);
    window.set_edit_secondary_background(row.secondary_background_path);
}

pub(super) fn comma_values(text: &str) -> Vec<String> {
    let mut values = Vec::new();
    for part in text
        .split(',')
        .map(str::trim)
        .filter(|part| !part.is_empty())
    {
        if !values.iter().any(|value| value == part) {
            values.push(part.to_owned());
        }
    }
    values
}

pub(super) fn metadata_draft(game: &Game) -> Map<String, Value> {
    let mut draft = Map::new();
    for key in [
        "title",
        "description",
        "synopsis",
        "release_date",
        "source",
        "entity_id",
        "steam_appid",
    ] {
        let mut text = metadata_text(game.metadata(), key);
        if key == "title" && text.is_empty() {
            text = game.title().to_owned();
        }
        draft.insert(key.into(), json!(text.trim()));
    }
    for key in ["developers", "publishers", "genres", "platforms"] {
        draft.insert(
            key.into(),
            json!(comma_values(&metadata_text(game.metadata(), key))),
        );
    }
    draft
}

pub(super) fn edited_game(
    window: &ListWindow,
    original: &Game,
    current: &Game,
) -> Result<Map<String, Value>, String> {
    let before = metadata_draft(original);
    let latest = metadata_draft(current);
    let mut edited = Map::new();
    for (key, value) in [
        ("title", window.get_edit_title()),
        ("description", window.get_edit_description()),
        ("synopsis", window.get_edit_synopsis()),
        ("release_date", window.get_edit_release_date()),
        ("source", window.get_edit_metadata_source()),
        ("entity_id", window.get_edit_entity_id()),
        ("steam_appid", window.get_edit_steam_appid()),
    ] {
        edited.insert(key.into(), json!(value.trim()));
    }
    if edited["title"].as_str().unwrap_or_default().is_empty() {
        return Err("El nombre no puede estar vacío.".into());
    }
    if edited["release_date"] != before["release_date"] {
        edited.insert(
            "release_date".into(),
            json!(normalize_date(
                edited["release_date"].as_str().unwrap_or_default()
            )?),
        );
    }
    for (key, value) in [
        ("developers", window.get_edit_developers()),
        ("publishers", window.get_edit_publishers()),
        ("genres", window.get_edit_genres()),
        ("platforms", window.get_edit_platforms()),
    ] {
        edited.insert(key.into(), json!(comma_values(&value)));
    }
    let mut updated = current.data().clone();
    let mut metadata = current.metadata().clone();
    for (key, value) in edited {
        if before.get(&key) != Some(&value) {
            if latest.get(&key) != before.get(&key) && latest.get(&key) != Some(&value) {
                return Err(format!(
                    "Este campo cambió mientras editabas: {key}. Cierra y vuelve a abrir la ficha."
                ));
            }
            metadata.insert(key, value);
            metadata.insert("manually_edited".into(), json!(true));
        }
    }
    updated.insert("metadata".into(), Value::Object(metadata));
    let categories = comma_values(&window.get_edit_categories());
    if categories
        .iter()
        .any(|name| name.eq_ignore_ascii_case("todos") || name.eq_ignore_ascii_case("all"))
    {
        return Err("Todos es un filtro; utiliza otro nombre de categoría.".into());
    }
    if categories != original.categories() {
        if current.categories() != original.categories() && current.categories() != categories {
            return Err(
                "Las categorías cambiaron mientras editabas. Vuelve a abrir la ficha.".into(),
            );
        }
        updated.insert("categories".into(), json!(categories));
    }
    for (key, value) in [
        ("cover", window.get_edit_cover()),
        ("square_cover", window.get_edit_square_cover()),
        ("logo", window.get_edit_logo()),
        ("banner", window.get_edit_banner()),
        ("banner_secondary", window.get_edit_secondary_background()),
    ] {
        let value = value.trim();
        if value == original.field(key).unwrap_or_default() {
            continue;
        }
        if current.field(key) != original.field(key) && current.field(key) != Some(value) {
            return Err(format!(
                "La imagen {key} cambió mientras editabas. Vuelve a abrir la ficha."
            ));
        }
        updated.insert(key.into(), json!(validate_image_path(value)?));
    }
    let execution = [
        ("path", window.get_edit_path()),
        ("arguments", window.get_edit_arguments()),
        ("cwd", window.get_edit_cwd()),
    ];
    if original.kind() == "local"
        && execution
            .iter()
            .any(|(key, value)| value.trim() != original.field(key).unwrap_or_default())
    {
        for (key, value) in &execution {
            if current.field(key) != original.field(key) && current.field(key) != Some(value.trim())
            {
                return Err(format!(
                    "La ejecución ({key}) cambió mientras editabas. Vuelve a abrir la ficha."
                ));
            }
        }
        let (path, arguments, cwd) = if original.field("launch_mode") == Some("umu") {
            let path = expand_user_path(execution[0].1.trim());
            if !path.is_file()
                || path
                    .extension()
                    .and_then(|x| x.to_str())
                    .is_none_or(|x| !x.eq_ignore_ascii_case("exe"))
            {
                return Err("Indica un archivo .exe existente.".into());
            }
            let cwd = if execution[2].1.trim().is_empty() {
                path.parent()
                    .unwrap_or(std::path::Path::new("."))
                    .to_path_buf()
            } else {
                expand_user_path(execution[2].1.trim())
            };
            if !cwd.is_dir() {
                return Err("El directorio de trabajo no existe.".into());
            }
            (
                path.canonicalize()
                    .map_err(|e| e.to_string())?
                    .to_string_lossy()
                    .into_owned(),
                execution[1].1.trim().into(),
                cwd.canonicalize()
                    .map_err(|e| e.to_string())?
                    .to_string_lossy()
                    .into_owned(),
            )
        } else {
            validate_local_execution(&execution[0].1, &execution[1].1, &execution[2].1)?
        };
        updated.insert("path".into(), json!(path));
        updated.insert("arguments".into(), json!(arguments));
        updated.insert("cwd".into(), json!(cwd));
    }
    if original.kind() == "local" && original.field("launch_mode") == Some("umu") {
        let proton = window.get_edit_umu_proton_path();
        let profile = window.get_edit_umu_prefix_profile();
        let prefix_path = window.get_edit_umu_prefix_path();
        if current.field("umu_proton_path") != original.field("umu_proton_path")
            && current.field("umu_proton_path") != Some(proton.trim())
        {
            return Err(
                "La versión de Proton cambió mientras editabas. Vuelve a abrir la ficha.".into(),
            );
        }
        if current.field("umu_prefix_profile") != original.field("umu_prefix_profile")
            && current.field("umu_prefix_profile") != Some(profile.trim())
        {
            return Err("El perfil UMU cambió mientras editabas. Vuelve a abrir la ficha.".into());
        }
        if current.field("umu_prefix_path") != original.field("umu_prefix_path")
            && current.field("umu_prefix_path") != Some(prefix_path.trim())
        {
            return Err(
                "La ruta del prefijo UMU cambió mientras editabas. Vuelve a abrir la ficha.".into(),
            );
        }
        if original.field("umu_proton_path") != Some(proton.trim()) && !proton.trim().is_empty() {
            let path = expand_user_path(proton.trim());
            if !path.is_dir() || !path.join("proton").is_file() {
                return Err("La carpeta de Proton debe contener el ejecutable proton.".into());
            }
        }
        if profile.trim().is_empty() {
            return Err("Selecciona un perfil de prefijo UMU.".into());
        }
        if prefix_path.trim().is_empty() || prefix_path.contains('\0') {
            return Err("Indica dónde crear el prefijo WINEPREFIX.".into());
        }
        let exe = expand_user_path(&window.get_edit_path());
        if !exe.is_file()
            || exe
                .extension()
                .and_then(|x| x.to_str())
                .is_none_or(|x| !x.eq_ignore_ascii_case("exe"))
        {
            return Err("Indica un archivo .exe existente.".into());
        }
        updated.insert("launch_mode".into(), json!("umu"));
        updated.insert("umu_proton_path".into(), json!(proton.trim()));
        updated.insert("umu_prefix_profile".into(), json!(profile.trim()));
        updated.insert(
            "umu_prefix_path".into(),
            json!(expand_user_path(prefix_path.trim()).to_string_lossy()),
        );
        for (key, value) in [
            ("umu_mangohud", window.get_edit_umu_mangohud()),
            ("umu_gamemode", window.get_edit_umu_gamemode()),
            ("umu_wayland_driver", window.get_edit_umu_wayland_driver()),
        ] {
            let original_value = original
                .data()
                .get(key)
                .and_then(Value::as_bool)
                .unwrap_or(false);
            let current_value = current
                .data()
                .get(key)
                .and_then(Value::as_bool)
                .unwrap_or(false);
            if current_value != original_value && current_value != value {
                return Err(format!(
                    "La opción {key} cambió mientras editabas. Vuelve a abrir la ficha."
                ));
            }
            updated.insert(key.into(), json!(value));
        }
        for (key, value) in [
            (
                "umu_pre_launch",
                window.get_edit_umu_pre_launch_script().to_string(),
            ),
            (
                "umu_post_launch",
                window.get_edit_umu_post_launch_script().to_string(),
            ),
        ] {
            if value.contains('\0') {
                return Err("Los comandos pre y post lanzamiento no pueden contener NUL.".into());
            }
            if current.field(key) != original.field(key)
                && current.field(key) != Some(value.as_str())
            {
                return Err(format!(
                    "El comando {key} cambió mientras editabas. Vuelve a abrir la ficha."
                ));
            }
            updated.insert(key.into(), json!(value));
        }
        updated.insert(
            "path".into(),
            json!(
                exe.canonicalize()
                    .map_err(|e| e.to_string())?
                    .to_string_lossy()
            ),
        );
    }
    Ok(updated)
}

pub(super) fn normalize_date(value: &str) -> Result<String, String> {
    if value.is_empty() {
        return Ok(String::new());
    }
    let parts = value
        .split(['-', '/'])
        .map(str::parse::<u32>)
        .collect::<Result<Vec<_>, _>>();
    if let Ok(parts) = parts {
        if let [a, b, c] = parts.as_slice() {
            let (year, month, day) = if value.contains('/') {
                (*c, *b, *a)
            } else {
                (*a, *b, *c)
            };
            let leap = year % 4 == 0 && (year % 100 != 0 || year % 400 == 0);
            let days = match month {
                2 => {
                    if leap {
                        29
                    } else {
                        28
                    }
                }
                4 | 6 | 9 | 11 => 30,
                1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
                _ => 0,
            };
            if (1..=9999).contains(&year) && day > 0 && day <= days {
                return Ok(format!("{year:04}-{month:02}-{day:02}"));
            }
        }
    }
    Err("Introduce una fecha válida: DD/MM/AAAA o AAAA-MM-DD.".into())
}

pub(super) fn set_artwork_path(window: &ListWindow, field: &str, path: &str) {
    let value = path.into();
    match field {
        "cover" => window.set_edit_cover(value),
        "square_cover" => window.set_edit_square_cover(value),
        "logo" => window.set_edit_logo(value),
        "banner" => window.set_edit_banner(value),
        "banner_secondary" => window.set_edit_secondary_background(value),
        _ => (),
    }
}

pub(super) fn validate_local_execution(
    path: &str,
    arguments: &str,
    cwd: &str,
) -> Result<(String, String, String), String> {
    let path = expand_user_path(path.trim());
    if shlex::split(arguments).is_none() {
        return Err("Los argumentos tienen comillas sin cerrar.".into());
    }
    let extension = path
        .extension()
        .and_then(|value| value.to_str())
        .unwrap_or("")
        .to_ascii_lowercase();
    if !path.is_file() || !["sh", "appimage"].contains(&extension.as_str()) {
        return Err("Indica un archivo .sh o .AppImage existente.".into());
    }
    let cwd = if cwd.trim().is_empty() {
        path.parent()
            .unwrap_or(std::path::Path::new("."))
            .to_path_buf()
    } else {
        expand_user_path(cwd.trim())
    };
    if !cwd.is_dir() {
        return Err("El directorio de trabajo no existe.".into());
    }
    let path = path.canonicalize().map_err(|error| error.to_string())?;
    let cwd = cwd.canonicalize().map_err(|error| error.to_string())?;
    Ok((
        path.to_string_lossy().into_owned(),
        arguments.trim().into(),
        cwd.to_string_lossy().into_owned(),
    ))
}

pub(super) fn validate_image_path(value: &str) -> Result<String, String> {
    if value.trim().is_empty() {
        return Ok(String::new());
    }
    let path = expand_user_path(value.trim());
    validate_image_file(&path)
        .map_err(|error| format!("No se pudo abrir la imagen {}: {error}", path.display()))?;
    path.canonicalize()
        .map(|path| path.to_string_lossy().into_owned())
        .map_err(|error| error.to_string())
}

pub(super) fn expand_user_path(value: &str) -> std::path::PathBuf {
    if value == "~" || value.starts_with("~/") {
        if let Some(home) = std::env::var_os("HOME") {
            return std::path::PathBuf::from(home).join(value.strip_prefix("~/").unwrap_or(""));
        }
    }
    std::path::PathBuf::from(value)
}

pub(super) fn xdg_user_dir(
    home: &std::path::Path,
    variable: &str,
    fallback: &str,
) -> Option<PathBuf> {
    let configured = std::fs::read_to_string(home.join(".config/user-dirs.dirs"))
        .ok()
        .and_then(|contents| {
            contents.lines().find_map(|line| {
                let (name, value) = line.split_once('=')?;
                (name.trim() == variable).then(|| value.trim().trim_matches('"').to_owned())
            })
        });
    if let Some(value) = configured {
        let home_text = home.to_string_lossy();
        let value = value
            .replace("${HOME}", &home_text)
            .replace("$HOME", &home_text);
        let path = expand_user_path(&value);
        if path.is_dir() {
            return Some(path);
        }
    }
    let fallback = home.join(fallback);
    fallback.is_dir().then_some(fallback)
}

pub(super) fn metadata_text(metadata: &Map<String, Value>, key: &str) -> String {
    metadata
        .get(key)
        .and_then(Value::as_array)
        .map(|values| {
            values
                .iter()
                .filter_map(Value::as_str)
                .collect::<Vec<_>>()
                .join(", ")
        })
        .or_else(|| metadata.get(key).and_then(Value::as_str).map(str::to_owned))
        .unwrap_or_default()
}
