use super::*;

pub(super) fn send_key(window: &ListWindow, key: slint::platform::Key, shift: bool) {
    use slint::platform::WindowEvent;
    if shift {
        window.window().dispatch_event(WindowEvent::KeyPressed {
            text: slint::platform::Key::Shift.into(),
        });
    }
    let text: slint::SharedString = key.into();
    window
        .window()
        .dispatch_event(WindowEvent::KeyPressed { text: text.clone() });
    window
        .window()
        .dispatch_event(WindowEvent::KeyReleased { text });
    if shift {
        window.window().dispatch_event(WindowEvent::KeyReleased {
            text: slint::platform::Key::Shift.into(),
        });
    }
}

pub(super) fn settings_target_in_left_column(section: i32, target: i32) -> bool {
    match section {
        0 => (0..6).contains(&target),
        2 => matches!(target, 0 | 2 | 3),
        3 => target == 0,
        4 => (0..=3).contains(&target),
        5 => target == 0,
        _ => true,
    }
}

pub(super) fn settings_target_column(section: i32, target: i32) -> Option<i32> {
    match section {
        0 => Some(if target < 6 { 0 } else { 1 }),
        2 => Some(if target == 1 { 1 } else { 0 }),
        3 => Some(if target == 0 { 0 } else { 1 }),
        4 if (0..=3).contains(&target) => Some(0),
        4 if (5..=8).contains(&target) => Some(1),
        5 if (0..=1).contains(&target) => Some(target),
        _ => None,
    }
}

pub(super) fn editor_focus_neighbor(
    current: i32,
    action: &str,
    can_swap_backgrounds: bool,
    has_secondary_background: bool,
) -> Option<i32> {
    const POSITIONS: [(i32, i32); 16] = [
        (0, 0),
        (1, 0),
        (2, 0),
        (0, 1),
        (1, 1),
        (0, 2),
        (1, 2),
        (0, 3),
        (1, 3),
        (0, 4),
        (1, 4),
        (0, 5),
        (1, 5),
        (1, 6),
        (2, 6),
        (2, -1),
    ];
    let available: Vec<bool> = (0..POSITIONS.len())
        .map(|index| match index {
            5 => can_swap_backgrounds,
            6 => has_secondary_background,
            _ => true,
        })
        .collect();
    spatial_focus_neighbor(current, action, &POSITIONS, &available).or_else(|| {
        if current < 0 || current as usize >= POSITIONS.len() {
            Some(0)
        } else {
            None
        }
    })
}

pub(super) fn editor_subpage_focus_neighbor(
    page: &str,
    current: i32,
    action: &str,
    category_count: usize,
    is_local: bool,
) -> Option<i32> {
    let (positions, available): (Vec<(i32, i32)>, Vec<bool>) = match page {
        "manual" => (
            vec![
                (0, 0),
                (2, 0),
                (0, 1),
                (0, 2),
                (0, 3),
                (0, 4),
                (0, 5),
                (0, 6),
                (0, 7),
                (0, 8),
                (1, 9),
                (2, 9),
            ],
            vec![true; 12],
        ),
        "categories" => {
            let mut positions = vec![(0, 0), (2, 0)];
            positions.extend((0..category_count).map(|index| (0, index as i32 + 1)));
            positions.push((1, category_count as i32 + 1));
            positions.push((2, category_count as i32 + 1));
            let available = vec![true; positions.len()];
            (positions, available)
        }
        "execution" => (
            vec![
                (0, 0),
                (2, 0),
                (0, 1),
                (0, 2),
                (0, 3),
                (0, 4),
                (1, 5),
                (2, 5),
            ],
            vec![
                true, true, is_local, is_local, is_local, is_local, true, true,
            ],
        ),
        _ => return None,
    };
    match (page, action, current) {
        ("manual", "right", 0) | ("categories", "right", 0) | ("execution", "right", 0) => {
            return Some(1);
        }
        ("manual", "left", 1) | ("categories", "left", 1) | ("execution", "left", 1) => {
            return Some(0);
        }
        ("manual", "right", 9) => return Some(10),
        ("manual", "left", 10) => return Some(9),
        ("manual", "right", 10) => return Some(11),
        ("manual", "left", 11) => return Some(10),
        ("categories", "right", target) if target == category_count as i32 + 1 => {
            return Some(category_count as i32 + 2);
        }
        ("categories", "left", target) if target == category_count as i32 + 2 => {
            return Some(category_count as i32 + 1);
        }
        ("categories", "right", target) if target == category_count as i32 + 2 => {
            return Some(category_count as i32 + 3);
        }
        ("categories", "left", target) if target == category_count as i32 + 3 => {
            return Some(category_count as i32 + 2);
        }
        ("execution", "right", 5) if is_local => return Some(6),
        ("execution", "left", 6) if is_local => return Some(5),
        ("execution", "right", 6) => return Some(7),
        ("execution", "left", 7) => return Some(6),
        (_, "left" | "right", _) => return None,
        _ => (),
    }
    match page {
        "manual" if action == "up" && matches!(current, 10 | 11) => return Some(9),
        "categories"
            if action == "up" && current >= category_count as i32 + 2 && category_count > 0 =>
        {
            return Some(category_count as i32 + 1);
        }
        "execution" if action == "up" && is_local && matches!(current, 6 | 7) => return Some(5),
        _ => (),
    }
    spatial_focus_neighbor(current, action, &positions, &available)
}

