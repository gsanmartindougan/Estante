use crate::{
    artwork::ArtworkOption,
    metadata::MetadataOption,
    model::{Game, Library},
};
use image::ImageDecoder;
use serde_json::{Map, Value, json};
use slint::{
    Image, LogicalPosition, Model, ModelRc, SharedPixelBuffer, VecModel,
    platform::{PointerEventButton, WindowEvent},
    winit_030::{EventResult, WinitWindowAccessor, winit::event::WindowEvent as NativeWindowEvent},
};
use std::{
    cell::RefCell,
    collections::HashMap,
    error::Error,
    fs,
    path::{Path, PathBuf},
    rc::Rc,
    sync::atomic::{AtomicBool, AtomicU64, Ordering},
    sync::mpsc,
    sync::{Arc, Condvar, Mutex},
    thread,
    time::{Duration, Instant},
};

slint::include_modules!();

mod artwork;
mod background;
mod controller;
mod device_status;
mod editor;
mod images;
mod library;
mod screensaver;
mod settings;
mod status;
mod window;
use artwork::*;
use background::*;
use controller::*;
use device_status::*;
use editor::*;
use images::*;
use library::*;
use screensaver::*;
use settings::*;
use status::*;
use window::build_window;

static SUPERVISOR_HANDOFF_EXIT: AtomicBool = AtomicBool::new(false);
static CATEGORY_DRAFT_SEQUENCE: AtomicU64 = AtomicU64::new(0);

struct BackgroundRequest {
    generation: u64,
    game: Game,
    split: String,
    blur: i32,
    position: String,
    size: (u32, u32),
    global: Option<String>,
    fill_mode: String,
    fallback_color: [u8; 3],
}

struct RowImageInput {
    index: usize,
    id: String,
    logo_path: String,
    square_cover_path: String,
    cover_path: String,
    selected: bool,
    load_grid_covers: bool,
    load_list_image: bool,
}

struct RowImageRequest {
    generation: u64,
    list_max_width: u32,
    list_max_height: u32,
    cover_max_width: u32,
    cover_max_height: u32,
    list_artwork: String,
    rows: Vec<RowImageInput>,
}

#[derive(Clone)]
struct CategoryDraftOperation {
    action: String,
    name: String,
    previous: String,
    credit: Option<Value>,
}

struct CategoryDraftDirectory {
    path: PathBuf,
}

impl CategoryDraftDirectory {
    fn create(source_root: &Path) -> std::io::Result<Self> {
        let path = std::env::temp_dir().join(format!(
            "estante-category-draft-{}-{}",
            std::process::id(),
            CATEGORY_DRAFT_SEQUENCE.fetch_add(1, Ordering::Relaxed)
        ));
        copy_category_draft_files(source_root, &path)?;
        Ok(Self { path })
    }

    fn reset(&mut self, source_root: &Path) -> std::io::Result<()> {
        fs::remove_dir_all(&self.path)?;
        copy_category_draft_files(source_root, &self.path)
    }
}

impl Drop for CategoryDraftDirectory {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.path);
    }
}

fn copy_category_draft_files(source_root: &Path, draft_root: &Path) -> std::io::Result<()> {
    fs::create_dir_all(draft_root)?;
    let source_library = source_root.join("library.json");
    if source_library.is_file() {
        fs::copy(source_library, draft_root.join("library.json"))?;
    }
    let source_icons = source_root.join("category-icons");
    if source_icons.is_dir() {
        let draft_icons = draft_root.join("category-icons");
        fs::create_dir_all(&draft_icons)?;
        for entry in fs::read_dir(source_icons)? {
            let entry = entry?;
            if entry.file_type()?.is_file() {
                fs::copy(entry.path(), draft_icons.join(entry.file_name()))?;
            }
        }
    }
    Ok(())
}

