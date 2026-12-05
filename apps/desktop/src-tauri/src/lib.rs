//! The app's native side.
//!
//! The document, its history and its pixels live in the WebAssembly core in
//! the webview. This side does what a webview cannot: read folders the user
//! chose (templates, fonts, art), ask Scryfall and hexproof.io through the
//! polite, cached client, and make fills, which take seconds of processor or
//! graphics-card time. Commands and files cross the bridge; frames never do.

use cardsmith_cards::file_name::CardInfo;
use cardsmith_fill::tiers::Tiers;
use cardsmith_scryfall::Client;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Mutex;
use tauri::ipc::Response;
use tauri::{AppHandle, Emitter, Manager, State};

/// Where the user keeps things. Saved between runs.
#[derive(Serialize, Deserialize, Clone, Debug, Default)]
#[serde(rename_all = "camelCase", default)]
struct Settings {
    /// Where imported templates are kept (each a folder with doc.json and manifest.json), when
    /// the user moved it in Settings. Empty: the app's own folder. (An older `templatesDir`, chosen
    /// from the card panel, is not read: the library starts in its default place.)
    templates_folder: String,
    fonts_dir: String,
    /// Draw the window through shared memory instead of WebKitGTK's DMA-BUF renderer: slower, but
    /// for graphics drivers that leave parts of the window unpainted. Read at start (see [`safe_drawing`]).
    safe_drawing: bool,
}

/// Before the window is made (it cannot change afterwards): turn WebKitGTK's DMA-BUF renderer off
/// when Settings asks for safe drawing, unless `WEBKIT_DISABLE_DMABUF_RENDERER` is set already.
/// The settings file is read where Tauri keeps it for this app (`$XDG_CONFIG_HOME/<identifier>`).
pub fn safe_drawing() {
    #[cfg(target_os = "linux")]
    {
        if std::env::var_os("WEBKIT_DISABLE_DMABUF_RENDERER").is_some() {
            return;
        }
        let config = std::env::var_os("XDG_CONFIG_HOME").map(PathBuf::from).or_else(|| std::env::var_os("HOME").map(|h| PathBuf::from(h).join(".config")));
        let Some(file) = config.map(|c| c.join("app.cardsmith.desktop").join("settings.json")) else { return };
        let settings: Settings = std::fs::read_to_string(file).ok().and_then(|t| serde_json::from_str(&t).ok()).unwrap_or_default();
        if settings.safe_drawing {
            // Before any thread starts, as setting a variable must be.
            std::env::set_var("WEBKIT_DISABLE_DMABUF_RENDERER", "1");
        }
    }
}

/// What the settings dialog shows: the settings, and where the template library actually is.
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct SettingsView {
    #[serde(flatten)]
    settings: Settings,
    /// The folder templates are kept in now.
    templates_in: String,
    /// Where they are kept unless moved.
    templates_default: String,
    /// The app's own fonts folder, and how many fonts are in it.
    fonts_own: String,
    fonts_own_count: usize,
}

struct Shared {
    /// The template library's default place, in the app's data folder.
    library_default: PathBuf,
    /// Where Proxyshop's fonts are downloaded to, and font files added by hand are copied to.
    /// Read as well as the folder chosen in Settings (whose fonts win where the names are the same).
    fonts_own: PathBuf,
    settings_file: PathBuf,
    settings: Mutex<Settings>,
    /// One client for the whole app, so requests are spaced out whoever asks.
    client: Mutex<Client>,
    cache: PathBuf,
    /// Finished fills waiting to be fetched, by ticket.
    fills: Mutex<(u64, HashMap<u64, Vec<u8>>)>,
    /// Set to stop the template download under way.
    stop_download: AtomicBool,
    /// Set to stop the download of the LaMa model under way.
    stop_model: AtomicBool,
    /// The upscaling model last used, kept loaded, and the flag that stops an upscale under way.
    upscaler: Mutex<Option<(String, cardsmith_fill::upscale::Upscaler)>>,
    /// The fill tiers, kept for the app's life so the LaMa model, once loaded, is not loaded again for every fill.
    tiers: Tiers,
    stop_upscale: AtomicBool,
}

type Answer<T> = Result<T, String>;

/// The cache the command line uses too, so models installed for one are found by the other.
fn cache_dir() -> PathBuf {
    std::env::var_os("XDG_CACHE_HOME").map(PathBuf::from).or_else(|| std::env::var_os("HOME").map(|h| PathBuf::from(h).join(".cache"))).unwrap_or_else(|| PathBuf::from(".cache")).join("cardsmith/scryfall")
}

/// A file inside a folder the user chose, by a relative path that cannot climb out of it.
fn inside(folder: &str, relative: &str) -> Answer<PathBuf> {
    if folder.is_empty() {
        return Err("No folder has been chosen yet.".into());
    }
    let relative = Path::new(relative);
    if relative.is_absolute() || relative.components().any(|c| !matches!(c, std::path::Component::Normal(_))) {
        return Err(format!("{} is not a file inside the folder.", relative.display()));
    }
    Ok(Path::new(folder).join(relative))
}

fn read(path: &Path) -> Answer<Vec<u8>> {
    std::fs::read(path).map_err(|e| format!("{}: {e}", path.display()))
}

// ---- settings --------------------------------------------------------------------

/// The folder imported templates are kept in, made if it is not there yet.
fn library(shared: &Shared) -> Answer<PathBuf> {
    let chosen = shared.settings.lock().unwrap().templates_folder.clone();
    let dir = if chosen.is_empty() { shared.library_default.clone() } else { PathBuf::from(chosen) };
    std::fs::create_dir_all(&dir).map_err(|e| format!("{}: {e}", dir.display()))?;
    Ok(dir)
}

fn library_str(shared: &Shared) -> Answer<String> {
    Ok(library(shared)?.to_string_lossy().into_owned())
}