pub(super) fn editor_page_focus_is_text(page: &str, target: i32, is_local: bool) -> bool {
    match page {
        "manual" => (2..=9).contains(&target),
        "execution" => is_local && (2..=5).contains(&target),
        _ => false,
    }
}

pub(super) fn artwork_focus_neighbor(current: i32, action: &str, has_swap: bool) -> Option<i32> {
    const POSITIONS: [(i32, i32); 13] = [
        (0, 0),
        (2, 0),
        (0, 1),
        (1, 1),
        (2, 1),
        (0, 2),
        (1, 2),
        (0, 3),
        (1, 3),
        (2, 3),
        (3, 3),
        (1, 5),
        (2, 5),
    ];
    let mut available = vec![true; POSITIONS.len()];
    available[6] = has_swap;
    spatial_focus_neighbor(current, action, &POSITIONS, &available)
}

pub(super) fn artwork_result_focus_neighbor(
    current: i32,
    count: i32,
    columns: i32,
    action: &str,
) -> Option<i32> {
    if current < 0 || current >= count || columns < 1 {
        return None;
    }
    match action {
        "left" if current > 0 => Some(current - 1),
        "right" if current + 1 < count => Some(current + 1),
        "up" if current >= columns => Some(current - columns),
        "down" if current + columns < count => Some(current + columns),
        "down" if current + 1 < count => Some(count - 1),
        _ => None,
    }
}

pub(super) fn spatial_focus_neighbor(
    current: i32,
    action: &str,
    positions: &[(i32, i32)],
    available: &[bool],
) -> Option<i32> {
    let Some((origin_x, origin_y)) = positions
        .get(current as usize)
        .copied()
        .filter(|_| current >= 0 && available.get(current as usize).copied().unwrap_or(false))
    else {
        return available
            .iter()
            .position(|available| *available)
            .map(|i| i as i32);
    };
    let mut best = None;
    for (index, (x, y)) in positions.iter().copied().enumerate() {
        if index as i32 == current || !available.get(index).copied().unwrap_or(false) {
            continue;
        }
        let (dx, dy) = (x - origin_x, y - origin_y);
        let (forward, cross) = match action {
            "left" => (-dx, dy.abs()),
            "right" => (dx, dy.abs()),
            "up" => (-dy, dx.abs()),
            "down" => (dy, dx.abs()),
            _ => return None,
        };
        if forward <= 0 {
            continue;
        }
        let score = forward + cross * 4;
        if best.is_none_or(|(best_score, _)| score < best_score) {
            best = Some((score, index as i32));
        }
    }
    best.map(|(_, index)| index)
}

