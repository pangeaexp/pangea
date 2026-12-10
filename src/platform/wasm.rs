use anyhow::{Result, anyhow};

use crate::{conf::Conf, saveload::SavedTime};

pub const SAVE_DIRS_LIMIT: bool = true;

pub fn supports_savefiles() -> bool {
    !kunobi::without_savefiles()
}

#[cfg(feature = "asset_tar")]
pub fn addon_directory() -> Vec<std::path::PathBuf> {
    Vec::new()
}

/// Bridge with the Kunobi page. The page defines `globalThis.pangeaKunobi`; without it
/// (a plain web page), the game falls back to `localStorage` and the browser window.
///
/// JS contract, all functions synchronous:
/// - `leer(clave) -> string | null`, `escribir(clave, valor)`, `borrar(clave)`,
///   `claves() -> string[]`: key-value storage (Kunobi keeps it in a LiveStore).
/// - `sinGuardados: true` (optional): demo without saved games or save/load UI.
/// - `urlRecursos() -> string | null`: URL of `assets.tar.gz` inside the Space.
/// - `estado() -> 0 | 1 | 2`: 0 running, 1 paused (page hidden), 2 stop the game.
/// - `salir()`: the player chose Exit.
mod kunobi {
    use wasm_bindgen::prelude::*;

    #[wasm_bindgen]
    extern "C" {
        #[wasm_bindgen(js_namespace = pangeaKunobi, js_name = leer, catch)]
        fn js_leer(clave: &str) -> Result<Option<String>, JsValue>;
        #[wasm_bindgen(js_namespace = pangeaKunobi, js_name = escribir, catch)]
        fn js_escribir(clave: &str, valor: &str) -> Result<(), JsValue>;
        #[wasm_bindgen(js_namespace = pangeaKunobi, js_name = borrar, catch)]
        fn js_borrar(clave: &str) -> Result<(), JsValue>;
        #[wasm_bindgen(js_namespace = pangeaKunobi, js_name = claves, catch)]
        fn js_claves() -> Result<js_sys::Array, JsValue>;
        #[wasm_bindgen(js_namespace = pangeaKunobi, js_name = urlRecursos, catch)]
        fn js_url_recursos() -> Result<Option<String>, JsValue>;
        #[wasm_bindgen(js_namespace = pangeaKunobi, js_name = estado, catch)]
        fn js_estado() -> Result<u32, JsValue>;
        #[wasm_bindgen(js_namespace = pangeaKunobi, js_name = salir, catch)]
        fn js_salir() -> Result<(), JsValue>;
    }

    pub fn available() -> bool {
        js_sys::Reflect::get(&js_sys::global(), &JsValue::from_str("pangeaKunobi"))
            .map(|v| v.is_object())
            .unwrap_or(false)
    }

    pub fn without_savefiles() -> bool {
        js_sys::Reflect::get(&js_sys::global(), &JsValue::from_str("pangeaKunobi"))
            .ok()
            .filter(JsValue::is_object)
            .and_then(|bridge| {
                js_sys::Reflect::get(&bridge, &JsValue::from_str("sinGuardados")).ok()
            })
            .and_then(|flag| flag.as_bool())
            == Some(true)
    }

    fn err(context: &str) -> impl FnOnce(JsValue) -> anyhow::Error + '_ {
        move |e| anyhow::anyhow!("pangeaKunobi.{} failed: {:?}", context, e)
    }

    pub fn get(key: &str) -> anyhow::Result<Option<String>> {
        js_leer(key).map_err(err("leer"))
    }

    pub fn set(key: &str, value: &str) -> anyhow::Result<()> {
        js_escribir(key, value).map_err(err("escribir"))
    }

    pub fn remove(key: &str) -> anyhow::Result<()> {
        js_borrar(key).map_err(err("borrar"))
    }

    pub fn keys() -> anyhow::Result<Vec<String>> {
        let array = js_claves().map_err(err("claves"))?;
        Ok(array.iter().filter_map(|v| v.as_string()).collect())
    }

    pub fn asset_url() -> Option<String> {
        if !available() {
            return None;
        }
        js_url_recursos().ok().flatten()
    }

    pub fn state() -> Option<u32> {
        if !available() {
            return None;
        }
        js_estado().ok()
    }

    pub fn exit() {
        if let Err(e) = js_salir() {
            log::warn!("pangeaKunobi.salir failed: {:?}", e);
        }
    }
}

