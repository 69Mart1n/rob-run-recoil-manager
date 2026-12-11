use crate::{
    control::{Control, Status},
    domain::{Outcome, Profile, Settings, Transfer},
    lua::{self, Options},
    movement,
    storage::{Database, Snapshot},
};
use serde::Serialize;
use std::{fs::File, io::Read, path::Path, sync::Arc};
use tauri::{AppHandle, Manager, State};
use tauri_plugin_dialog::DialogExt;

#[tauri::command]
fn snapshot(db: State<'_, Arc<Database>>) -> Outcome<Snapshot> {
    db.snapshot()
}

#[tauri::command]
fn save_profile(
    db: State<'_, Arc<Database>>,
    control: State<'_, Control>,
    profile: Profile,
) -> Outcome<Profile> {
    let saved = db.save(profile)?;
    control.stop(Some(saved.id))?;
    Ok(saved)
}

#[tauri::command]
fn remove_profile(
    db: State<'_, Arc<Database>>,
    control: State<'_, Control>,
    id: i64,
) -> Outcome<()> {
    control.stop(Some(id))?;
    db.delete(id)
}

#[tauri::command]
fn save_settings(
    db: State<'_, Arc<Database>>,
    control: State<'_, Control>,
    settings: Settings,
) -> Outcome<Settings> {
    let previous = db.settings()?;
    let saved = db.save_settings(settings)?;
    if !previous.same_device(&saved) {
        control.stop(None)?;
    }
    Ok(saved)
}

#[derive(Serialize)]
struct Activation {
    status: Status,
    profile: Profile,
}

#[tauri::command]
fn activate_mouse(
    db: State<'_, Arc<Database>>,
    control: State<'_, Control>,
    profile: Profile,
) -> Outcome<Activation> {
    let plan = movement::for_activation(&profile, &db.settings()?)?;
    let profile = db.save(profile)?;
    let status = control.activate(profile.clone(), plan)?;
    Ok(Activation { status, profile })
}

#[tauri::command]
fn preview_mouse(
    db: State<'_, Arc<Database>>,
    profile: Profile,
) -> Outcome<movement::ActivationPlan> {
    movement::for_activation(&profile, &db.settings()?)
}

#[tauri::command]
fn mouse_status(control: State<'_, Control>) -> Outcome<Option<Status>> {
    control.status()
}

#[tauri::command]
fn toggle_mouse(control: State<'_, Control>) -> Outcome<()> {
    control.toggle_in_manager()
}

#[tauri::command]
fn stop_mouse(control: State<'_, Control>) -> Outcome<()> {
    control.stop(None)
}

#[tauri::command]
fn preview_lua(
    db: State<'_, Arc<Database>>,
    profile: Profile,
    options: Options,
) -> Outcome<String> {
    lua::generate(&profile, &db.settings()?, &options)
}

const MAX_IMPORT: u64 = 128 * 1024;

#[tauri::command]
async fn import_profile(app: AppHandle, db: State<'_, Arc<Database>>) -> Outcome<Option<Profile>> {
    let db = db.inner().clone();
    worker(move || {
        let Some(file) = file_dialog(&app)
            .set_title("Importar perfil")
            .add_filter("Perfil de ROB RUN", &["json"])
            .blocking_pick_file()
        else {
            return Ok(None);
        };
        let path = file
            .into_path()
            .map_err(|error| format!("Archivo no disponible. {error}"))?;
        let mut bytes = Vec::new();
        File::open(path)
            .and_then(|file| file.take(MAX_IMPORT + 1).read_to_end(&mut bytes))
            .map_err(|err| format!("No se pudo leer el archivo. {err}"))?;
        if bytes.len() as u64 > MAX_IMPORT {
            return Err("El archivo supera el tamaño máximo de un perfil (128 KiB).".into());
        }
        let input = bytes.strip_prefix(&[0xef, 0xbb, 0xbf]).unwrap_or(&bytes);
        let transfer = serde_json::from_slice(input)
            .map_err(|err| format!("El archivo JSON no tiene el formato de un perfil. {err}"))?;
        db.import(transfer).map(Some)
    })
    .await
}

