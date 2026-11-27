use super::*;

pub(super) fn screensaver_paths(settings: &Value, games: &[Game]) -> Vec<String> {
    if settings.get("screensaver_source").and_then(Value::as_str) == Some("application") {
        let value = settings
            .get("screensaver_background")
            .and_then(Value::as_str)
            .unwrap_or("bundled:6.png");
        let path = if let Some(file) = value.strip_prefix("bundled:") {
            let source = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../assets/backgrounds");
            let executable = std::env::current_exe().ok();
            std::env::var_os("ESTANTE_ASSET_DIR")
                .map(PathBuf::from)
                .into_iter()
                .flat_map(|path| [path.join("backgrounds"), path])
                .chain(executable.into_iter().flat_map(|path| {
                    let parent = path.parent().unwrap_or_else(|| std::path::Path::new(""));
                    [
                        parent.join("assets/backgrounds"),
                        parent.join("../share/estante/assets/backgrounds"),
                        parent.join("../share/estante/backgrounds"),
                    ]
                }))
                .chain([source.clone()])
                .map(|directory| directory.join(file))
                .find(|path| path.is_file())
                .unwrap_or_else(|| source.join(file))
                .to_string_lossy()
                .into_owned()
        } else {
            expand_user_path(clean_image_path(value))
                .to_string_lossy()
                .into_owned()
        };
        return PathBuf::from(&path)
            .is_file()
            .then_some(path)
            .into_iter()
            .collect();
    }
    let mut paths = Vec::new();
    for game in games {
        if let Some(path) = game
            .field("banner")
            .or_else(|| game.field("cover"))
            .filter(|path| PathBuf::from(path).is_file())
            && !paths.iter().any(|existing| existing == path)
        {
            paths.push(path.to_owned());
        }
    }
    paths
}

pub(super) fn screensaver_slide(settings: &Value) -> Duration {
    let value = settings
        .get("screensaver_slide_value")
        .and_then(Value::as_u64)
        .unwrap_or(15)
        .max(1);
    let multiplier = if settings
        .get("screensaver_slide_unit")
        .and_then(Value::as_str)
        == Some("minutes")
    {
        60
    } else {
        1
    };
    Duration::from_secs(value.saturating_mul(multiplier))
}

pub(super) fn screensaver_idle(settings: &Value) -> Duration {
    let value = settings
        .get("screensaver_idle_value")
        .and_then(Value::as_u64)
        .unwrap_or(5)
        .max(1);
    let multiplier = if settings
        .get("screensaver_idle_unit")
        .and_then(Value::as_str)
        == Some("seconds")
    {
        1
    } else {
        60
    };
    Duration::from_secs(value.saturating_mul(multiplier))
}
