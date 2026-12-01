use super::*;

pub(super) fn ui_settings_snapshot(window: &ListWindow) -> Value {
    let mut snapshot = json!({
        "layout": window.get_library_layout().to_string(),
        "list_side": window.get_list_side().to_string(),
        "ui_color_mode": if window.get_pastel_theme() { "pastel" } else { "system" },
        "ui_theme": window.get_color_theme().to_string(),
        "playing_behavior": window.get_playing_behavior().to_string(),
        "start_steam_on_start": window.get_start_steam_on_start(),
        "start_fullscreen": window.get_start_fullscreen(),
        "start_faugus_on_start": window.get_start_faugus_on_start(),
        "start_heroic_on_start": window.get_start_heroic_on_start(),
        "close_steam_on_exit": window.get_close_steam_on_exit(),
        "close_faugus_on_exit": window.get_close_faugus_on_exit(),
        "close_heroic_on_exit": window.get_close_heroic_on_exit(),
        "controller_type": window.get_controller_type().to_string(),
        "onscreen_keyboard": window.get_onscreen_keyboard().to_string(),
        "language": window.get_language().to_string(),
        "date_format": window.get_date_format().to_string(),
        "keyboard_fallback": window.get_keyboard_fallback(),
        "check_updates_on_start": window.get_check_updates_on_start(),
        "steamgriddb_key": window.get_steamgriddb_key().to_string(),
        "igdb_client_id": window.get_igdb_client_id().to_string(),
        "igdb_client_secret": window.get_igdb_client_secret().to_string(),
        "show_session_history": window.get_show_session_history(),
        "show_last_played_widget": window.get_show_last_played_widget(),
        "screensaver_enabled": window.get_screensaver_enabled(),
        "screensaver_idle_value": window.get_screensaver_idle_value(),
        "screensaver_idle_unit": window.get_screensaver_idle_unit().to_string(),
        "screensaver_slide_value": window.get_screensaver_slide_value(),
        "screensaver_slide_unit": window.get_screensaver_slide_unit().to_string(),
        "screensaver_dim": window.get_screensaver_dim(),
        "screensaver_source": window.get_screensaver_source().to_string(),
        "screensaver_background": window.get_screensaver_background().to_string(),
        "list_focus_zoom": window.get_focus_zoom(),
        "list_cover_zoom": window.get_cover_zoom(),
        "list_artwork": window.get_list_artwork().to_string(),
        "list_artwork_radius": window.get_list_artwork_radius(),
        "grid_zoom": window.get_grid_zoom(),
        "grid_page_size": window.get_grid_page_size(),
        "background_source": window.get_background_source().to_string(),
        "global_background": window.get_global_background().to_string(),
        "background_fill": window.get_background_fill().to_string(),
    });
    snapshot["hero_positions"] = json!({ "list": window.get_hero_position().to_string() });
    snapshot["background_splits"] = json!({ "list": window.get_background_split().to_string() });
    snapshot["background_dim"] = json!({ "list": window.get_dim() });
    snapshot["background_blur"] = json!({ "list": window.get_blur() });
    snapshot["minimal_views"] = json!({ "list": window.get_minimal() });
    snapshot["show_launcher_details"] = json!({ "list": window.get_launcher_details() });
    snapshot["show_game_information"] = json!({ "list": window.get_show_game_information() });
    snapshot["show_game_information"]["grid"] = json!(window.get_grid_show_game_information());
    snapshot["show_detail_cover"] = json!({ "list": window.get_show_detail_cover() });
    snapshot["cover_formats"] = json!({ "list": window.get_cover_format().to_string() });
    snapshot["cover_radii"] = json!({ "list": window.get_cover_radius() });
    snapshot["selection_rings"] = json!({ "list": {
        "focus_ring_enabled": window.get_ring_enabled(),
        "focus_ring_color": window.get_ring_color_text().to_string(),
        "focus_ring_width": window.get_ring_width(),
        "focus_ring_radius": window.get_ring_radius(),
    }, "grid": {
        "focus_ring_enabled": window.get_grid_ring_enabled(),
        "focus_ring_color": window.get_grid_ring_color_text().to_string(),
        "focus_ring_width": window.get_grid_ring_width(),
        "focus_ring_radius": window.get_grid_ring_radius(),
    } });
    snapshot["minimal_views"]["grid"] = json!(window.get_grid_minimal());
    snapshot["background_dim"]["grid"] = json!(window.get_grid_dim());
    snapshot["background_blur"]["grid"] = json!(window.get_grid_blur());
    snapshot["cover_formats"]["grid"] = json!(window.get_grid_cover_format().to_string());
    snapshot["hero_positions"]["grid"] = json!(window.get_grid_hero_position().to_string());
    snapshot["background_splits"]["grid"] = json!(window.get_grid_background_split().to_string());
    snapshot["cover_radii"]["grid"] = json!(window.get_grid_cover_radius());
    snapshot["show_launcher_details"]["grid"] = json!(window.get_grid_launcher_details());
    snapshot
}