pub(super) fn handle_action(window: &ListWindow, action: &str) {
    if window.get_game_session_active() {
        return;
    }
    if window.get_confirming_remove() {
        match action {
            "left" => window.set_remove_focus_index(0),
            "right" => window.set_remove_focus_index(1),
            "back" | "exit" => window.set_confirming_remove(false),
            "confirm" if window.get_remove_focus_index() == 1 => window.invoke_remove_game(),
            "confirm" => window.set_confirming_remove(false),
            _ => (),
        }
        return;
    }
    if window.get_keyboard_visible() {
        match action {
            "left" => {
                let columns = if window.get_keyboard_row() == 5 {
                    if window.get_keyboard_multiline() {
                        8
                    } else {
                        7
                    }
                } else {
                    keyboard_keys(&window, window.get_keyboard_row()).row_count() as i32
                };
                window.set_keyboard_column(
                    (window.get_keyboard_column() - 1).rem_euclid(columns.max(1)),
                );
            }
            "right" => {
                let columns = if window.get_keyboard_row() == 5 {
                    if window.get_keyboard_multiline() {
                        8
                    } else {
                        7
                    }
                } else {
                    keyboard_keys(&window, window.get_keyboard_row()).row_count() as i32
                };
                window.set_keyboard_column(
                    (window.get_keyboard_column() + 1).rem_euclid(columns.max(1)),
                );
            }
            "up" | "down" => {
                let row =
                    (window.get_keyboard_row() + if action == "up" { -1 } else { 1 }).clamp(0, 5);
                window.set_keyboard_row(row);
                let columns = if row == 5 {
                    if window.get_keyboard_multiline() {
                        8
                    } else {
                        7
                    }
                } else {
                    keyboard_keys(&window, row).row_count() as i32
                };
                window.set_keyboard_column(window.get_keyboard_column().min(columns - 1));
            }
            "play" | "confirm" => {
                if window.get_keyboard_row() == 5 {
                    window.invoke_keyboard_action(window.get_keyboard_column());
                } else if let Some(key) = keyboard_keys(&window, window.get_keyboard_row())
                    .row_data(window.get_keyboard_column().max(0) as usize)
                {
                    window.invoke_type_key(key);
                }
            }
            "page_previous" => window.invoke_erase_last_character(),
            "page_next" => window.invoke_type_key(" ".into()),
            "save" => window.invoke_finish_keyboard(true),
            "back" | "exit" => window.invoke_finish_keyboard(false),
            _ => (),
        }
        return;
    }
    if window.get_combo_popup_open() {
        let key = match action {
            "up" | "left" => slint::platform::Key::UpArrow,
            "down" | "right" => slint::platform::Key::DownArrow,
            "confirm" => slint::platform::Key::Return,
            "back" => slint::platform::Key::Escape,
            _ => return,
        };
        send_key(window, key, false);
        return;
    }
    if action == "confirm" && window.get_text_input_focused() {
        window.set_keyboard_visible(true);
        return;
    }
    if window.get_showing_settings() && window.get_settings_slider_focused() {
        match action {
            "confirm" => {
                send_key(window, slint::platform::Key::Return, false);
                return;
            }
            "left" | "right" => {
                send_key(
                    window,
                    if action == "left" {
                        slint::platform::Key::LeftArrow
                    } else {
                        slint::platform::Key::RightArrow
                    },
                    false,
                );
                return;
            }
            "up" | "down" => {
                send_key(window, slint::platform::Key::Tab, action == "up");
                return;
            }
            _ => (),
        }
    }
    if window.get_showing_settings() && window.get_settings_section() != 1 {
        let section = window.get_settings_section();
        let target = window.get_settings_focus_target();
        let content_focused = target != -1;
        match action {
            "confirm" => send_key(window, slint::platform::Key::Return, false),
            "back" | "exit" => window.invoke_back(),
            "right" if !content_focused => {
                window.invoke_focus_settings_content();
            }
            "right" if target < 0 => send_key(window, slint::platform::Key::Tab, false),
            "right" => {
                if let Some(column) = settings_target_column(section, target) {
                    window.invoke_move_settings_focus(
                        column,
                        window.get_settings_focus_y(),
                        "right".into(),
                    );
                }
            }
            "left" if !content_focused => (),
            "left" if target >= 0 && settings_target_in_left_column(section, target) => {
                window.invoke_clear_settings_focus_target();
                window.invoke_focus_settings_sidebar();
            }
            "left" if target >= 0 => {
                if let Some(column) = settings_target_column(section, target) {
                    window.invoke_move_settings_focus(
                        column,
                        window.get_settings_focus_y(),
                        "left".into(),
                    );
                }
            }
            "left" => {
                window.invoke_clear_settings_focus_target();
                window.invoke_focus_settings_sidebar();
            }
            "up" => send_key(window, slint::platform::Key::Tab, true),
            "down" => send_key(window, slint::platform::Key::Tab, false),
            _ => (),
        }
        if matches!(
            action,
            "confirm" | "back" | "exit" | "left" | "right" | "up" | "down"
        ) {
            return;
        }
    }
    if window.get_showing_settings()
        && window.get_settings_section() == 1
        && matches!(action, "left" | "right")
    {
        if action == "right" && window.get_settings_sidebar_focused() {
            window.invoke_focus_settings_content();
            return;
        }
        let focus_column = window.get_settings_focus_target();
        let on_left = matches!(focus_column, 0 | 1 | 4);
        let on_right = matches!(focus_column, 2 | 3 | 5 | 6 | 7);
        if action == "left" && on_left {
            window.invoke_clear_settings_focus_target();
            window.invoke_focus_settings_sidebar();
        } else if action == "right" && on_left {
            window.invoke_move_settings_focus(0, window.get_settings_focus_y(), "right".into());
        } else if action == "left" && on_right {
            window.invoke_move_settings_focus(1, window.get_settings_focus_y(), "left".into());
        } else if focus_column < 0 || action == "right" && focus_column >= 5 {
            send_key(window, slint::platform::Key::Tab, action == "left");
        } else {
            send_key(
                window,
                if action == "left" {
                    slint::platform::Key::LeftArrow
                } else {
                    slint::platform::Key::RightArrow
                },
                false,
            );
        }
        return;
    }
    if window.get_showing_editor()
        && window.get_editor_page() == "overview"
        && matches!(action, "left" | "right" | "up" | "down")
    {
        if let Some(next) = editor_focus_neighbor(
            window.get_editor_focus_target(),
            action,
            !window.get_edit_banner().is_empty()
                && !window.get_edit_secondary_background().is_empty(),
            !window.get_edit_secondary_background().is_empty(),
        ) {
            window.set_editor_focus_target(next);
            window.set_editor_focus_serial(window.get_editor_focus_serial().wrapping_add(1));
        }
        return;
    }
    if window.get_showing_editor() && window.get_editor_page() != "overview" {
        if matches!(action, "back" | "exit") {
            window.set_editor_page("overview".into());
            return;
        }
        if matches!(action, "left" | "right" | "up" | "down") {
            let page = window.get_editor_page();
            let next = editor_subpage_focus_neighbor(
                page.as_str(),
                window.get_editor_focus_target(),
                action,
                window.get_edit_category_choices().row_count(),
                window.get_edit_is_local(),
            );
            if let Some(next) = next {
                window.set_editor_focus_target(next);
                window.set_editor_focus_serial(window.get_editor_focus_serial().wrapping_add(1));
                window.set_text_input_focused(editor_page_focus_is_text(
                    page.as_str(),
                    next,
                    window.get_edit_is_local(),
                ));
            }
            return;
        }
    }
    if window.get_showing_artwork()
        && action == "confirm"
        && !window.get_artwork_browsing()
        && window.get_artwork_navigation_target() == 12
        && window.get_artwork_provider().as_str() == "wallhaven"
        && window.get_artwork_page() < window.get_artwork_last_page()
        && !window.get_artwork_page_loading()
    {
        window.set_artwork_page_loading(true);
        window.invoke_search_artwork(
            window.get_artwork_provider(),
            window.get_artwork_query(),
            window.get_artwork_field(),
            window.get_artwork_page() + 1,
        );
        return;
    }
    if window.get_showing_artwork()
        && action == "confirm"
        && !window.get_artwork_browsing()
        && window.get_artwork_results_focus_index() >= 0
    {
        window.invoke_choose_artwork(window.get_artwork_results_focus_index());
        return;
    }
    if window.get_showing_activity() && matches!(action, "left" | "right" | "up" | "down") {
        if let Some(next) = spatial_focus_neighbor(
            window.get_activity_focus_target(),
            action,
            &[(0, 0), (2, 0)],
            &[true, true],
        ) {
            window.set_activity_focus_target(next);
            window.set_activity_focus_serial(window.get_activity_focus_serial().wrapping_add(1));
        }
        return;
    }
    if window.get_showing_artwork() && matches!(action, "left" | "right" | "up" | "down") {
        handle_artwork_navigation(window, action);
        return;
    }
    if !window.get_library_active() {
        if window.get_showing_artwork() && window.get_artwork_browsing() {
            let count = window.get_artwork_browser_item_count();
            let index = window.get_artwork_browser_focus_index();
            let columns = window.get_artwork_browser_columns().max(1);
            match action {
                "back" | "exit" => window.invoke_back(),
                "up" if index >= columns => {
                    window.set_artwork_browser_focus_index(index - columns);
                    window.set_artwork_browser_focus_serial(
                        window.get_artwork_browser_focus_serial().wrapping_add(1),
                    );
                }
                "up" if index >= 0 => {
                    window.set_artwork_browser_toolbar_focus_index(3);
                    window.set_artwork_browser_toolbar_focus_serial(
                        window
                            .get_artwork_browser_toolbar_focus_serial()
                            .wrapping_add(1),
                    );
                }
                "up" => {
                    let parent = window.get_artwork_parent_folder();
                    if !parent.is_empty() {
                        window.invoke_browse_artwork_folder(parent);
                    } else {
                        window.set_artwork_browsing(false);
                    }
                }
                "down" if window.get_artwork_browser_toolbar_focus_index() >= 0 => {
                    window.set_artwork_browser_toolbar_focus_index(-1);
                    window.set_artwork_browser_focus_index(index.max(0));
                    window.set_artwork_browser_focus_serial(
                        window.get_artwork_browser_focus_serial().wrapping_add(1),
                    );
                }
                "down"
                    if index >= 0
                        && (index + columns < count || (index / columns + 1) * columns < count) =>
                {
                    window.set_artwork_browser_focus_index((index + columns).min(count - 1));
                    window.set_artwork_browser_focus_serial(
                        window.get_artwork_browser_focus_serial().wrapping_add(1),
                    );
                }
                "down" => send_key(window, slint::platform::Key::Tab, false),
                "left" | "right" if window.get_artwork_browser_toolbar_focus_index() >= 0 => {
                    send_key(window, slint::platform::Key::Tab, action == "left");
                }
                "left" if index >= 0 && index % columns > 0 => {
                    window.set_artwork_browser_focus_index(index - 1);
                    window.set_artwork_browser_focus_serial(
                        window.get_artwork_browser_focus_serial().wrapping_add(1),
                    );
                }
                "left" if index >= 0 => {
                    window.set_artwork_browser_toolbar_focus_index(0);
                    window.set_artwork_browser_toolbar_focus_serial(
                        window
                            .get_artwork_browser_toolbar_focus_serial()
                            .wrapping_add(1),
                    );
                }
                "left" => send_key(window, slint::platform::Key::Tab, true),
                "right" if index >= 0 && index % columns < columns - 1 && index + 1 < count => {
                    window.set_artwork_browser_focus_index(index + 1);
                    window.set_artwork_browser_focus_serial(
                        window.get_artwork_browser_focus_serial().wrapping_add(1),
                    );
                }
                "right" if index >= 0 => {
                    window.set_artwork_browser_toolbar_focus_index(5);
                    window.set_artwork_browser_toolbar_focus_serial(
                        window
                            .get_artwork_browser_toolbar_focus_serial()
                            .wrapping_add(1),
                    );
                }
                "right" => send_key(window, slint::platform::Key::Tab, false),
                "save" if window.get_artwork_browser_selected_valid() => {
                    window.set_artwork_location(window.get_artwork_browser_selected_path());
                    window.invoke_import_artwork();
                }
                "confirm" => send_key(window, slint::platform::Key::Return, false),
                _ => (),
            }
            return;
        }
        match action {
            "back" | "exit" => window.invoke_back(),
            "save" if window.get_showing_editor() && !window.get_confirming_remove() => {
                window.invoke_save_game()
            }
            "save" if window.get_showing_settings() => window.invoke_save_settings(),
            "left" => send_key(window, slint::platform::Key::LeftArrow, false),
            "right" => send_key(window, slint::platform::Key::RightArrow, false),
            "up" => send_key(window, slint::platform::Key::Tab, true),
            "down" => send_key(window, slint::platform::Key::Tab, false),
            "confirm" => send_key(window, slint::platform::Key::Return, false),
            _ => (),
        }
        return;
    }
    let side_list = matches!(window.get_list_side().as_str(), "left" | "right");
    let nintendo_controller = window.get_controller_type().as_str() == "nintendo";
    if action == "confirm" && nintendo_controller {
        let recent_games = window.get_recent_games();
        if let Some(game) = recent_games.row_data(0) {
            window.set_gamepad_toolbar_focus(false);
            window.invoke_open_recent_game(game.id);
        }
        return;
    }
    if action == "back" && !nintendo_controller && window.get_show_last_played_widget() {
        let recent_games = window.get_recent_games();
        if let Some(game) = recent_games.row_data(0) {
            window.set_gamepad_toolbar_focus(false);
            window.invoke_open_recent_game(game.id);
            return;
        }
    }
    if window.get_gamepad_toolbar_focus() {
        window.invoke_focus_library();
    }
    if action == "confirm" {
        if window.get_games().row_count() == 0 {
            window.set_settings_section(3);
            window.set_showing_settings(true);
        } else {
            window.invoke_play_selected();
        }
        return;
    }
    if window.get_games().row_count() == 0 && action == "up" {
        window.invoke_focus_search();
        return;
    }
    handle_library_action(window, action, side_list);
}