#[tauri::command]
fn settings(shared: State<Shared>) -> SettingsView {
    let settings = shared.settings.lock().unwrap().clone();
    let templates_in = if settings.templates_folder.is_empty() { shared.library_default.clone() } else { PathBuf::from(&settings.templates_folder) };
    let fonts_own_count = font_names(&shared.fonts_own).len();
    SettingsView { settings, templates_in: templates_in.to_string_lossy().into_owned(), templates_default: shared.library_default.to_string_lossy().into_owned(), fonts_own: shared.fonts_own.to_string_lossy().into_owned(), fonts_own_count }
}

#[tauri::command]
fn save_settings(shared: State<Shared>, settings: Settings) -> Answer<()> {
    if let Some(dir) = shared.settings_file.parent() {
        std::fs::create_dir_all(dir).map_err(|e| format!("{}: {e}", dir.display()))?;
    }
    let text = serde_json::to_string_pretty(&settings).map_err(|e| e.to_string())?;
    std::fs::write(&shared.settings_file, text).map_err(|e| format!("{}: {e}", shared.settings_file.display()))?;
    *shared.settings.lock().unwrap() = settings;
    Ok(())
}

// ---- templates and fonts -----------------------------------------------------------

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct TemplateEntry {
    /// The package's folder name, which is how it is asked for.
    folder: String,
    /// The template's own id, which documents built on it carry.
    id: String,
    name: String,
    /// False when the importer found none of the layers the card engine sets, so no card can be built on it.
    buildable: bool,
}

/// Cardsmith's own templates (`templates/builtin`, made by `tools/builtin-templates.ts`): drawn
/// in shapes only, so a card can be made with nothing downloaded. Built into the program.
macro_rules! builtin {
    ($name:literal) => {
        ($name, include_str!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../templates/builtin/", $name, "/doc.json")), include_str!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../templates/builtin/", $name, "/manifest.json")))
    };
}
const BUILTIN: [(&str, &str, &str); 5] = [builtin!("cardsmith-normal"), builtin!("cardsmith-fullart"), builtin!("cardsmith-extended"), builtin!("cardsmith-classic"), builtin!("cardsmith-classic-extended")];

/// Put the built-in templates into the library where it lacks them, or has an older version.
fn install_builtin(dir: &std::path::Path) {
    let version = |text: &str| serde_json::from_str::<Value>(text).ok().and_then(|m| m["version"].as_u64());
    for (folder, doc, manifest) in BUILTIN {
        let path = dir.join(folder);
        let have = std::fs::read_to_string(path.join("manifest.json")).ok().and_then(|m| version(&m));
        if have.is_some() && have >= version(manifest) && path.join("doc.json").is_file() {
            continue;
        }
        // Not being able to write here only means the built-ins are missing from the list.
        let _ = std::fs::create_dir_all(&path).and_then(|_| std::fs::write(path.join("doc.json"), doc)).and_then(|_| std::fs::write(path.join("manifest.json"), manifest));
    }
}

/// The template packages in the templates folder, by name (the built-in ones among them).
#[tauri::command]
fn templates(shared: State<Shared>) -> Answer<Vec<TemplateEntry>> {
    let dir = library_str(&shared)?;
    install_builtin(std::path::Path::new(&dir));
    let mut found = Vec::new();
    for entry in std::fs::read_dir(&dir).map_err(|e| format!("{dir}: {e}"))?.filter_map(Result::ok) {
        let path = entry.path();
        // Imports still being written are kept in hidden folders.
        if entry.file_name().to_string_lossy().starts_with('.') {
            continue;
        }
        let Ok(manifest) = std::fs::read_to_string(path.join("manifest.json")) else { continue };
        if !path.join("doc.json").is_file() {
            continue;
        }
        let manifest: Value = serde_json::from_str(&manifest).unwrap_or(Value::Null);
        let folder = entry.file_name().to_string_lossy().into_owned();
        let name = manifest["name"].as_str().unwrap_or(&folder).to_string();
        let buildable = manifest["bindings"].as_object().is_some_and(|b| !b.is_empty());
        let id = manifest["id"].as_str().unwrap_or(&folder).to_string();
        found.push(TemplateEntry { folder, id, name, buildable });
    }
    found.sort_by(|a, b| a.name.to_lowercase().cmp(&b.name.to_lowercase()));
    Ok(found)
}

/// A template package's document and manifest, as text.
#[tauri::command(async)]
fn template(shared: State<Shared>, folder: String) -> Answer<Value> {
    let dir = library_str(&shared)?;
    let text = |name: &str| inside(&dir, &format!("{folder}/{name}")).and_then(|p| std::fs::read_to_string(&p).map_err(|e| format!("{}: {e}", p.display())));
    Ok(json!({ "doc": text("doc.json")?, "manifest": text("manifest.json")? }))
}

/// The looks a template in the library offers ("Classic", "Extended Art"), from the PSD it was made
/// from, for the batch window. Empty when it offers only one or is not one of Proxyshop's.
#[tauri::command]
fn template_looks(shared: State<Shared>, folder: String) -> Answer<Vec<String>> {
    let dir = library_str(&shared)?;
    let manifest: Value = inside(&dir, &format!("{folder}/manifest.json")).ok().and_then(|p| std::fs::read_to_string(p).ok()).and_then(|t| serde_json::from_str(&t).ok()).unwrap_or_default();
    let file = manifest["source"]["file"].as_str().unwrap_or(&folder).trim_end_matches(".psd").trim_end_matches(".psb").to_string();
    let looks: Vec<String> = cardsmith_engine::classes::styles(&file).iter().map(|s| s.name.to_string()).collect();
    Ok(if looks.len() > 1 { looks } else { Vec::new() })
}

/// What an art file's name says about its card, as Proxyshop reads it:
/// `Name (Artist) [SET] {number} $creator`.
#[tauri::command]
fn art_name(file: String) -> Value {
    let stem = Path::new(&file).file_stem().map(|s| s.to_string_lossy().into_owned()).unwrap_or(file);
    let info = cardsmith_cards::file_name::parse_card_info(&stem);
    json!({ "name": info.name, "set": info.set, "number": info.number, "artist": info.artist })
}

