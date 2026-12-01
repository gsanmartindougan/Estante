use super::*;

pub(super) fn set_categories(window: &ListWindow, library: &Library, categories: &[String]) {
    let primary = library.primary_category().unwrap_or_default();
    window.set_primary_category(primary.into());
    let names = std::iter::once("Todos".to_owned())
        .chain(categories.iter().cloned())
        .collect::<Vec<_>>();
    let selected = window.get_category_default_selection().to_string();
    let index = names
        .iter()
        .position(|name| name == &selected)
        .or_else(|| names.iter().position(|name| name == primary))
        .unwrap_or(0);
    window.set_category_default_selection(names[index].clone().into());
    window.set_category_default_index(index as i32);
    window.set_categories(ModelRc::new(VecModel::from(
        names.into_iter().map(Into::into).collect::<Vec<_>>(),
    )));
}

pub(super) fn set_filtered_games(
    window: &ListWindow,
    games: &[Game],
    _categories: &[String],
    activities: &HashMap<String, (String, String)>,
    filters: &Rc<RefCell<(String, String)>>,
    visible: &Rc<RefCell<Vec<Game>>>,
) {
    let previous_model = window.get_games();
    let previous_rows = window
        .get_visible_game_indices()
        .iter()
        .filter_map(|index| previous_model.row_data(index as usize))
        .map(|row| (row.id.to_string(), row))
        .collect::<HashMap<_, _>>();
    let previous = previous_model
        .row_data(window.get_selected_index().max(0) as usize)
        .map(|game| game.id);
    let (query, category) = filters.borrow().clone();
    let query = crate::normalize_search(query.trim());
    let selected = games
        .iter()
        .filter(|game| {
            (category.is_empty() || game.categories().contains(&category))
                && (query.is_empty()
                    || crate::normalize_search(&format!(
                        "{} {}",
                        game.title(),
                        metadata_text(game.metadata(), "title")
                    ))
                    .contains(&query))
        })
        .cloned()
        .collect::<Vec<_>>();
    let selected_index = previous
        .as_ref()
        .and_then(|id| selected.iter().position(|game| game.id() == id.as_str()))
        .unwrap_or(0);
    let letters = selected
        .iter()
        .map(|game| crate::title_initial(game.title()).to_string())
        .collect::<std::collections::BTreeSet<_>>();
    window.set_letters(ModelRc::new(VecModel::from(
        letters
            .into_iter()
            .map(Into::into)
            .collect::<Vec<slint::SharedString>>(),
    )));
    window.set_category_index(
        _categories
            .iter()
            .position(|value| value == &category)
            .map_or(0, |index| index as i32 + 1),
    );
    let rows = selected
        .iter()
        .enumerate()
        .map(|(index, game)| {
            let mut row = game_row(
                game,
                activities
                    .get(game.id())
                    .map(|activity| (activity.0.as_str(), activity.1.as_str()))
                    .unwrap_or(("", "")),
            );
            if let Some(previous) = previous_rows.get(row.id.as_str())
                && previous.logo_path == row.logo_path
                && previous.square_cover_path == row.square_cover_path
                && previous.cover_path == row.cover_path
            {
                row.list_is_logo = previous.list_is_logo;
                row.list_image = previous.list_image.clone();
                row.cover_image = previous.cover_image.clone();
                row.square_cover_image = previous.square_cover_image.clone();
            }
            row.source_index = index as i32;
            row
        })
        .collect::<Vec<_>>();
    visible.replace(selected);
    window.set_suspend_selection_updates(true);
    window.set_visible_game_indices(ModelRc::new(VecModel::from(Vec::<i32>::new())));
    window.set_games(ModelRc::new(VecModel::from(rows)));
    window.set_selected_index(selected_index as i32);
    window.set_suspend_selection_updates(false);
    window.invoke_selection_changed(selected_index as i32);
    sync_letter_index(window, &visible.borrow());
}

pub(super) fn sync_recent_games_widget(window: &ListWindow, library: &Library, games: &[Game]) {
    let recent = library
        .recent_games(games, 1)
        .into_iter()
        .map(|game| {
            let title = game
                .metadata()
                .get("title")
                .and_then(Value::as_str)
                .filter(|title| !title.is_empty())
                .unwrap_or_else(|| game.title());
            let cover = [
                game.field("cover"),
                game.field("square_cover")
                    .or_else(|| game.field("squareCover")),
                game.field("logo"),
            ]
            .into_iter()
            .flatten()
            .filter(|path| !path.is_empty())
            .find_map(|path| {
                let candidate = image(Some(path));
                (candidate.size().width > 0).then_some(candidate)
            })
            .unwrap_or_default();
            RecentGameRow {
                id: game.id().into(),
                title: title.into(),
                cover,
            }
        })
        .collect::<Vec<_>>();
    window.set_recent_games(ModelRc::new(VecModel::from(recent)));
}