/// Key-value storage: the Kunobi bridge when present, otherwise `localStorage`.
enum Storage {
    Kunobi,
    Local(web_sys::Storage),
}

impl Storage {
    fn get() -> Result<Self> {
        if kunobi::available() {
            Ok(Storage::Kunobi)
        } else {
            Ok(Storage::Local(get_web_storage()?))
        }
    }

    fn get_item(&self, key: &str) -> Result<Option<String>> {
        match self {
            Storage::Kunobi => kunobi::get(key),
            Storage::Local(s) => s.get_item(key).map_err(|e| anyhow!("getItem failed: {:?}", e)),
        }
    }

    fn set_item(&self, key: &str, value: &str) -> Result<()> {
        match self {
            Storage::Kunobi => kunobi::set(key, value),
            Storage::Local(s) => s
                .set_item(key, value)
                .map_err(|e| anyhow!("setItem failed: {:?}", e)),
        }
    }

    fn remove_item(&self, key: &str) -> Result<()> {
        match self {
            Storage::Kunobi => kunobi::remove(key),
            Storage::Local(s) => s
                .remove_item(key)
                .map_err(|e| anyhow!("removeItem failed: {:?}", e)),
        }
    }

    fn keys(&self) -> Result<Vec<String>> {
        match self {
            Storage::Kunobi => kunobi::keys(),
            Storage::Local(s) => {
                let len = s.length().map_err(|e| anyhow!("length failed: {:?}", e))?;
                let mut keys = Vec::new();
                for i in 0..len {
                    if let Some(key) = s.key(i).map_err(|e| anyhow!("key failed: {:?}", e))? {
                        keys.push(key);
                    }
                }
                Ok(keys)
            }
        }
    }
}

/// URL of the asset archive given by the Kunobi page. `bevy_asset_tar` picks the archive
/// format from the end of the path, so a URL without a known extension gets a fragment
/// (ignored by `fetch`) naming it.
#[cfg(feature = "asset_tar")]
pub fn asset_archive_path() -> std::path::PathBuf {
    match kunobi::asset_url() {
        Some(url) if url.ends_with(".tar") || url.ends_with(".tar.gz") => url.into(),
        Some(url) => format!("{}#assets.tar.gz", url).into(),
        None => "assets.tar".into(),
    }
}

pub fn read_data_file(file_name: &str) -> Result<String> {
    Storage::get()?
        .get_item(file_name)?
        .ok_or_else(|| anyhow!("getItem failed"))
}

pub fn write_data_file(file_name: &str, content: &str) -> Result<()> {
    Storage::get()?.set_item(file_name, content)
}

pub fn write_savefile(dir_name: &str, file_name: &str, data: &[u8]) -> Result<()> {
    use std::io::Write;

    let base64_encoder =
        base64::write::EncoderStringWriter::new(&base64::engine::general_purpose::STANDARD);
    let mut encoder = flate2::write::GzEncoder::new(base64_encoder, flate2::Compression::best());
    encoder.write_all(data)?;

    let s = encoder.finish()?.into_inner();

    log::info!("save {} bytes to web storage", s.len());

    Storage::get()?.set_item(&format!("saves/{}/{}", dir_name, file_name), &s)
}

pub fn read_savefile(dir_name: &str, file_name: &str) -> Result<impl std::io::Read> {
    use std::io::{Cursor, Read};

    let s = Storage::get()?
        .get_item(&format!("saves/{}/{}", dir_name, file_name))?
        .ok_or_else(|| anyhow!("getItem failed"))?;
    let mut s = Cursor::new(s);
    let base64_decoder =
        base64::read::DecoderReader::new(&mut s, &base64::engine::general_purpose::STANDARD);
    let mut decoder = flate2::read::GzDecoder::new(base64_decoder);

    let mut data = Vec::new();
    decoder.read_to_end(&mut data)?;
    Ok(std::io::Cursor::new(data))
}

pub fn delete_savefile(dir_name: &str, file_name: &str) -> Result<()> {
    Storage::get()?.remove_item(&format!("saves/{}/{}", dir_name, file_name))
}

pub fn delete_save_sub_dir(dir_name: &str) -> Result<()> {
    let storage = Storage::get()?;
    let dir_path = format!("saves/{}/", dir_name);
    for key in storage.keys()? {
        if key.starts_with(&dir_path) {
            storage.remove_item(&key)?;
        }
    }
    Ok(())
}