/// The pictures in a folder (PNG, JPEG, WebP), by full path, sorted by name.
#[tauri::command]
fn pictures_in(folder: String) -> Answer<Vec<String>> {
    let mut found: Vec<String> = std::fs::read_dir(&folder)
        .map_err(|e| format!("{folder}: {e}"))?
        .filter_map(Result::ok)
        .map(|e| e.path())
        .filter(|p| p.is_file() && p.extension().and_then(|e| e.to_str()).is_some_and(|e| matches!(e.to_ascii_lowercase().as_str(), "png" | "jpg" | "jpeg" | "webp")))
        .map(|p| p.to_string_lossy().into_owned())
        .collect();
    found.sort_by_key(|p| p.to_lowercase());
    Ok(found)
}

/// A path in `folder` for a file named `stem.ext` that does not exist yet: `stem (2).ext` and so
/// on when it does. Characters a file name cannot have are left out.
#[tauri::command]
fn free_path(folder: String, stem: String, ext: String) -> Answer<String> {
    let stem: String = stem.chars().filter(|c| !matches!(c, '/' | '\\' | ':' | '*' | '?' | '"' | '<' | '>' | '|')).collect();
    let stem = if stem.trim().is_empty() { "card".to_string() } else { stem.trim().to_string() };
    let dir = PathBuf::from(&folder);
    std::fs::create_dir_all(&dir).map_err(|e| format!("{folder}: {e}"))?;
    let mut path = dir.join(format!("{stem}.{ext}"));
    let mut n = 2;
    while path.exists() {
        path = dir.join(format!("{stem} ({n}).{ext}"));
        n += 1;
    }
    Ok(path.to_string_lossy().into_owned())
}

/// One of a template package's files (an image), as bytes.
#[tauri::command(async)]
fn template_asset(shared: State<Shared>, folder: String, path: String) -> Answer<Response> {
    let dir = library_str(&shared)?;
    Ok(Response::new(read(&inside(&dir, &format!("{folder}/{path}"))?)?))
}

// ---- importing templates -----------------------------------------------------------
//
// The conversion itself runs in the webview (the importer is TypeScript on ag-psd); this side
// reads the PSD and writes the package. A package is written into a hidden folder and only
// takes its name when it is complete, so a failed or stopped import leaves nothing half-made.

/// A template package's name, checked to be a plain folder name.
fn package_name(name: &str) -> Answer<String> {
    let ok = !name.is_empty() && !name.starts_with('.') && !name.contains(['/', '\\']) && name != "..";
    ok.then(|| name.to_string()).ok_or_else(|| format!("\"{name}\" cannot be a template's name."))
}

fn staging(shared: &Shared, name: &str) -> Answer<PathBuf> {
    Ok(library(shared)?.join(format!(".importing-{}", package_name(name)?)))
}

/// Part of a PSD: `length` bytes from `offset`, fewer at its end. Large files cross the bridge
/// much faster in parts than in one piece.
#[tauri::command(async)]
fn psd_part(path: String, offset: u64, length: u64) -> Answer<Response> {
    use std::io::{Read, Seek, SeekFrom};
    let path = PathBuf::from(path);
    if path.extension().and_then(|e| e.to_str()).is_none_or(|e| !matches!(e.to_ascii_lowercase().as_str(), "psd" | "psb")) {
        return Err(format!("{} is not a PSD file.", path.display()));
    }
    let mut file = std::fs::File::open(&path).map_err(|e| format!("{}: {e}", path.display()))?;
    file.seek(SeekFrom::Start(offset)).map_err(|e| format!("{}: {e}", path.display()))?;
    let mut data = Vec::with_capacity(length as usize);
    file.take(length).read_to_end(&mut data).map_err(|e| format!("{}: {e}", path.display()))?;
    Ok(Response::new(data))
}

/// A file's size in bytes.
#[tauri::command]
fn file_size(path: String) -> Answer<u64> {
    std::fs::metadata(&path).map(|m| m.len()).map_err(|e| format!("{path}: {e}"))
}

/// Start writing a template package.
#[tauri::command]
fn import_begin(shared: State<Shared>, name: String) -> Answer<()> {
    let dir = staging(&shared, &name)?;
    if dir.exists() {
        std::fs::remove_dir_all(&dir).map_err(|e| format!("{}: {e}", dir.display()))?;
    }
    std::fs::create_dir_all(dir.join("assets")).map_err(|e| format!("{}: {e}", dir.display()))
}

/// One file of the package being written. The bytes are the request's body.
#[tauri::command]
fn import_write(shared: State<Shared>, request: tauri::ipc::Request) -> Answer<()> {
    let name = header(&request, "x-name")?;
    let path = header(&request, "x-path")?;
    let target = inside(&staging(&shared, &name)?.to_string_lossy(), &path)?;
    let tauri::ipc::InvokeBody::Raw(data) = request.body() else { return Err("There was nothing to write.".into()) };
    if let Some(parent) = target.parent() {
        std::fs::create_dir_all(parent).map_err(|e| format!("{}: {e}", parent.display()))?;
    }
    std::fs::write(&target, data).map_err(|e| format!("{}: {e}", target.display()))
}

/// The package is complete: give it its name, replacing one imported before.
#[tauri::command]
fn import_finish(shared: State<Shared>, name: String) -> Answer<()> {
    let from = staging(&shared, &name)?;
    let to = library(&shared)?.join(package_name(&name)?);
    if to.exists() {
        std::fs::remove_dir_all(&to).map_err(|e| format!("{}: {e}", to.display()))?;
    }
    std::fs::rename(&from, &to).map_err(|e| format!("{}: {e}", to.display()))
}

/// Throw away a package that was not finished.
#[tauri::command]
fn import_abort(shared: State<Shared>, name: String) -> Answer<()> {
    let dir = staging(&shared, &name)?;
    if dir.exists() {
        std::fs::remove_dir_all(&dir).map_err(|e| format!("{}: {e}", dir.display()))?;
    }
    Ok(())
}

// ---- downloading Proxyshop's templates ----------------------------------------------

/// A template Proxyshop's downloader offers, as the download dialog lists it.
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct Downloadable {
    file: String,
    about: String,
    /// The archive's size, roughly.
    bytes: u64,
    /// What it draws: its looks and their layouts ("Normal: normal", "Borderless: planeswalker").
    draws: Vec<String>,
    /// Already in the template library.
    installed: bool,
}