pub(super) fn restore_ui_settings_snapshot(window: &ListWindow, snapshot: &Value) {
    let pastel =
        setting_choice(snapshot, "ui_color_mode", "pastel", &["pastel", "system"]) == "pastel";
    window.set_list_side(string_setting(snapshot, "list_side", "bottom").into());
    window.set_library_layout(
        normalize_slint_layout(string_setting(snapshot, "layout", "list")).into(),
    );
    window.set_pastel_theme(pastel);
    window.global::<Theme>().set_pastel(pastel);
    window.set_color_theme(string_setting(snapshot, "ui_theme", "default").into());
    window.set_playing_behavior(string_setting(snapshot, "playing_behavior", "none").into());
    window.set_start_steam_on_start(bool_setting(snapshot, "start_steam_on_start", false));
    window.set_start_fullscreen(bool_setting(snapshot, "start_fullscreen", true));
    window.set_start_faugus_on_start(bool_setting(snapshot, "start_faugus_on_start", false));
    window.set_start_heroic_on_start(bool_setting(snapshot, "start_heroic_on_start", false));
    window.set_close_steam_on_exit(bool_setting(snapshot, "close_steam_on_exit", false));
    window.set_close_faugus_on_exit(bool_setting(snapshot, "close_faugus_on_exit", false));
    window.set_close_heroic_on_exit(bool_setting(snapshot, "close_heroic_on_exit", false));
    window.set_controller_type(string_setting(snapshot, "controller_type", "xbox").into());
    window.set_onscreen_keyboard(string_setting(snapshot, "onscreen_keyboard", "builtin").into());
    window.set_language(string_setting(snapshot, "language", "system").into());
    window.set_date_format(
        setting_choice(snapshot, "date_format", "dmy", &["dmy", "mdy", "ymd"]).into(),
    );
    window.set_keyboard_fallback(bool_setting(snapshot, "keyboard_fallback", true));
    window.set_check_updates_on_start(bool_setting(snapshot, "check_updates_on_start", false));
    window.set_steamgriddb_key(string_setting(snapshot, "steamgriddb_key", "").into());
    window.set_igdb_client_id(string_setting(snapshot, "igdb_client_id", "").into());
    window.set_igdb_client_secret(string_setting(snapshot, "igdb_client_secret", "").into());
    window.set_show_session_history(bool_setting(snapshot, "show_session_history", true));
    window.set_show_last_played_widget(bool_setting(snapshot, "show_last_played_widget", true));
    window.set_screensaver_enabled(bool_setting(snapshot, "screensaver_enabled", false));
    window.set_screensaver_idle_value(setting_number(
        snapshot,
        "screensaver_idle_value",
        5,
        1,
        240,
    ));
    window.set_screensaver_idle_unit(
        string_setting(snapshot, "screensaver_idle_unit", "minutes").into(),
    );
    window.set_screensaver_slide_value(setting_number(
        snapshot,
        "screensaver_slide_value",
        30,
        1,
        60,
    ));
    window.set_screensaver_slide_unit(
        string_setting(snapshot, "screensaver_slide_unit", "seconds").into(),
    );
    window.set_screensaver_dim(setting_number(snapshot, "screensaver_dim", 30, 0, 100));
    window.set_screensaver_source(string_setting(snapshot, "screensaver_source", "games").into());
    window.set_screensaver_background(
        string_setting(snapshot, "screensaver_background", "bundled:6.png").into(),
    );
    window.set_focus_zoom(setting_number(snapshot, "list_focus_zoom", 150, 100, 250));
    window.set_cover_zoom(setting_number(snapshot, "list_cover_zoom", 100, 50, 175));
    window.set_list_artwork(string_setting(snapshot, "list_artwork", "logo").into());
    window.set_list_artwork_radius(setting_number(snapshot, "list_artwork_radius", 12, 0, 40));
    window.set_grid_zoom(setting_number(snapshot, "grid_zoom", 100, 50, 200));
    window.set_grid_page_size(setting_number(snapshot, "grid_page_size", 10, 1, 100));
    window.set_background_source(string_setting(snapshot, "background_source", "game").into());
    window.set_global_background(
        string_setting(snapshot, "global_background", "bundled:6.png").into(),
    );
    window.set_background_fill(string_setting(snapshot, "background_fill", "blur").into());
    window.set_hero_position(
        nested_choice(
            snapshot,
            "hero_positions",
            "list",
            "full",
            &["full", "top", "lower"],
        )
        .into(),
    );
    window.set_background_split(
        nested_choice(
            snapshot,
            "background_splits",
            "list",
            "single",
            &["single", "horizontal", "vertical", "diagonal"],
        )
        .into(),
    );
    window.set_dim(nested_number(
        snapshot,
        "background_dim",
        "list",
        78,
        0,
        100,
    ));
    window.set_blur(nested_number(snapshot, "background_blur", "list", 0, 0, 40));
    window.set_minimal(nested_bool(snapshot, "minimal_views", "list", false));
    window.set_launcher_details(nested_bool(snapshot, "show_launcher_details", "list", true));
    window.set_show_game_information(nested_bool(snapshot, "show_game_information", "list", true));
    window.set_grid_show_game_information(nested_bool(snapshot, "show_game_information", "grid", true));
    window.set_show_detail_cover(nested_bool(snapshot, "show_detail_cover", "list", true));
    window.set_cover_format(
        nested_choice(
            snapshot,
            "cover_formats",
            "list",
            "portrait",
            &["portrait", "square", "logo"],
        )
        .into(),
    );
    window.set_cover_radius(nested_number(snapshot, "cover_radii", "list", 12, 0, 40));
    let ring = snapshot
        .get("selection_rings")
        .and_then(|rings| rings.get("list"));
    window.set_ring_enabled(
        ring.and_then(|ring| ring.get("focus_ring_enabled"))
            .and_then(Value::as_bool)
            .unwrap_or(true),
    );
    let ring_color = ring
        .and_then(|ring| ring.get("focus_ring_color"))
        .and_then(Value::as_str)
        .unwrap_or("#ffffff");
    window.set_ring_color_text(ring_color.into());
    window.set_ring_color(parse_color(ring_color));
    window.set_ring_width(nested_ring_number(ring, "focus_ring_width", 6, 0, 12));
    window.set_ring_radius(nested_ring_number(ring, "focus_ring_radius", 18, 0, 50));
    window.set_grid_minimal(nested_bool(snapshot, "minimal_views", "grid", false));
    window.set_grid_dim(nested_number(
        snapshot,
        "background_dim",
        "grid",
        50,
        0,
        100,
    ));
    window.set_grid_blur(nested_number(snapshot, "background_blur", "grid", 0, 0, 40));
    window.set_grid_cover_format(
        nested_choice(
            snapshot,
            "cover_formats",
            "grid",
            "portrait",
            &["portrait", "square"],
        )
        .into(),
    );
    window.set_grid_hero_position(
        nested_choice(
            snapshot,
            "hero_positions",
            "grid",
            "full",
            &["full", "top", "lower"],
        )
        .into(),
    );
    window.set_grid_background_split(
        nested_choice(
            snapshot,
            "background_splits",
            "grid",
            "single",
            &["single", "horizontal", "vertical", "diagonal"],
        )
        .into(),
    );
    window.set_grid_cover_radius(nested_number(snapshot, "cover_radii", "grid", 12, 0, 40));
    window.set_grid_launcher_details(nested_bool(snapshot, "show_launcher_details", "grid", true));
    let grid_ring = snapshot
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
}