pub(super) fn sync_umu_profiles(window: &ListWindow, settings: &Value, games: &[Game]) {
    let profiles = crate::prefix_profiles::parse_prefix_profiles(settings).unwrap_or_default();
    window.set_umu_profile_games(ModelRc::new(VecModel::from(
        games
            .iter()
            .filter(|game| game.kind() == "local" && game.field("launch_mode") == Some("umu"))
            .filter_map(|game| {
                game.field("umu_prefix_profile")
                    .map(|profile_id| UmuProfileGameRow {
                        profile_id: profile_id.into(),
                        game_id: game.id().into(),
                        title: game.title().into(),
                    })
            })
            .collect::<Vec<_>>(),
    )));
    window.set_umu_prefix_profiles(ModelRc::new(VecModel::from(
        profiles
            .iter()
            .map(|profile| PrefixProfileRow {
                id: profile.id.clone().into(),
                name: profile.name.clone().into(),
                path: profile.path.to_string_lossy().into_owned().into(),
                in_use: games
                    .iter()
                    .any(|game| game.field("umu_prefix_profile") == Some(profile.id.as_str())),
                games_count: games
                    .iter()
                    .filter(|game| {
                        game.kind() == "local"
                            && game.field("launch_mode") == Some("umu")
                            && game.field("umu_prefix_profile") == Some(profile.id.as_str())
                    })
                    .count() as i32,
            })
            .collect::<Vec<_>>(),
    )));
    window.set_umu_default_prefix_profile(
        settings
            .get("umu_default_prefix_profile")
            .and_then(Value::as_str)
            .unwrap_or_default()
            .into(),
    );
}

pub(super) fn game_row(game: &Game, activity: (&str, &str)) -> GameRow {
    let metadata = game.metadata();
    let genre_tags = metadata
        .get("genres")
        .and_then(Value::as_array)
        .map(|genres| {
            genres
                .iter()
                .filter_map(Value::as_str)
                .filter(|genre| !genre.is_empty())
                .map(Into::into)
                .collect::<Vec<slint::SharedString>>()
        })
        .or_else(|| {
            metadata
                .get("genres")
                .and_then(Value::as_str)
                .filter(|genre| !genre.is_empty())
                .map(|genre| vec![genre.into()])
        })
        .unwrap_or_default();
    let mut details = Vec::new();
    for (label, key) in [
        ("Estudio", "developers"),
        ("Editora", "publishers"),
        ("Plataformas", "platforms"),
        ("Lanzamiento", "release_date"),
    ] {
        let value = metadata_text(metadata, key);
        if !value.is_empty() {
            details.push(format!("{label}: {value}"));
        }
    }
    GameRow {
        source_index: 0,
        id: game.id().into(),
        title: game
            .metadata()
            .get("title")
            .and_then(Value::as_str)
            .filter(|title| !title.is_empty())
            .unwrap_or_else(|| game.title())
            .into(),
        launcher: if game.kind() == "local" && game.field("launch_mode") == Some("umu") {
            game.kind_label()
        } else {
            game.field("kind").unwrap_or_default()
        }
        .into(),
        path: game.field("path").unwrap_or_default().into(),
        arguments: game.field("arguments").unwrap_or_default().into(),
        cwd: game.field("cwd").unwrap_or_default().into(),
        cover_path: game.field("cover").unwrap_or_default().into(),
        square_cover_path: game
            .field("square_cover")
            .or_else(|| game.field("squareCover"))
            .unwrap_or_default()
            .into(),
        logo_path: game.field("logo").unwrap_or_default().into(),
        banner_path: game.field("banner").unwrap_or_default().into(),
        secondary_background_path: game
            .field("banner_secondary")
            .or_else(|| game.field("secondary"))
            .unwrap_or_default()
            .into(),
        subtitle: game.categories().join(" · ").into(),
        categories: game.categories().join(", ").into(),
        description: metadata
            .get("synopsis")
            .and_then(Value::as_str)
            .filter(|value| !value.is_empty())
            .or_else(|| {
                metadata
                    .get("description")
                    .and_then(Value::as_str)
                    .filter(|value| !value.is_empty())
            })
            .unwrap_or_default()
            .into(),
        synopsis: game
            .field("synopsis")
            .or_else(|| metadata.get("synopsis").and_then(Value::as_str))
            .unwrap_or_default()
            .into(),
        genre_tags: ModelRc::new(VecModel::from(genre_tags)),
        release_date: metadata_text(metadata, "release_date").into(),
        developers: metadata_text(metadata, "developers").into(),
        publishers: metadata_text(metadata, "publishers").into(),
        genres: metadata_text(metadata, "genres").into(),
        platforms: metadata_text(metadata, "platforms").into(),
        metadata_source: metadata_text(metadata, "source").into(),
        metadata_entity_id: metadata_text(metadata, "entity_id").into(),
        steam_appid: metadata_text(metadata, "steam_appid").into(),
        activity: activity.0.into(),
        activity_history: activity.1.into(),
        details: details.join("\n").into(),
        cover_image: Image::default(),
        square_cover_image: Image::default(),
        list_image: Image::default(),
        list_is_logo: false,
    }
}

pub(super) fn visible_carousel_indices(selected: usize, count: usize, radius: usize) -> Vec<i32> {
    if count == 0 {
        return Vec::new();
    }
    let count = count as isize;
    let selected = selected.min(count as usize - 1) as isize;
    let radius = radius.min(count as usize / 2) as isize;
    let mut indices = (-(radius)..=radius)
        .map(|offset| (selected + offset).rem_euclid(count) as i32)
        .collect::<std::collections::HashSet<_>>()
        .into_iter()
        .collect::<Vec<_>>();
    // Preserve the repeater's original source-index paint order for overlapping rows.
    indices.sort_unstable();
    indices
}

pub(super) fn sync_letter_index(window: &ListWindow, games: &[Game]) {
    let initial = games
        .get(window.get_selected_index().max(0) as usize)
        .map(|game| crate::title_initial(game.title()).to_string())
        .unwrap_or_default();
    let index = window
        .get_letters()
        .iter()
        .position(|letter| letter.as_str() == initial)
        .unwrap_or(0);
    window.set_letter_index(index as i32);
}