pub(super) fn set_artwork_focus(window: &ListWindow, target: i32) {
    window.set_artwork_navigation_target(target);
    window.set_artwork_navigation_serial(window.get_artwork_navigation_serial().wrapping_add(1));
    window.set_text_input_focused(matches!(target, 2 | 9));
}

pub(super) fn set_artwork_results_focus(window: &ListWindow, index: i32) {
    window.set_artwork_results_focus_index(index);
    window.set_artwork_results_focus_serial(
        window.get_artwork_results_focus_serial().wrapping_add(1),
    );
    window.set_text_input_focused(false);
}

pub(super) fn set_artwork_browser_toolbar_focus(window: &ListWindow, index: i32) {
    window.set_artwork_browser_toolbar_focus_index(index);
    window.set_artwork_browser_toolbar_focus_serial(
        window
            .get_artwork_browser_toolbar_focus_serial()
            .wrapping_add(1),
    );
    window.set_text_input_focused(false);
}

pub(super) fn set_artwork_browser_grid_focus(window: &ListWindow, index: i32) {
    window.set_artwork_browser_toolbar_focus_index(-1);
    window.set_artwork_browser_focus_index(index);
    window.set_artwork_browser_focus_serial(
        window.get_artwork_browser_focus_serial().wrapping_add(1),
    );
    window.set_text_input_focused(false);
}