pub fn save_sub_dirs() -> Result<Vec<(SavedTime, String)>> {
    let mut sub_dirs = std::collections::BTreeSet::new();

    for key in Storage::get()?.keys()? {
        if let Some(s) = key.strip_prefix("saves/")
            && let Some((sub_dir_name, _)) = s.split_once('/')
        {
            sub_dirs.insert(sub_dir_name.to_string());
        }
    }

    // Use SavedTime::now for dir modified time because the number of sub dirs is limited to one in wasm
    Ok(sub_dirs
        .into_iter()
        .map(|sub_dir_name| (SavedTime::now(), sub_dir_name))
        .collect())
}

pub fn save_sub_dir_files(dir_name: &str) -> Result<Vec<String>> {
    let dir_path = format!("saves/{}/", dir_name);
    Ok(Storage::get()?
        .keys()?
        .into_iter()
        .filter_map(|key| key.strip_prefix(&dir_path).map(|f| f.to_owned()))
        .collect())
}

fn get_web_storage() -> Result<web_sys::Storage> {
    let window = web_sys::window().ok_or_else(|| anyhow!("cannot get Window"))?;
    let storage = window
        .local_storage()
        .map_err(|e| anyhow!("cannot get local_storage {:?}", e))?
        .ok_or_else(|| anyhow!("cannot get local_storage"))?;
    Ok(storage)
}

pub fn modify_conf(mut conf: Conf) -> Conf {
    conf.autosave_max_files = 1;
    // In Kunobi each save gets its own LiveStore slot (three in `kunobi/Pangea.jsx`): one autosave
    // and the last two manual saves.
    conf.manual_max_files = if kunobi::available() { 2 } else { 1 };
    conf
}

pub fn init_rayon(_num_threads: usize) {}

pub fn window_open() {
    set_element_display("game-screen", "block");
    set_element_display("start-screen", "none");
}

/// Returns whether the app should exit. In Kunobi it must not: Bevy cannot start again in the
/// same page, so the page only pauses the game and shows it again with "Continuar".
pub fn window_close() -> bool {
    if kunobi::available() {
        kunobi::exit();
        return false;
    }
    if let Some(location) = web_sys::window()
        .and_then(|window| window.document())
        .and_then(|document| document.location())
    {
        let _ = location.reload();
    }
    true
}

fn set_element_display(id: &str, value: &str) {
    use wasm_bindgen::JsCast;
    let Some(document) = web_sys::window().and_then(|window| window.document()) else {
        return;
    };
    let Some(element) = document.get_element_by_id(id) else {
        return;
    };
    let Some(element) = element.dyn_ref::<web_sys::HtmlElement>() else {
        return;
    };
    if let Err(e) = element.style().set_property("display", value) {
        log::warn!("{:?}", e);
    }
}

/// The canvas follows the size of its parent element (`fit_canvas_to_parent`), so the page
/// decides the size: the whole window in a plain page, the game panel in Kunobi.
pub fn window_resize() {}

/// Pauses or stops the game when the Kunobi page asks for it.
pub fn kunobi_control(
    mut winit_settings: bevy::prelude::ResMut<bevy::winit::WinitSettings>,
    mut ew_exit: bevy::prelude::EventWriter<bevy::app::AppExit>,
    mut paused: bevy::prelude::Local<bool>,
) {
    use bevy::winit::{UpdateMode, WinitSettings};

    let Some(state) = kunobi::state() else {
        return;
    };
    match state {
        2 => {
            ew_exit.send(bevy::app::AppExit::Success);
        }
        1 if !*paused => {
            let mode = UpdateMode::reactive_low_power(std::time::Duration::from_secs(1));
            *winit_settings = WinitSettings {
                focused_mode: mode,
                unfocused_mode: mode,
            };
            *paused = true;
        }
        0 if *paused => {
            *winit_settings = WinitSettings::game();
            *paused = false;
        }
        _ => (),
    }
}

impl super::PreferredWindowResolution {
    pub fn get() -> Self {
        let Some(w) = web_sys::window() else {
            return Self::default();
        };
        let Some(width) = w.inner_width().ok().and_then(|width| width.as_f64()) else {
            return Self::default();
        };
        let Some(height) = w.inner_height().ok().and_then(|height| height.as_f64()) else {
            return Self::default();
        };
        Self::Size(width as u32, height as u32)
    }
}

pub fn init_log_file(_path: std::path::PathBuf) {}

pub fn log_plugin_custom_layer(_app: &mut bevy::prelude::App) -> Option<bevy::log::BoxedLayer> {
    None
}
