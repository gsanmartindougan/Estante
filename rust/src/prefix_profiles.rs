//! Parsing and lookup helpers for reusable UMU prefix profiles stored in settings.
//!
//! Settings use `umu_prefix_profiles: [{ id, name, path }]` and an optional
//! `umu_default_prefix_profile` containing a profile ID. Profile paths are the
//! base folders for new per-game WINEPREFIX paths; older games without an
//! explicit `umu_prefix_path` continue to use their profile path directly.

use serde_json::Value;
use std::path::{Path, PathBuf};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PrefixProfile {
    pub id: String,
    pub name: String,
    pub path: PathBuf,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PrefixProfileError(pub String);

impl std::fmt::Display for PrefixProfileError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.0)
    }
}

impl std::error::Error for PrefixProfileError {}

fn error(message: impl Into<String>) -> PrefixProfileError {
    PrefixProfileError(message.into())
}

fn required_string<'a>(
    value: &'a Value,
    field: &str,
    index: usize,
) -> Result<&'a str, PrefixProfileError> {
    value
        .get(field)
        .and_then(Value::as_str)
        .filter(|text| !text.trim().is_empty())
        .ok_or_else(|| {
            error(format!(
                "umu_prefix_profiles[{index}].{field} must be a nonempty string"
            ))
        })
}

fn valid_path(path: &str) -> bool {
    !path.trim().is_empty() && !path.contains('\0') && Path::new(path).components().next().is_some()
}

/// Parse and validate the profile array from a settings JSON object.
///
/// Missing profile settings means there are no profiles. IDs must be unique using exact string comparison; names are unique
/// case-insensitively. Paths may be absolute or relative; the helper validates
/// their textual/path syntax, not filesystem existence. Callers resolve a
/// relative path against Estante's data directory, never the game's cwd.
pub fn parse_prefix_profiles(settings: &Value) -> Result<Vec<PrefixProfile>, PrefixProfileError> {
    let Some(raw) = settings.get("umu_prefix_profiles") else {
        return Ok(Vec::new());
    };
    let rows = raw
        .as_array()
        .ok_or_else(|| error("umu_prefix_profiles must be an array"))?;
    let mut profiles = Vec::with_capacity(rows.len());
    let mut ids = std::collections::HashSet::new();
    let mut names = std::collections::HashSet::new();
    let mut paths = std::collections::HashSet::new();

    for (index, row) in rows.iter().enumerate() {
        if !row.is_object() {
            return Err(error(format!(
                "umu_prefix_profiles[{index}] must be an object"
            )));
        }
        let id = required_string(row, "id", index)?.trim().to_owned();
        let name = required_string(row, "name", index)?.trim().to_owned();
        let path = required_string(row, "path", index)?;
        if !valid_path(path) {
            return Err(error(format!(
                "umu_prefix_profiles[{index}].path is invalid"
            )));
        }
        if !ids.insert(id.clone()) {
            return Err(error(format!("duplicate UMU prefix profile id: {id}")));
        }
        if !names.insert(name.to_lowercase()) {
            return Err(error(format!("duplicate UMU prefix profile name: {name}")));
        }
        let path = path.trim();
        if !paths.insert(path.to_owned()) {
            return Err(error(format!("duplicate UMU prefix profile path: {path}")));
        }
        profiles.push(PrefixProfile {
            id,
            name,
            path: PathBuf::from(path.trim()),
        });
    }

    if let Some(default) = settings.get("umu_default_prefix_profile") {
        let default = default
            .as_str()
            .filter(|id| !id.trim().is_empty())
            .ok_or_else(|| error("umu_default_prefix_profile must be a nonempty profile id"))?
            .trim();
        if !profiles.iter().any(|profile| profile.id == default) {
            return Err(error(format!(
                "default UMU prefix profile does not exist: {default}"
            )));
        }
    }

    Ok(profiles)
}

/// Return the profile with the requested ID, if present.
pub fn prefix_profile_by_id<'a>(
    profiles: &'a [PrefixProfile],
    id: &str,
) -> Option<&'a PrefixProfile> {
    profiles.iter().find(|profile| profile.id == id)
}

/// Resolve an explicitly selected ID, falling back to the configured default.
/// Returns `None` when neither ID is set. Invalid references return an error.
pub fn resolve_prefix_profile<'a>(
    settings: &Value,
    profiles: &'a [PrefixProfile],
    selected_id: Option<&str>,
) -> Result<Option<&'a PrefixProfile>, PrefixProfileError> {
    let id = selected_id.or_else(|| {
        settings
            .get("umu_default_prefix_profile")
            .and_then(Value::as_str)
    });
    match id {
        None => Ok(None),
        Some(id) => prefix_profile_by_id(profiles, id)
            .map(Some)
            .ok_or_else(|| error(format!("UMU prefix profile does not exist: {id}"))),
    }
}