pub(super) fn string_setting<'a>(settings: &'a Value, key: &str, default: &'a str) -> &'a str {
    settings.get(key).and_then(Value::as_str).unwrap_or(default)
}

pub(super) fn bool_setting(settings: &Value, key: &str, default: bool) -> bool {
    settings
        .get(key)
        .and_then(Value::as_bool)
        .unwrap_or(default)
}

pub(super) fn merge_changed_settings(target: &mut Value, baseline: &Value, current: &Value) {
    let Some(current) = current.as_object() else {
        return;
    };
    for (key, value) in current {
        if let Some(value) = value.as_object() {
            if !target.get(key).is_some_and(Value::is_object) {
                target[key] = json!({});
            }
            merge_changed_settings(
                &mut target[key],
                baseline.get(key).unwrap_or(&Value::Null),
                &Value::Object(value.clone()),
            );
        } else if baseline.get(key) != Some(value) {
            target[key] = value.clone();
        }
    }
}

pub(super) fn language_code(preference: &str) -> &'static str {
    if preference == "es" {
        return "es";
    }
    if preference == "en" {
        return "en";
    }
    let locale = ["LC_ALL", "LANGUAGE", "LC_MESSAGES", "LANG"]
        .into_iter()
        .filter_map(|key| std::env::var(key).ok())
        .find(|value| !value.is_empty())
        .unwrap_or_else(|| "en".to_owned());
    if locale
        .split(':')
        .next()
        .unwrap_or_default()
        .to_ascii_lowercase()
        .replace('-', "_")
        .split(['_', '.'])
        .next()
        == Some("es")
    {
        "es"
    } else {
        "en"
    }
}