pub(super) fn handle_artwork_navigation(window: &ListWindow, action: &str) {
    if window.get_artwork_browsing() {
        let count = window.get_artwork_browser_item_count();
        let columns = window.get_artwork_browser_columns().max(1);
        let index = window.get_artwork_browser_focus_index();
        let toolbar = window.get_artwork_browser_toolbar_focus_index();
        let target = window.get_artwork_navigation_target();

        if target >= 11 {
            match action {
                "left" if target == 12 => set_artwork_focus(window, 11),
                "right" if target == 11 => set_artwork_focus(window, 12),
                "up" if count > 0 => set_artwork_browser_grid_focus(window, count - 1),
                _ => (),
            }
            return;
        }

        if toolbar >= 0 {
            match action {
                "left" if toolbar == 4 => set_artwork_browser_toolbar_focus(window, 3),
                "left" if toolbar == 5 && index >= 0 => {
                    set_artwork_browser_grid_focus(window, index)
                }
                "right" if toolbar == 3 => set_artwork_browser_toolbar_focus(window, 4),
                "right" if toolbar <= 2 && count > 0 => {
                    set_artwork_browser_grid_focus(window, index.max(0))
                }
                "up" if toolbar == 0 => {
                    let up = if window.get_artwork_parent_folder().is_empty() {
                        4
                    } else {
                        3
                    };
                    set_artwork_browser_toolbar_focus(window, up);
                }
                "up" if toolbar == 1 => set_artwork_browser_toolbar_focus(window, 0),
                "up" if toolbar == 2 => {
                    let previous = if window.get_artwork_pictures().is_empty() {
                        0
                    } else {
                        1
                    };
                    set_artwork_browser_toolbar_focus(window, previous);
                }
                "up" if toolbar == 3 && !window.get_artwork_parent_folder().is_empty() => {
                    window.invoke_browse_artwork_folder(window.get_artwork_parent_folder());
                }
                "up" if toolbar == 5 && index >= 0 => set_artwork_browser_grid_focus(window, index),
                "down" if toolbar <= 2 => {
                    let next = match toolbar {
                        0 if !window.get_artwork_pictures().is_empty() => Some(1),
                        0 if !window.get_artwork_downloads().is_empty() => Some(2),
                        1 if !window.get_artwork_downloads().is_empty() => Some(2),
                        _ => None,
                    };
                    if let Some(next) = next {
                        set_artwork_browser_toolbar_focus(window, next);
                    } else if count > 0 {
                        set_artwork_browser_grid_focus(window, index.max(0));
                    } else {
                        set_artwork_focus(window, 11);
                    }
                }
                "down" if count > 0 => set_artwork_browser_grid_focus(window, index.max(0)),
                "down" => set_artwork_focus(window, 11),
                _ => (),
            }
            return;
        }

        if index >= 0 {
            if let Some(next) = artwork_result_focus_neighbor(index, count, columns, action) {
                set_artwork_browser_grid_focus(window, next);
                return;
            }
            match action {
                "up" => {
                    set_artwork_browser_toolbar_focus(
                        window,
                        if window.get_artwork_parent_folder().is_empty() {
                            4
                        } else {
                            3
                        },
                    );
                }
                "left" if index % columns == 0 => set_artwork_browser_toolbar_focus(window, 0),
                "right" if window.get_artwork_browser_selected_valid() => {
                    set_artwork_browser_toolbar_focus(window, 5)
                }
                "down" => {
                    set_artwork_browser_grid_focus(window, -1);
                    set_artwork_focus(window, 11);
                }
                _ => (),
            }
            return;
        }

        if count > 0 {
            set_artwork_browser_toolbar_focus(window, 3);
        } else {
            set_artwork_focus(window, 11);
        }
        return;
    }

    let result_index = window.get_artwork_results_focus_index();
    let count = window.get_artwork_results().row_count() as i32;
    let columns = window.get_artwork_result_columns().max(1);
    if result_index >= 0 {
        if let Some(next) = artwork_result_focus_neighbor(result_index, count, columns, action) {
            set_artwork_results_focus(window, next);
        } else if action == "up" && result_index < columns {
            set_artwork_results_focus(window, -1);
            set_artwork_focus(window, 9);
        } else if action == "down" {
            set_artwork_results_focus(window, -1);
            set_artwork_focus(
                window,
                if window.get_artwork_provider().as_str() == "wallhaven"
                    && window.get_artwork_page() < window.get_artwork_last_page()
                {
                    12
                } else {
                    11
                },
            );
        }
        return;
    }

    let target = window.get_artwork_navigation_target();
    if action == "down" && (7..=10).contains(&target) && count > 0 {
        set_artwork_results_focus(window, 0);
        return;
    }
    if action == "up" && target >= 11 && count > 0 {
        set_artwork_results_focus(window, count - 1);
        return;
    }
    if let Some(next) = artwork_focus_neighbor(
        target,
        action,
        !window.get_edit_banner().is_empty() && !window.get_edit_secondary_background().is_empty(),
    ) {
        set_artwork_focus(window, next);
    }
}