/// Every template in Proxyshop's downloader.
#[tauri::command]
fn template_catalog(shared: State<Shared>) -> Answer<Vec<Downloadable>> {
    use cardsmith_engine::classes::{layout_name, styles};
    let library = library(&shared)?;
    Ok(cardsmith_scryfall::templates::CATALOG
        .iter()
        .map(|entry| {
            let draws = styles(entry.file)
                .iter()
                .map(|style| {
                    let mut layouts: Vec<&str> = style.draws.iter().map(|(layout, _, _)| layout_name(*layout)).collect();
                    layouts.dedup();
                    format!("{}: {}", style.name, layouts.join(", "))
                })
                .collect();
            Downloadable { file: entry.file.into(), about: entry.about.into(), bytes: entry.bytes, draws, installed: library.join(entry.file).join("manifest.json").is_file() }
        })
        .collect())
}

/// How a template download is going, sent to the window as it goes.
#[derive(Serialize, Clone)]
#[serde(rename_all = "camelCase")]
struct DownloadProgress {
    file: String,
    /// "downloading" or "unpacking".
    phase: &'static str,
    done: u64,
    total: Option<u64>,
}

/// Download a template from Proxyshop's list and take its PSD out of the archive. Returns the
/// PSD's path, for the window to import; `discard_download` throws both away afterwards.
#[tauri::command(async)]
fn download_template(app: AppHandle, shared: State<Shared>, file: String) -> Answer<String> {
    let entry = cardsmith_scryfall::templates::entry(&file).ok_or_else(|| format!("\"{file}\" is not in Proxyshop's list of templates."))?;
    shared.stop_download.store(false, Ordering::SeqCst);
    // A client of its own: a download takes minutes, and card lookups should not wait for it.
    let mut client = Client::new(&shared.cache);
    let mut last = 0u64;
    let mut report = |phase: &'static str, done: u64, total: Option<u64>| {
        // Every 2 MB or so is plenty for a progress bar.
        if done < last || done - last >= 2 << 20 || Some(done) == total {
            last = done;
            let _ = app.emit("template-download", DownloadProgress { file: file.clone(), phase, done, total });
        }
        !shared.stop_download.load(Ordering::SeqCst)
    };
    // (A new phase starts below the last count, which `report` takes as a fresh start.)
    let archive = client.template_archive(entry, &mut |done, total| report("downloading", done, total)).map_err(|e| e.to_string())?;
    let unpacked = archive.with_extension("");
    let psd = cardsmith_scryfall::templates::extract_psd(&archive, &unpacked, &mut |done, total| report("unpacking", done, Some(total))).map_err(|e| e.to_string());
    // The archive is not needed once the PSD is out (or could not be had).
    let _ = std::fs::remove_file(&archive);
    Ok(psd?.to_string_lossy().into_owned())
}

/// Stop the template download under way.
#[tauri::command]
fn cancel_download(shared: State<Shared>) {
    shared.stop_download.store(true, Ordering::SeqCst);
}

/// Throw away what was downloaded for a template, once it is imported (or was not wanted).
#[tauri::command]
fn discard_download(shared: State<Shared>, file: String) -> Answer<()> {
    let entry = cardsmith_scryfall::templates::entry(&file).ok_or_else(|| format!("\"{file}\" is not in Proxyshop's list of templates."))?;
    let dir = shared.cache.join("templates");
    let _ = std::fs::remove_file(dir.join(format!("{}.7z", entry.file)));
    let unpacked = dir.join(entry.file);
    if unpacked.exists() {
        std::fs::remove_dir_all(&unpacked).map_err(|e| format!("{}: {e}", unpacked.display()))?;
    }
    Ok(())
}

/// Show the template library in the file manager.
#[tauri::command]
fn show_templates(shared: State<Shared>) -> Answer<()> {
    let dir = library(&shared)?;
    let opener = if cfg!(target_os = "macos") { "open" } else if cfg!(windows) { "explorer" } else { "xdg-open" };
    std::process::Command::new(opener).arg(&dir).spawn().map(|_| ()).map_err(|e| format!("Could not open {}: {e}", dir.display()))
}

fn is_font(path: &Path) -> bool {
    path.extension().and_then(|e| e.to_str()).is_some_and(|e| matches!(e.to_ascii_lowercase().as_str(), "ttf" | "otf" | "ttc"))
}

/// The font files in a folder, sorted (none if it cannot be read).
fn font_names(dir: &Path) -> Vec<String> {
    let mut names: Vec<String> = std::fs::read_dir(dir).map(|d| d.filter_map(Result::ok).filter(|e| is_font(&e.path())).map(|e| e.file_name().to_string_lossy().into_owned()).collect()).unwrap_or_default();
    names.sort();
    names
}

/// The font files the app reads: the folder chosen in Settings, then its own folder (Proxyshop's
/// downloaded fonts and those added by hand), each name once.
#[tauri::command]
fn fonts(shared: State<Shared>) -> Vec<String> {
    let chosen = shared.settings.lock().unwrap().fonts_dir.clone();
    let mut names = if chosen.is_empty() { Vec::new() } else { font_names(Path::new(&chosen)) };
    for name in font_names(&shared.fonts_own) {
        if !names.iter().any(|n| n.eq_ignore_ascii_case(&name)) {
            names.push(name);
        }
    }
    names
}

#[tauri::command(async)]
fn font(shared: State<Shared>, name: String) -> Answer<Response> {
    let chosen = shared.settings.lock().unwrap().fonts_dir.clone();
    let own = shared.fonts_own.to_string_lossy().into_owned();
    let path = [chosen, own].into_iter().filter(|d| !d.is_empty()).filter_map(|d| inside(&d, &name).ok()).find(|p| p.is_file());
    Ok(Response::new(read(&path.ok_or_else(|| format!("No font named {name}"))?)?))
}

/// Download whichever of Proxyshop's fonts the app's own folder lacks (Settings › Download again).
#[tauri::command(async)]
fn download_fonts(shared: State<Shared>) -> cardsmith_scryfall::fonts::FontFetch {
    Client::new(&shared.cache).fetch_fonts(&shared.fonts_own)
}

