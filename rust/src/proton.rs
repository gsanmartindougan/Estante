//! Discovery of Proton builds already installed in Steam libraries and system directories.
//!
//! This module only reports folders on disk; it never downloads or installs tools.

use std::collections::{HashMap, HashSet};
use std::env;
use std::fs;
use std::path::{Path, PathBuf};

/// An installed Proton-compatible directory found on this machine.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ProtonTool {
    /// Stable display name, normally the directory's basename.
    pub label: String,
    /// Canonical path to the installed directory.
    pub path: PathBuf,
}

/// Find Proton folders beneath common native/Flatpak Steam roots, their libraries,
/// and system-wide Steam directories such as `/usr/share/steam`.
///
/// `home` and `data` are the user's home and XDG data directories respectively.
/// Unreadable or malformed Steam metadata is skipped, so a partial result is returned.
pub fn discover(home: &Path, data: &Path) -> Vec<ProtonTool> {
    let flatpak = home.join(".var/app/com.valvesoftware.Steam");
    let mut candidates = vec![
        data.join("Steam"),
        home.join(".steam/steam"),
        home.join(".steam/root"),
        home.join(".steam/debian-installation"),
        flatpak.join(".local/share/Steam"),
        flatpak.join(".steam/steam"),
        flatpak.join(".steam/root"),
        PathBuf::from("/usr/share/steam"),
        PathBuf::from("/usr/local/share/steam"),
        PathBuf::from("/usr/lib/steam"),
        PathBuf::from("/usr/local/lib/steam"),
    ];
    let mut share_dirs = env::var_os("XDG_DATA_DIRS")
        .map(|value| env::split_paths(&value).collect::<Vec<_>>())
        .unwrap_or_default();
    share_dirs.extend([PathBuf::from("/usr/local/share"), PathBuf::from("/usr/share")]);
    for share_dir in share_dirs {
        if !share_dir.as_os_str().is_empty() {
            candidates.push(share_dir.join("steam"));
            candidates.push(share_dir.join("Steam"));
        }
    }

    let mut roots = Vec::new();
    let mut seen_roots = HashSet::new();
    for candidate in candidates {
        if let Ok(root) = candidate.canonicalize() {
            if root.is_dir() && seen_roots.insert(root.clone()) {
                roots.push(root);
            }
        }
    }

    let mut libraries = Vec::new();
    let mut seen_libraries = HashSet::new();
    for root in &roots {
        add_library(root.clone(), &mut libraries, &mut seen_libraries);
        for registry in [
            root.join("steamapps/libraryfolders.vdf"),
            root.join("config/libraryfolders.vdf"),
        ] {
            if let Ok(contents) = fs::read_to_string(registry) {
                for path in library_paths(&contents) {
                    let path = if let Some(rest) = path.strip_prefix("~/") {
                        home.join(rest)
                    } else {
                        PathBuf::from(path)
                    };
                    add_library(path, &mut libraries, &mut seen_libraries);
                }
            }
        }
    }

    let mut tools = Vec::new();
    let mut seen_tools = HashSet::new();
    for library in libraries {
        let common = library.join("steamapps/common");
        if let Ok(entries) = fs::read_dir(common) {
            for entry in entries.flatten() {
                let path = entry.path();
                let name = entry.file_name().to_string_lossy().into_owned();
                if name.starts_with("Proton") && path.is_dir() {
                    add_tool(path, &mut tools, &mut seen_tools);
                }
            }
        }
        for compat_dir in [
            library.join("compatibilitytools.d"),
            library.join("steamapps/compatibilitytools.d"),
        ] {
            if let Ok(entries) = fs::read_dir(compat_dir) {
                for entry in entries.flatten() {
                    if entry.path().is_dir() {
                        add_tool(entry.path(), &mut tools, &mut seen_tools);
                    }
                }
            }
        }
    }
    let mut label_counts = HashMap::<String, usize>::new();
    for tool in &tools {
        *label_counts.entry(tool.label.clone()).or_default() += 1;
    }
    for tool in &mut tools {
        if label_counts.get(&tool.label).copied().unwrap_or_default() > 1 {
            tool.label = format!("{} — {}", tool.label, tool.path.display());
        }
    }
    tools.sort_by(|a, b| {
        a.label
            .to_lowercase()
            .cmp(&b.label.to_lowercase())
            .then(a.path.cmp(&b.path))
    });
    tools
}

fn add_library(path: PathBuf, libraries: &mut Vec<PathBuf>, seen: &mut HashSet<PathBuf>) {
    if let Ok(path) = path.canonicalize() {
        if path.is_dir() && seen.insert(path.clone()) {
            libraries.push(path);
        }
    }
}

fn add_tool(path: PathBuf, tools: &mut Vec<ProtonTool>, seen: &mut HashSet<PathBuf>) {
    let Ok(path) = path.canonicalize() else {
        return;
    };
    if !path.is_dir() || !path.join("proton").is_file() || !seen.insert(path.clone()) {
        return;
    }
    let label = path
        .file_name()
        .unwrap_or_default()
        .to_string_lossy()
        .into_owned();
    tools.push(ProtonTool { label, path });
}

/// Extract paths from both legacy string and current object forms of libraryfolders.vdf.
fn library_paths(contents: &str) -> Vec<String> {
    let tokens = vdf_tokens(contents);
    let mut paths = Vec::new();
    let mut i = 0;
    while i + 1 < tokens.len() {
        if tokens[i].eq_ignore_ascii_case("libraryfolders") && tokens[i + 1] == "{" {
            i += 2;
            let mut depth = 1usize;
            while i < tokens.len() && depth > 0 {
                if tokens[i] == "{" {
                    depth += 1;
                    i += 1;
                    continue;
                }
                if tokens[i] == "}" {
                    depth -= 1;
                    i += 1;
                    continue;
                }
                if depth == 1 {
                    let value = tokens.get(i + 1).map(String::as_str).unwrap_or_default();
                    if value == "{" {
                        if tokens.get(i + 2).is_some_and(|key| key == "path") {
                            if let Some(path) = tokens.get(i + 3) {
                                paths.push(path.clone());
                            }
                        }
                    } else if Path::new(value).is_absolute() || value.starts_with("~/") {
                        paths.push(value.to_owned());
                    }
                }
                i += 1;
            }
            break;
        }
        i += 1;
    }
    paths
}

fn vdf_tokens(contents: &str) -> Vec<String> {
    let mut chars = contents.chars().peekable();
    let mut tokens = Vec::new();
    while let Some(ch) = chars.next() {
        if ch.is_whitespace() {
            continue;
        }
        if ch == '/' && chars.peek() == Some(&'/') {
            chars.next();
            for c in chars.by_ref() {
                if c == '\n' {
                    break;
                }
            }
            continue;
        }
        match ch {
            '{' | '}' => tokens.push(ch.to_string()),
            '"' => {
                let mut value = String::new();
                let mut escaped = false;
                for c in chars.by_ref() {
                    if escaped {
                        value.push(c);
                        escaped = false;
                    } else if c == '\\' {
                        escaped = true;
                    } else if c == '"' {
                        break;
                    } else {
                        value.push(c);
                    }
                }
                tokens.push(value);
            }
            _ => {
                let mut value = String::from(ch);
                while chars
                    .peek()
                    .is_some_and(|c| !c.is_whitespace() && *c != '{' && *c != '}')
                {
                    value.push(chars.next().unwrap());
                }
                tokens.push(value);
            }
        }
    }
    tokens
}