#[tauri::command]
async fn export_profile(app: AppHandle, profile: Profile) -> Outcome<bool> {
    profile.check()?;
    let stem = profile.variant.replace(':', "-");
    let data = serde_json::to_string_pretty(&Transfer {
        version: 1,
        profile: Profile { id: 0, ..profile },
    })
    .map_err(|err| format!("No se pudo crear el JSON. {err}"))?;
    save_file(
        app,
        "Exportar perfil",
        "Perfil de ROB RUN",
        format!("{stem}.json"),
        "json",
        data,
    )
    .await
}

#[tauri::command]
async fn export_lua(
    app: AppHandle,
    db: State<'_, Arc<Database>>,
    profile: Profile,
    options: Options,
) -> Outcome<bool> {
    let data = lua::generate(&profile, &db.settings()?, &options)?;
    let stem = profile.variant.replace(':', "-");
    save_file(
        app,
        "Exportar script Lua",
        "Script de G HUB",
        format!("{stem}.lua"),
        "lua",
        data,
    )
    .await
}

async fn save_file(
    app: AppHandle,
    title: &'static str,
    filter: &'static str,
    name: String,
    extension: &'static str,
    data: String,
) -> Outcome<bool> {
    worker(move || {
        let Some(file) = file_dialog(&app)
            .set_title(title)
            .set_file_name(name)
            .add_filter(filter, &[extension])
            .blocking_save_file()
        else {
            return Ok(false);
        };
        let path = file
            .into_path()
            .map_err(|err| format!("Destino no disponible. {err}"))?;
        if !path
            .extension()
            .is_some_and(|value| value.eq_ignore_ascii_case(extension))
        {
            return Err(format!(
                "Elegí un nombre de archivo que termine en .{extension}."
            ));
        }
        write_file(&path, &data)?;
        Ok(true)
    })
    .await
}

fn file_dialog(app: &AppHandle) -> tauri_plugin_dialog::FileDialogBuilder<tauri::Wry> {
    let dialog = app.dialog().file();
    match app.get_webview_window("main") {
        Some(window) => dialog.set_parent(&window),
        None => dialog,
    }
}

fn write_file(path: &Path, data: &str) -> Outcome<()> {
    std::fs::write(path, data).map_err(|err| format!("No se pudo escribir el archivo. {err}"))
}

async fn worker<T: Send + 'static>(
    job: impl FnOnce() -> Outcome<T> + Send + 'static,
) -> Outcome<T> {
    tauri::async_runtime::spawn_blocking(job)
        .await
        .map_err(|err| format!("La operación se interrumpió. {err}"))?
}

#[cfg(windows)]
fn set_taskbar_icon(window: &tauri::WebviewWindow) {
    use windows_sys::Win32::{
        System::LibraryLoader::GetModuleHandleW,
        UI::WindowsAndMessaging::{LoadIconW, SendMessageW, ICON_BIG, WM_SETICON},
    };

    let Ok(hwnd) = window.hwnd() else {
        return;
    };

    // Tauri embeds the application icon as resource 32512. Windows owns the shared handle.
    const APP_ICON_RESOURCE: u16 = 32512;
    unsafe {
        let module = GetModuleHandleW(std::ptr::null());
        if !module.is_null() {
            let icon = LoadIconW(module, APP_ICON_RESOURCE as usize as *const u16);
            if !icon.is_null() {
                SendMessageW(hwnd.0, WM_SETICON, ICON_BIG as usize, icon as isize);
            }
        }
    }
}

pub fn run() {
    tauri::Builder::default()
        .manage(Control::default())
        .plugin(tauri_plugin_dialog::init())
        .setup(|app| {
            let path = app.path().app_local_data_dir()?;
            std::fs::create_dir_all(&path)?;
            app.manage(Arc::new(
                Database::open(&path.join("perfiles.sqlite3")).map_err(std::io::Error::other)?,
            ));
            if let Some(window) = app.get_webview_window("main") {
                #[cfg(windows)]
                set_taskbar_icon(&window);
                window.show()?;
            }
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            snapshot,
            save_profile,
            remove_profile,
            save_settings,
            activate_mouse,
            preview_mouse,
            mouse_status,
            toggle_mouse,
            stop_mouse,
            preview_lua,
            import_profile,
            export_profile,
            export_lua
        ])
        .run(tauri::generate_context!())
        .expect("No se pudo iniciar SixNine NoReoil");
}