/// Copy font files the user picked into the app's own fonts folder, for when Proxyshop's cannot be
/// downloaded. Files that are not fonts are left out. Returns how many were copied.
#[tauri::command(async)]
fn install_fonts(shared: State<Shared>, paths: Vec<String>) -> Answer<usize> {
    std::fs::create_dir_all(&shared.fonts_own).map_err(|e| format!("{}: {e}", shared.fonts_own.display()))?;
    let mut copied = 0;
    for path in paths.iter().map(PathBuf::from) {
        let (Some(name), Ok(bytes)) = (path.file_name(), std::fs::read(&path)) else { continue };
        if is_font(&path) && cardsmith_scryfall::fonts::is_font_data(&bytes) {
            std::fs::write(shared.fonts_own.join(name), bytes).map_err(|e| format!("{}: {e}", shared.fonts_own.display()))?;
            copied += 1;
        }
    }
    Ok(copied)
}

/// Show a folder in the file manager (where a batch saved its cards).
#[tauri::command]
fn show_folder(path: String) -> Answer<()> {
    if !Path::new(&path).is_dir() {
        return Err(format!("{path} is not a folder"));
    }
    let opener = if cfg!(target_os = "macos") { "open" } else if cfg!(windows) { "explorer" } else { "xdg-open" };
    std::process::Command::new(opener).arg(&path).spawn().map(|_| ()).map_err(|e| format!("Could not open {path}: {e}"))
}

/// Show the app's own fonts folder in the file manager.
#[tauri::command]
fn show_fonts(shared: State<Shared>) -> Answer<()> {
    std::fs::create_dir_all(&shared.fonts_own).map_err(|e| format!("{}: {e}", shared.fonts_own.display()))?;
    let opener = if cfg!(target_os = "macos") { "open" } else if cfg!(windows) { "explorer" } else { "xdg-open" };
    std::process::Command::new(opener).arg(&shared.fonts_own).spawn().map(|_| ()).map_err(|e| format!("Could not open {}: {e}", shared.fonts_own.display()))
}

/// A picture the user picked for the art, as bytes.
#[tauri::command(async)]
fn art_file(path: String) -> Answer<Response> {
    let path = PathBuf::from(path);
    let is_picture = path.extension().and_then(|e| e.to_str()).is_some_and(|e| matches!(e.to_ascii_lowercase().as_str(), "png" | "jpg" | "jpeg" | "webp"));
    if !is_picture {
        return Err("Art has to be a PNG, JPEG or WebP picture.".into());
    }
    Ok(Response::new(read(&path)?))
}

/// A saved document the user picked to open, as bytes.
#[tauri::command(async)]
fn document_file(path: String) -> Answer<Response> {
    let path = PathBuf::from(path);
    if path.extension().and_then(|e| e.to_str()).is_none_or(|e| !e.eq_ignore_ascii_case("cardsmith")) {
        return Err("That is not a .cardsmith file.".into());
    }
    Ok(Response::new(read(&path)?))
}

/// Write a file the user chose a place for (an exported picture). The bytes
/// are the request's body; the path comes in a header, percent-encoded.
#[tauri::command(async)]
fn write_file(request: tauri::ipc::Request) -> Answer<()> {
    let path = PathBuf::from(header(&request, "x-path")?);
    let tauri::ipc::InvokeBody::Raw(data) = request.body() else { return Err("There was nothing to save.".into()) };
    std::fs::write(&path, data).map_err(|e| format!("{}: {e}", path.display()))
}

// ---- cards -------------------------------------------------------------------------

#[tauri::command(async)]
fn autocomplete(shared: State<Shared>, typed: String) -> Answer<Vec<String>> {
    shared.client.lock().unwrap().autocomplete(&typed).map_err(|e| e.to_string())
}

#[tauri::command(async)]
fn printings(shared: State<Shared>, name: String) -> Answer<Vec<cardsmith_scryfall::Printing>> {
    shared.client.lock().unwrap().printings(&name).map_err(|e| e.to_string())
}

/// What goes with a card's set and rarity: the symbol, the set's size for the
/// collector line, and a basic land's watermark.
fn set_extras(client: &mut Client, set: &str, rarity: &str, basic_land_type: Option<&str>) -> Value {
    let letter = match rarity {
        "uncommon" => "U",
        "rare" => "R",
        "mythic" => "M",
        "special" | "bonus" => "S",
        "timeshifted" => "T",
        _ => "C",
    };
    json!({
        "setSize": client.set_info(set).size,
        "symbolSvg": client.symbol_svg(set, letter),
        "watermarkSvg": basic_land_type.and_then(|name| client.watermark_svg(name)),
    })
}

fn basic_land_type(card: &Value) -> Option<&'static str> {
    let type_line = card["type_line"].as_str().unwrap_or_default();
    if !type_line.contains("Basic") || !type_line.contains("Land") {
        return None;
    }
    Some(["Plains", "Island", "Swamp", "Mountain", "Forest"].into_iter().find(|land| type_line.contains(land)).map_or("wastes", |land| match land {
        "Plains" => "plains",
        "Island" => "island",
        "Swamp" => "swamp",
        "Mountain" => "mountain",
        _ => "forest",
    }))
}

/// Look a card up: Scryfall's JSON with its layout settled, the name of the
/// face wanted, and what goes with its set.
#[tauri::command(async)]
fn card(shared: State<Shared>, name: String, set: Option<String>, number: Option<String>) -> Answer<Value> {
    let mut client = shared.client.lock().unwrap();
    let info = CardInfo { name, set: set.unwrap_or_default(), number: number.unwrap_or_default(), ..CardInfo::default() };
    let (scryfall, face) = client.card_settled(&info).map_err(|e| e.to_string())?;
    let extras = set_extras(&mut client, scryfall["set"].as_str().unwrap_or_default(), scryfall["rarity"].as_str().unwrap_or_default(), basic_land_type(&scryfall));
    Ok(json!({ "scryfall": scryfall, "name": face, "extras": extras }))
}