pub(super) fn handle_library_action(window: &ListWindow, action: &str, side_list: bool) {
    if window.get_library_layout().as_str() == "grid" {
        match action {
            "up" | "down" | "left" | "right" => {
                window.invoke_navigate_grid(action.into());
                return;
            }
            "page_next" | "grid_page_next" => {
                window.invoke_grid_page(1);
                return;
            }
            "page_previous" | "grid_page_previous" => {
                window.invoke_grid_page(-1);
                return;
            }
            _ => (),
        }
    }
    match action {
        "up" | "left" if side_list || action == "left" => {
            let count = window.get_games().row_count();
            if count > 0 {
                let index = window.get_selected_index() as usize;
                window.set_selected_index((if index == 0 { count - 1 } else { index - 1 }) as i32);
            }
        }
        "down" | "right" if side_list || action == "right" => {
            let count = window.get_games().row_count();
            if count > 0 {
                window.set_selected_index(
                    ((window.get_selected_index() as usize + 1) % count) as i32,
                );
            }
        }
        "play" => window.invoke_play_selected(),
        "save" => window.invoke_begin_edit(),
        "menu" => {
            window.set_settings_section(0);
            window.set_showing_settings(true);
        }
        "appearance_settings" => {
            window.set_settings_section(if window.get_library_layout().as_str() == "grid" {
                4
            } else {
                1
            });
            window.set_showing_settings(true);
        }
        "search" => {
            window.invoke_focus_search();
            window.set_keyboard_visible(true);
        }
        "category_next" | "category_previous" => {
            let labels = window.get_categories();
            let count = labels.row_count();
            if count > 0 {
                let current = window.get_category_index() as usize;
                let next = if action == "category_next" {
                    (current + 1) % count
                } else {
                    (current + count - 1) % count
                };
                window.set_category_index(next as i32);
                if let Some(label) = labels.row_data(next) {
                    window.invoke_category_changed(label);
                }
            }
        }
        "page_next" | "page_previous" => {
            let labels = window.get_letters();
            let count = labels.row_count();
            if count > 0 {
                let current = window.get_letter_index() as usize;
                let next = if action == "page_next" {
                    (current + 1) % count
                } else {
                    (current + count - 1) % count
                };
                window.set_letter_index(next as i32);
                if let Some(label) = labels.row_data(next) {
                    window.invoke_letter_changed(label);
                }
            }
        }
        "back" => window.invoke_back(),
        "exit" => {
            if window.get_showing_settings()
                || window.get_showing_editor()
                || window.get_showing_add_game()
            {
                window.invoke_back();
            } else if window.get_search_query().is_empty() {
                window.invoke_close_window();
            } else {
                window.set_search_query("".into());
                window.invoke_search_changed("".into());
            }
        }
        "tray" => window.invoke_to_tray(),
        _ => (),
    }
}