fn apply_category_draft_operation(
    library: &mut Library,
    operation: &CategoryDraftOperation,
) -> std::io::Result<()> {
    let category = (!operation.name.is_empty()).then_some(operation.name.as_str());
    match operation.action.as_str() {
        "add" => library.add_category(operation.name.trim()),
        "rename" => library.rename_category(&operation.previous, &operation.name),
        "delete" => library.remove_category(&operation.name),
        "up" | "down" => library.move_category(
            &operation.name,
            if operation.action == "up" { -1 } else { 1 },
            &library.games(),
        ),
        "primary" => library.set_primary_category(category, &library.games()),
        "join" | "leave" => library.set_category_member(
            &operation.name,
            &operation.previous,
            operation.action == "join",
        ),
        "icon" => library.import_category_icon(
            category,
            &expand_user_path(operation.previous.trim()),
            operation.credit.clone(),
        ),
        "clear-icon" => library.clear_category_icon(category),
        _ => Ok(()),
    }
}

struct ScreensaverImageRequest {
    generation: u64,
    path: String,
    max_width: u32,
    max_height: u32,
}

struct RowImagePixels {
    width: u32,
    height: u32,
    rgba: Vec<u8>,
    cache_bytes: usize,
}

struct RowImageOutput {
    input: RowImageInput,
    list_is_logo: bool,
    list_image_path: Option<String>,
    cover_image_path: Option<String>,
    square_cover_image_path: Option<String>,
    logo_image_path: Option<String>,
    list_image: Option<Arc<RowImagePixels>>,
    cover_image: Option<Arc<RowImagePixels>>,
    square_cover_image: Option<Arc<RowImagePixels>>,
    logo_image: Option<Arc<RowImagePixels>>,
}

type PendingRowImageRequest = Arc<(Mutex<Option<RowImageRequest>>, Condvar)>;
type PendingScreensaverImageRequest = Arc<(Mutex<Option<ScreensaverImageRequest>>, Condvar)>;

fn background_request_is_current(generation: &AtomicU64, request: u64) -> bool {
    generation.load(Ordering::Acquire) == request
}

fn start_screensaver_image_worker(
    window: &ListWindow,
) -> (Arc<AtomicU64>, PendingScreensaverImageRequest) {
    let generation = Arc::new(AtomicU64::new(0));
    let pending = Arc::new((Mutex::new(None::<ScreensaverImageRequest>), Condvar::new()));
    let generation_for_worker = generation.clone();
    let pending_for_worker = pending.clone();
    let weak = window.as_weak();
    thread::spawn(move || {
        let mut cache = HashMap::new();
        let mut order = std::collections::VecDeque::new();
        let mut cache_bytes = 0usize;
        loop {
            let request = {
                let (latest, ready) = &*pending_for_worker;
                let mut latest = latest.lock().unwrap();
                while latest.is_none() {
                    latest = ready.wait(latest).unwrap();
                }
                latest.take().unwrap()
            };
            if !background_request_is_current(&generation_for_worker, request.generation) {
                continue;
            }
            let pixels = row_image_pixels(
                Some(&request.path),
                request.max_width,
                request.max_height,
                false,
                &mut cache,
                &mut order,
                &mut cache_bytes,
            );
            let fallback_path = request.path.clone();
            let generation = generation_for_worker.clone();
            let request_generation = request.generation;
            if weak
                .upgrade_in_event_loop(move |window| {
                    if !background_request_is_current(&generation, request_generation)
                        || !window.get_screensaver_active()
                    {
                        return;
                    }
                    let rendered = pixels
                        .map(|pixels| row_pixels_to_image(&pixels))
                        .unwrap_or_else(|| image(Some(&fallback_path)));
                    window.set_screensaver_image(rendered);
                })
                .is_err()
            {
                break;
            }
        }
    });
    (generation, pending)
}

fn request_screensaver_image(
    window: &ListWindow,
    path: &str,
    generation: &AtomicU64,
    pending: &PendingScreensaverImageRequest,
) {
    let request_generation = generation.fetch_add(1, Ordering::AcqRel).wrapping_add(1);
    let size = window.window().size();
    let request = ScreensaverImageRequest {
        generation: request_generation,
        path: path.to_owned(),
        max_width: size.width.clamp(1, 2560),
        max_height: size.height.clamp(1, 1440),
    };
    *pending.0.lock().unwrap() = Some(request);
    pending.1.notify_one();
}