/// The symbol and set size for a set and rarity typed into the card form.
#[tauri::command(async)]
fn set_symbol(shared: State<Shared>, set: String, rarity: String, type_line: String) -> Value {
    let mut client = shared.client.lock().unwrap();
    set_extras(&mut client, &set, &rarity, basic_land_type(&json!({ "type_line": type_line })))
}

/// The symbol browser's list: every symbol of the downloaded package with the sets that use it,
/// and when the package was downloaded (seconds since 1970), or none.
#[tauri::command(async)]
fn symbol_catalog(shared: State<Shared>) -> Value {
    let mut client = shared.client.lock().unwrap();
    let when = client.symbols_downloaded().and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok()).map(|d| d.as_secs());
    json!({ "downloaded": when, "symbols": client.symbol_list() })
}

/// The drawings of some symbols in a rarity letter, for the browser to show (text, not pixels).
#[tauri::command(async)]
fn symbol_svgs(shared: State<Shared>, symbols: Vec<String>, rarity: String) -> Vec<Option<String>> {
    shared.client.lock().unwrap().symbol_svgs(&symbols, &rarity)
}

/// Download the symbols package and the set data again.
#[tauri::command(async)]
fn download_symbols(shared: State<Shared>) -> Answer<()> {
    shared.client.lock().unwrap().refresh_symbols().map(|_| ()).map_err(|e| e.to_string())
}

/// Every set, newest first, for the set picker.
#[tauri::command(async)]
fn sets(shared: State<Shared>) -> Answer<Vec<cardsmith_scryfall::SetEntry>> {
    shared.client.lock().unwrap().sets().map_err(|e| e.to_string())
}

// ---- fills -------------------------------------------------------------------------

#[derive(Serialize)]
struct TierState {
    id: &'static str,
    ok: bool,
    /// Why it cannot run here, in words for the user.
    reason: Option<String>,
}

/// The fill tiers, best first, and whether each can run on this machine.
#[tauri::command(async)]
fn fill_tiers(shared: State<Shared>) -> Vec<TierState> {
    shared.tiers.available().into_iter().map(|(id, state)| TierState { id, ok: state.ok, reason: state.reason }).collect()
}

/// What the workbench reports about a card whose art needs filling around.
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct FillInfo {
    art_position: (f64, f64),
    art_scale: f64,
    canvas: (u32, u32),
    keep: [f64; 4],
}

#[derive(Deserialize)]
struct FillArgs {
    info: FillInfo,
    tier: String,
    seed: u64,
    prompt: Option<String>,
}

/// Fill around a card's art. The request's body is the art's file bytes, as the card holds it
/// (so a fill made after the art was upscaled or swapped uses that); what to do is in the
/// `x-args` header. Returns which tier made it, what was passed over and why, and a ticket to
/// fetch the picture with (`fill_image`), or no ticket when there was nothing to fill.
#[tauri::command(async)]
fn fill(shared: State<Shared>, request: tauri::ipc::Request) -> Answer<Value> {
    let started = std::time::Instant::now();
    let FillArgs { info, tier, seed, prompt } = serde_json::from_str(&header(&request, "x-args")?).map_err(|e| e.to_string())?;
    let tauri::ipc::InvokeBody::Raw(art) = request.body() else { return Err("There was no art to fill around.".into()) };
    let image = cardsmith_core::render::decode_image(art).ok_or("The art could not be read as a picture.")?;
    let art = cardsmith_fill::Placed { width: image.w as u32, height: image.h as u32, rgba: &image.data, x: info.art_position.0, y: info.art_position.1, scale: info.art_scale };
    // A quarter of the card's size is plenty for made-up background, and quick.
    let work_width = info.canvas.0 / 4;
    let request = cardsmith_fill::FillRequest { art, canvas: info.canvas, keep: info.keep, seed, prompt: prompt.as_deref().filter(|p| !p.trim().is_empty()) };
    let outcome = shared.tiers.fill(&tier, &request, work_width)?;
    let ticket = match outcome.filled {
        Some(filled) => {
            let png = cardsmith_core::render::encode_png(filled.width, filled.height, &filled.rgba).map_err(|e| e.to_string())?;
            let mut fills = shared.fills.lock().unwrap();
            fills.0 += 1;
            let ticket = fills.0;
            fills.1.insert(ticket, png);
            Some(ticket)
        }
        None => None,
    };
    Ok(json!({ "ticket": ticket, "provider": outcome.provider, "notices": outcome.notices, "ms": started.elapsed().as_millis() as u64, "workWidth": work_width }))
}

/// A header value sent percent-encoded.
fn header(request: &tauri::ipc::Request, name: &str) -> Answer<String> {
    let raw = request.headers().get(name).and_then(|v| v.to_str().ok()).ok_or(format!("The request is missing {name}."))?;
    let mut decoded = Vec::new();
    let mut bytes = raw.bytes();
    while let Some(b) = bytes.next() {
        if b == b'%' {
            let hex = [bytes.next().unwrap_or(b'0'), bytes.next().unwrap_or(b'0')];
            decoded.push(u8::from_str_radix(std::str::from_utf8(&hex).unwrap_or("00"), 16).unwrap_or(b'?'));
        } else {
            decoded.push(b);
        }
    }
    String::from_utf8(decoded).map_err(|_| format!("{name} is not readable text."))
}

#[derive(Deserialize)]
struct SelectionFill {
    /// The rectangle to paint over, in the picture's pixels: left, top, right, bottom.
    hole: [f64; 4],
    tier: String,
    seed: u64,
    prompt: Option<String>,
}