pub(super) fn normalize_slint_layout(layout: &str) -> &'static str {
    match layout {
        "grid" => "grid",
        _ => "list",
    }
}

pub(super) fn setting_choice<'a>(
    settings: &'a Value,
    key: &str,
    default: &'a str,
    choices: &[&str],
) -> &'a str {
    settings
        .get(key)
        .and_then(Value::as_str)
        .filter(|value| choices.contains(value))
        .unwrap_or(default)
}

pub(super) fn setting_number(settings: &Value, key: &str, default: i32, min: i32, max: i32) -> i32 {
    settings
        .get(key)
        .and_then(Value::as_f64)
        .filter(|value| value.is_finite())
        .map(|value| value.round().clamp(f64::from(min), f64::from(max)) as i32)
        .unwrap_or(default)
}

pub(super) fn nested_number(
    settings: &Value,
    object: &str,
    key: &str,
    default: i32,
    min: i32,
    max: i32,
) -> i32 {
    settings
        .get(object)
        .and_then(|values| values.get(key))
        .and_then(Value::as_f64)
        .filter(|value| value.is_finite())
        .map(|value| value.round().clamp(f64::from(min), f64::from(max)) as i32)
        .unwrap_or(default)
}

pub(super) fn nested_choice<'a>(
    settings: &'a Value,
    object: &str,
    key: &str,
    default: &'a str,
    choices: &[&str],
) -> &'a str {
    settings
        .get(object)
        .and_then(|values| values.get(key))
        .and_then(Value::as_str)
        .filter(|value| choices.contains(value))
        .unwrap_or(default)
}

pub(super) fn nested_bool(settings: &Value, object: &str, key: &str, default: bool) -> bool {
    settings
        .get(object)
        .and_then(|values| values.get(key))
        .and_then(Value::as_bool)
        .unwrap_or(default)
}

pub(super) fn nested_ring_number(
    ring: Option<&Value>,
    key: &str,
    default: i32,
    min: i32,
    max: i32,
) -> i32 {
    ring.and_then(|ring| ring.get(key))
        .and_then(Value::as_f64)
        .filter(|value| value.is_finite())
        .map(|value| value.round().clamp(f64::from(min), f64::from(max)) as i32)
        .unwrap_or(default)
}

pub(super) fn valid_color(value: &str) -> bool {
    let value = value.strip_prefix('#').unwrap_or(value);
    matches!(value.len(), 6 | 8) && value.bytes().all(|byte| byte.is_ascii_hexdigit())
}

pub(super) fn keyboard_keys(window: &ListWindow, row: i32) -> ModelRc<slint::SharedString> {
    match row {
        0 => window.get_keyboard_keys_0(),
        1 => window.get_keyboard_keys_1(),
        2 => window.get_keyboard_keys_2(),
        3 => window.get_keyboard_keys_3(),
        _ => window.get_keyboard_keys_4(),
    }
}