fn cancel_screensaver_image_request(
    generation: &AtomicU64,
    pending: &PendingScreensaverImageRequest,
) {
    generation.fetch_add(1, Ordering::AcqRel);
    *pending.0.lock().unwrap() = None;
}

enum ImportOutcome {
    Restored(usize),
    Scraped(usize, usize, Vec<String>),
    Scanned { added: usize, total: usize },
}

const LAUNCHERS: [&str; 3] = ["steam", "faugus", "heroic"];

enum SessionEvent {
    LauncherSnapshot(std::io::Result<std::collections::HashSet<&'static str>>),
    LauncherAction(usize, Result<(), String>),
    Started(String),
    Screensaver,
    TrayStarted(Result<ksni::blocking::Handle<EstanteTray>, String>),
    RestoreFromTray,
    ExitFromTray,
    IconResults(
        String,
        String,
        Result<Vec<crate::category_icons::IconOption>, String>,
    ),
    IconDownloaded(
        u64,
        String,
        crate::category_icons::IconOption,
        Result<PathBuf, String>,
    ),
    ImportFinished(Result<ImportOutcome, String>),
    Warning(String),
    Finished(Result<(), String>),
    Handoff(PathBuf, mpsc::Sender<bool>),
}

struct EstanteTray {
    events: mpsc::Sender<SessionEvent>,
    english: bool,
}

impl ksni::Tray for EstanteTray {
    fn id(&self) -> String {
        "io.github.estante.Launcher".into()
    }

    fn title(&self) -> String {
        "Estante".into()
    }

    fn icon_name(&self) -> String {
        "io.github.estante.Launcher".into()
    }

    fn icon_theme_path(&self) -> String {
        PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("../packaging")
            .to_string_lossy()
            .into_owned()
    }

    fn activate(&mut self, _x: i32, _y: i32) {
        let _ = self.events.send(SessionEvent::RestoreFromTray);
    }

    fn menu(&self) -> Vec<ksni::MenuItem<Self>> {
        use ksni::menu::StandardItem;

        let restore = if self.english {
            "Open Estante"
        } else {
            "Abrir Estante"
        };
        let exit = if self.english { "Quit" } else { "Salir" };
        vec![
            StandardItem {
                label: restore.into(),
                icon_name: "view-restore".into(),
                activate: Box::new(|tray: &mut EstanteTray| {
                    let _ = tray.events.send(SessionEvent::RestoreFromTray);
                }),
                ..Default::default()
            }
            .into(),
            ksni::MenuItem::Separator,
            StandardItem {
                label: exit.into(),
                icon_name: "application-exit".into(),
                activate: Box::new(|tray: &mut EstanteTray| {
                    let _ = tray.events.send(SessionEvent::ExitFromTray);
                }),
                ..Default::default()
            }
            .into(),
        ]
    }
}

pub fn run() -> Result<(), Box<dyn Error>> {
    let library = Library::open_default();
    let settings_root = library.data_dir().to_path_buf();
    let launcher_issues = library
        .settings()
        .map(|settings| crate::launchers::start_configured(&settings))
        .unwrap_or_default();
    let (window, _timer) = build_window(library, true, crate::take_resume_file())?;
    window.set_focus_library_request(true);
    if !launcher_issues.is_empty() {
        set_status_error(
            &window,
            "No se pudieron iniciar algunos lanzadores: ",
            "Could not start some launchers: ",
            launcher_issues.join("; "),
        );
    }
    let run_result = window.run();
    if !SUPERVISOR_HANDOFF_EXIT.swap(false, Ordering::Relaxed)
        && let Ok(settings) = Library::open(settings_root).settings()
    {
        for (client, key) in [
            ("steam", "close_steam_on_exit"),
            ("heroic", "close_heroic_on_exit"),
            ("faugus", "close_faugus_on_exit"),
        ] {
            if settings.get(key).and_then(Value::as_bool) == Some(true)
                && let Err(error) = crate::launchers::operate(client, false)
            {
                eprintln!("Estante: no se pudo cerrar {client}: {error}");
            }
        }
    }
    run_result?;
    Ok(())
}

#[cfg(test)]
#[path = "slint_ui_tests.rs"]
mod tests;