/// Paint over a rectangle of a picture from its surroundings. The picture's
/// file bytes are the request's body; what to do is in the `x-args` header.
/// Returns which tier did it, where the patch goes, and a ticket for the patch (`fill_image`).
#[tauri::command(async)]
fn fill_selection(shared: State<Shared>, request: tauri::ipc::Request) -> Answer<Value> {
    let started = std::time::Instant::now();
    let args: SelectionFill = serde_json::from_str(&header(&request, "x-args")?).map_err(|e| e.to_string())?;
    let tauri::ipc::InvokeBody::Raw(data) = request.body() else { return Err("There was no picture to fill.".into()) };
    let image = cardsmith_core::render::decode_image(data).ok_or("The layer's picture could not be read.")?;
    let cut = cardsmith_fill::cut_out(image.w as u32, image.h as u32, &image.data, args.hole).ok_or("Select part of the layer's picture, not all of it or none.")?;
    let outcome = shared.tiers.fill(&args.tier, &cut.request(args.seed, args.prompt.as_deref().filter(|p| !p.trim().is_empty())), cut.work_width())?;
    let filled = outcome.filled.ok_or("There was nothing around the selection to fill it from.")?;
    let patch = cut.patch(&filled);
    let png = cardsmith_core::render::encode_png(patch.width, patch.height, &patch.rgba).map_err(|e| e.to_string())?;
    let mut fills = shared.fills.lock().unwrap();
    fills.0 += 1;
    let ticket = fills.0;
    fills.1.insert(ticket, png);
    Ok(json!({ "ticket": ticket, "provider": outcome.provider, "notices": outcome.notices, "ms": started.elapsed().as_millis() as u64, "x": patch.x, "y": patch.y, "width": patch.width, "height": patch.height, "scale": patch.scale }))
}

#[derive(Serialize, Clone)]
struct UpscaleProgress {
    /// "downloading" (the model or ONNX Runtime, the first time) or "upscaling".
    phase: &'static str,
    done: u64,
    total: u64,
}

/// Which upscaling models are downloaded: { "fast": true, "best": false }.
#[tauri::command]
fn upscale_models(shared: State<Shared>) -> Value {
    let mut have = serde_json::Map::new();
    for m in &cardsmith_fill::upscale::MODELS {
        have.insert(m.id.into(), json!(cardsmith_fill::upscale::upscaler(&shared.cache, m).unavailable().is_none()));
    }
    Value::Object(have)
}

/// Upscale a picture four times with a Real-ESRGAN model ("fast" or "best"), downloading the
/// model and ONNX Runtime first if they are not there. The request's body is the picture's file
/// bytes; the model is in the `x-model` header. Progress comes as `upscale-progress` events.
/// Returns the size and a ticket for the picture (`fill_image`).
#[tauri::command(async)]
fn upscale(app: AppHandle, shared: State<Shared>, request: tauri::ipc::Request) -> Answer<Value> {
    use cardsmith_fill::upscale::{model, model_folder, upscaler};
    let started = std::time::Instant::now();
    let id = header(&request, "x-model")?;
    let m = model(&id).ok_or_else(|| format!("There is no upscaling model called \"{id}\"."))?;
    let tauri::ipc::InvokeBody::Raw(data) = request.body() else { return Err("There was no picture to upscale.".into()) };
    let image = cardsmith_core::render::decode_image(data).ok_or("The layer's picture could not be read.")?;
    shared.stop_upscale.store(false, Ordering::SeqCst);
    let mut ready = upscaler(&shared.cache, m);
    if ready.unavailable().is_some() {
        // The first time: the model and ONNX Runtime, into the cache the command line uses too.
        let _ = app.emit("upscale-progress", UpscaleProgress { phase: "downloading", done: 0, total: m.zip_bytes });
        let mut client = Client::new(&shared.cache);
        client.zipped_model(m.url, m.zip_bytes, &model_folder(m), &[m.onnx, m.data]).map_err(|e| e.to_string())?;
        let (platform, machine) = cardsmith_fill::tiers::runtime_build();
        client.onnx_runtime(cardsmith_fill::tiers::RUNTIME_FILE, platform, machine).map_err(|e| e.to_string())?;
        ready = upscaler(&shared.cache, m);
        if let Some(why) = ready.unavailable() {
            return Err(format!("{} cannot run: {why}", m.name));
        }
    }
    let mut kept = shared.upscaler.lock().unwrap();
    if kept.as_ref().is_none_or(|(have, _)| have != &id) {
        *kept = Some((id.clone(), ready));
    }
    let (_, upscaler) = kept.as_mut().expect("just set");
    let (w, h, rgba) = upscaler.upscale(image.w as u32, image.h as u32, &image.data, &mut |done, total| {
        let _ = app.emit("upscale-progress", UpscaleProgress { phase: "upscaling", done: done as u64, total: total as u64 });
        !shared.stop_upscale.load(Ordering::SeqCst)
    })?;
    let png = cardsmith_core::render::encode_png(w, h, &rgba).map_err(|e| e.to_string())?;
    let mut fills = shared.fills.lock().unwrap();
    fills.0 += 1;
    let ticket = fills.0;
    fills.1.insert(ticket, png);
    Ok(json!({ "ticket": ticket, "width": w, "height": h, "model": m.name, "ms": started.elapsed().as_millis() as u64 }))
}

#[derive(Serialize, Clone)]
struct ModelProgress {
    /// "model" (the LaMa model) or "runtime" (ONNX Runtime, which runs it).
    part: &'static str,
    done: u64,
    total: Option<u64>,
}

/// Download what the LaMa fill tier needs, the model (208 MB) and ONNX Runtime (about 30 MB),
/// into the cache the command line uses too, unless they are there. Progress comes as
/// `model-download` events; `cancel_model_download` stops it, keeping nothing half done.
#[tauri::command(async)]
fn install_lama(app: AppHandle, shared: State<Shared>) -> Answer<()> {
    use cardsmith_fill::lama::{MODEL_BYTES, MODEL_FILE, MODEL_URL};
    shared.stop_model.store(false, Ordering::SeqCst);
    // A client of its own, so card lookups do not wait for a download of minutes.
    let mut client = Client::new(&shared.cache);
    let mut last = 0u64;
    client
        .fetch_file_progress(MODEL_URL, "models", MODEL_FILE, Some(MODEL_BYTES), &mut |done, total| {
            // Every 2 MB or so is plenty for a progress bar.
            if done < last || done - last >= 2 << 20 || Some(done) == total {
                last = done;
                let _ = app.emit("model-download", ModelProgress { part: "model", done, total });
            }
            !shared.stop_model.load(Ordering::SeqCst)
        })
        .map_err(|e| if shared.stop_model.load(Ordering::SeqCst) { "Stopped.".to_string() } else { e.to_string() })?;
    let _ = app.emit("model-download", ModelProgress { part: "runtime", done: 0, total: None });
    let (platform, machine) = cardsmith_fill::tiers::runtime_build();
    client.onnx_runtime(cardsmith_fill::tiers::RUNTIME_FILE, platform, machine).map_err(|e| e.to_string())?;
    Ok(())
}

/// Stop the LaMa model's download.
#[tauri::command]
fn cancel_model_download(shared: State<Shared>) {
    shared.stop_model.store(true, Ordering::SeqCst);
}

/// Stop the upscale under way.
#[tauri::command]
fn cancel_upscale(shared: State<Shared>) {
    shared.stop_upscale.store(true, Ordering::SeqCst);
}

#[derive(Deserialize)]
struct HealArgs {
    /// Where the brushed mask's top-left corner lies, in the picture's pixels, and its size.
    at: (i64, i64),
    size: (u32, u32),
    tier: String,
    seed: u64,
}

/// Spot healing: fill a brushed shape of a picture from its surroundings. The request's body is
/// the picture's file bytes, after their length (4 bytes, little-endian), followed by the mask
/// (one byte a pixel, 0..255, row by row); what to do is in the `x-args` header. Returns, as
/// `fill_selection` does, which tier did it, where the patch goes and a ticket for the patch,
/// which is clear outside the shape.
#[tauri::command(async)]
fn heal_spot(shared: State<Shared>, request: tauri::ipc::Request) -> Answer<Value> {
    let started = std::time::Instant::now();
    let args: HealArgs = serde_json::from_str(&header(&request, "x-args")?).map_err(|e| e.to_string())?;
    let tauri::ipc::InvokeBody::Raw(data) = request.body() else { return Err("There was no picture to heal.".into()) };
    let length = data.get(..4).map(|b| u32::from_le_bytes([b[0], b[1], b[2], b[3]]) as usize).ok_or("The picture is missing.")?;
    let (picture, mask) = data.get(4..).filter(|rest| rest.len() >= length).map(|rest| rest.split_at(length)).ok_or("The picture is cut short.")?;
    let image = cardsmith_core::render::decode_image(picture).ok_or("The layer's picture could not be read.")?;
    let cut = cardsmith_fill::cut_out_shape(image.w as u32, image.h as u32, &image.data, args.at, args.size, mask).ok_or("Brush over part of the layer's picture to heal it.")?;
    let outcome = shared.tiers.fill(&args.tier, &cut.request(args.seed, None), cut.work_width())?;
    let filled = outcome.filled.ok_or("There was nothing around the spot to heal it from.")?;
    let patch = cut.patch(&filled);
    let png = cardsmith_core::render::encode_png(patch.width, patch.height, &patch.rgba).map_err(|e| e.to_string())?;
    let mut fills = shared.fills.lock().unwrap();
    fills.0 += 1;
    let ticket = fills.0;
    fills.1.insert(ticket, png);
    Ok(json!({ "ticket": ticket, "provider": outcome.provider, "notices": outcome.notices, "ms": started.elapsed().as_millis() as u64, "x": patch.x, "y": patch.y, "width": patch.width, "height": patch.height, "scale": patch.scale }))
}

/// The picture of a finished fill (PNG). A ticket is good once.
#[tauri::command]
fn fill_image(shared: State<Shared>, ticket: u64) -> Answer<Response> {
    shared.fills.lock().unwrap().1.remove(&ticket).map(Response::new).ok_or_else(|| "That fill has already been fetched.".to_string())
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .setup(|app| {
            let settings_file = app.path().app_config_dir()?.join("settings.json");
            let library_default = app.path().app_data_dir()?.join("templates");
            let fonts_own = app.path().app_data_dir()?.join("fonts");
            let mut settings: Settings = std::fs::read_to_string(&settings_file).ok().and_then(|text| serde_json::from_str(&text).ok()).unwrap_or_default();
            // For trying the app out against a set of fixtures without touching saved settings.
            if let Some(dir) = std::env::var_os("CARDSMITH_TEMPLATES") {
                settings.templates_folder = dir.to_string_lossy().into_owned();
            }
            if let Some(dir) = std::env::var_os("CARDSMITH_FONTS") {
                settings.fonts_dir = dir.to_string_lossy().into_owned();
            }
            let cache = std::env::var_os("CARDSMITH_CACHE").map(PathBuf::from).unwrap_or_else(cache_dir);
            // Proxyshop's fonts, fetched in the background where missing; the window is told when some
            // arrive. Any failure (no network, the repository gone) is silent: the app runs without
            // them, and Settings can add fonts by hand. Not done for checks run against fixture fonts.
            if std::env::var_os("CARDSMITH_FONTS").is_none() {
                let (handle, dir, cache) = (app.handle().clone(), fonts_own.clone(), cache.clone());
                std::thread::spawn(move || {
                    let fetched = Client::new(&cache).fetch_fonts(&dir);
                    if !fetched.got.is_empty() {
                        let _ = handle.emit("fonts-changed", fetched.got.len());
                    }
                });
            }
            app.manage(Shared { library_default, fonts_own, settings_file, settings: Mutex::new(settings), client: Mutex::new(Client::new(&cache)), tiers: Tiers::new(&cache), cache, fills: Mutex::new((0, HashMap::new())), stop_download: AtomicBool::new(false), upscaler: Mutex::new(None), stop_upscale: AtomicBool::new(false), stop_model: AtomicBool::new(false) });
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![settings, save_settings, templates, template, template_asset, psd_part, file_size, import_begin, import_write, import_finish, import_abort, show_templates, template_catalog, download_template, cancel_download, discard_download, template_looks, art_name, pictures_in, free_path, fonts, font, download_fonts, install_fonts, show_fonts, show_folder, art_file, document_file, write_file, autocomplete, printings, card, set_symbol, sets, symbol_catalog, symbol_svgs, download_symbols, fill_tiers, fill, fill_selection, heal_spot, upscale_models, upscale, cancel_upscale, install_lama, cancel_model_download, fill_image])
        .run(tauri::generate_context!())
        .expect("error while running Cardsmith");
}
