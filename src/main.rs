#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
#![allow(dead_code)]
mod backup;
mod deadband;
mod hid;
mod kbd;
mod keynames;
mod lighting;
mod other;
mod polling;
mod protocol;
mod remap;
mod socd;

use lighting::Target;
use serde_json::{json, Value};
use std::sync::Mutex;

/// Un seul accès au clavier à la fois.
static HID: Mutex<()> = Mutex::new(());
type R = Result<Value, String>;

fn lock() -> std::sync::MutexGuard<'static, ()> {
    HID.lock().unwrap_or_else(|e| e.into_inner())
}

#[tauri::command(async)]
fn layout() -> Value {
    json!(kbd::ROWS.iter().map(|r| r.iter().map(|k|
        json!({"id": format!("{}-{}", k.l, k.c), "w": k.w, "n": k.name})).collect::<Vec<_>>()
    ).collect::<Vec<_>>())
}

#[tauri::command(async)]
fn read_keys() -> R {
    let _g = lock();
    let s = protocol::read_all()?;
    let keys: serde_json::Map<String, Value> = s.keys.iter()
        .map(|((l, c), k)| (format!("{l}-{c}"), json!([k.mode, k.v[0], k.v[1], k.v[2], k.v[3]]))).collect();
    Ok(json!({"profile": s.profile, "keys": keys}))
}

#[tauri::command(async)]
fn switch_profile(target: u8) -> Result<u8, String> {
    let _g = lock();
    protocol::switch_profile(target)
}

#[tauri::command(async)]
fn light_get() -> R {
    let _g = lock();
    let (p, l) = lighting::read(Target::Keyboard)?;
    let effects: Vec<Value> = lighting::effects(Target::Keyboard).iter()
        .map(|e| json!([e.code, e.name, e.speed, lighting::directions(Target::Keyboard, e.code)])).collect();
    Ok(json!({"profile": p, "effect": l.effect(), "bright": l.brightness() + 1,
              "rgb": l.rgb(), "speed": l.speed() + 1, "dir": l.dir(), "effects": effects}))
}

#[tauri::command(async)]
fn light_set(profile: u8, effect: u8, bright: u8, rgb: [u8; 3], speed: u8, dir: Option<u8>) -> Result<String, String> {
    let _g = lock();
    let t = Target::Keyboard;
    let (_, cur) = lighting::read(t)?;
    let mut new = cur;
    if effect != cur.effect() {
        new = new.with_effect(t, effect);
    }
    new = new.with_levels(bright.saturating_sub(1), speed.saturating_sub(1)).with_color(rgb);
    if let Some(d) = dir {
        if lighting::directions(t, effect).iter().any(|x| x.0 == d) {
            new = new.with_dir(d);
        }
    }
    let saved = if profile == 1 { backup::auto_p1()? } else { String::new() };
    lighting::set(t, profile, cur, new)?;
    Ok(saved)
}

/// changes : (touche "l-c", réglage attendu, nouveau réglage) = [mode, v1, v2, v3, v4].
#[tauri::command(async)]
fn actuation_set(profile: u8, changes: Vec<(String, [u8; 5], [u8; 5])>) -> Result<String, String> {
    let _g = lock();
    let ks = |a: [u8; 5]| protocol::KeySetting { mode: a[0], v: [a[1], a[2], a[3], a[4]] };
    let mut list = Vec::new();
    for (id, old, new) in changes {
        let (l, c) = id.split_once('-').ok_or("Touche inconnue")?;
        let key = (l.parse().map_err(|_| "Touche inconnue")?, c.parse().map_err(|_| "Touche inconnue")?);
        list.push((key, ks(old), ks(new)));
    }
    let saved = if profile == 1 { backup::auto_p1()? } else { String::new() };
    protocol::set_keys(profile, &list)?;
    Ok(saved)
}

fn key(id: &str) -> Result<(u8, u8), String> {
    let (l, c) = id.split_once('-').ok_or("Touche inconnue")?;
    Ok((l.parse().map_err(|_| "Touche inconnue")?, c.parse().map_err(|_| "Touche inconnue")?))
}

fn all_keys() -> impl Iterator<Item = (String, usize, usize)> {
    kbd::ROWS.iter().flat_map(|r| r.iter()).map(|k| (format!("{}-{}", k.l, k.c), k.l as usize, k.c as usize))
}

#[tauri::command(async)]
fn remap_get() -> R {
    let _g = lock();
    let (p, blk) = remap::export()?;
    let map: serde_json::Map<String, Value> = all_keys()
        .map(|(id, l, c)| (id, json!(blk[remap::offset(l, c) + 1]))).collect();
    // Les 4 octets de chaque touche (type, code, 2 autres), pour diagnostiquer les fonctions inconnues.
    let raw: serde_json::Map<String, Value> = all_keys()
        .map(|(id, l, c)| { let o = remap::offset(l, c); (id, json!(blk[o..o + 4])) }).collect();
    Ok(json!({"profile": p, "map": map, "raw": raw, "targets": keynames::all()}))
}

#[tauri::command(async)]
fn remap_set(profile: u8, ids: Vec<String>, code: u8) -> Result<(), String> {
    let _g = lock();
    if remap::export()?.0 != profile {
        return Err("Le profil a changé : relis la page.".into());
    }
    if profile == 1 {
        backup::auto_p1()?;
    }
    for id in ids {
        let (l, c) = key(&id)?;
        if (l, c) == (5, 12) {
            return Err("La touche Fn ne se remappe pas.".into());
        }
        remap::set_key(l as usize, c as usize, code, profile == 1)?;
    }
    Ok(())
}

#[tauri::command(async)]
fn band_get() -> R {
    let _g = lock();
    let (p, blk) = deadband::export()?;
    let map: serde_json::Map<String, Value> = all_keys()
        .map(|(id, l, c)| { let o = deadband::offset(l, c); (id, json!([blk[o], blk[o + 1]])) }).collect();
    Ok(json!({"profile": p, "map": map}))
}

#[tauri::command(async)]
fn band_set(profile: u8, changes: Vec<(String, (u8, u8), (u8, u8))>) -> Result<(), String> {
    let _g = lock();
    let mut list: Vec<deadband::Change> = Vec::new();
    for (id, old, new) in changes {
        list.push((key(&id)?, old, new));
    }
    if profile == 1 {
        backup::auto_p1()?;
    }
    deadband::set_keys(profile, &list, profile == 1)
}

#[tauri::command(async)]
fn poll_get() -> Result<Option<u16>, String> {
    let _g = lock();
    Ok(polling::code_to_hz(polling::read_rate()?))
}

#[tauri::command(async)]
fn poll_set(hz: u16) -> Result<(), String> {
    let _g = lock();
    let code = polling::RATES.iter().find(|r| r.0 == hz).ok_or("Valeur refusée")?.1;
    polling::change(code, &|_| {}).map(|_| ())
}

#[tauri::command(async)]
fn socd_get() -> R {
    let _g = lock();
    let (p, c) = socd::read()?;
    let pairs: Vec<[u8; 3]> = c.entries.iter().map(|e| [e.model, e.k1, e.k2]).collect();
    Ok(json!({"profile": p, "on": c.switch, "pairs": pairs, "targets": keynames::all()}))
}

#[tauri::command(async)]
fn socd_set(profile: u8, on: bool, pairs: Vec<[u8; 3]>) -> Result<(), String> {
    let _g = lock();
    let (_, cur) = socd::read()?;
    let mut new = cur.clone();
    new.switch = on;
    new.entries = pairs.iter().map(|p| socd::Entry { model: p[0], k1: p[1], k2: p[2] }).collect();
    if profile == 1 {
        backup::auto_p1()?;
    }
    socd::set(profile, &cur, &new)
}

/// Accueil : appareils branchés (lecture des noms USB uniquement).
#[tauri::command(async)]
fn devices() -> R {
    let api = hidapi::HidApi::new().map_err(|e| e.to_string())?;
    let mut names = std::collections::BTreeSet::new();
    let (mut keyboard, mut mouse) = (false, false);
    for d in api.device_list() {
        keyboard |= d.vendor_id() == protocol::VID && d.product_id() == protocol::PID;
        let name = format!("{} {}", d.manufacturer_string().unwrap_or(""), d.product_string().unwrap_or(""));
        let low = name.to_lowercase();
        mouse |= (d.vendor_id() == 0x3554 && d.product_id() == 0xf523) || low.contains("terra") || low.contains("teevolution");
        names.insert(format!("{} [{:04x}:{:04x}]", name.trim(), d.vendor_id(), d.product_id()));
    }
    Ok(json!({"keyboard": keyboard as u8, "mouse": mouse as u8, "names": names}))
}

/// Fabricants de matériel gaming (listes tirées d'OpenMouse et de PeriHub).
const GAMING: [u16; 59] = [0x0000, 0x0001, 0x0002, 0x0100, 0x046d, 0x093a, 0x09da, 0x0b05, 0x0c45, 0x1038, 0x1532, 0x1915, 0x19f5, 0x1a2c, 0x1b1c, 0x1d57, 0x1e7d, 0x2255, 0x2516, 0x258a, 0x25a7, 0x2717, 0x2e3c, 0x2fe3, 0x3151, 0x31e3, 0x320f, 0x3299, 0x3367, 0x33e4, 0x3434, 0x352d, 0x3554, 0x361d, 0x36a7, 0x3710, 0x372e, 0x373b, 0x373e, 0x3794, 0x3837, 0x3842, 0x823a, 0x827a, 0xa8a4, 0xa8a5, 0xc54f, 0xfa38, 0xfb56, 0xfb57, 0xff00, 0xff01, 0xff02, 0xff04, 0xff05, 0xff0a, 0xff60, 0xffc1, 0xffff];

/// Tous les appareils gaming branchés, sauf le W60 (déjà sur l'accueil).
#[tauri::command(async)]
fn gaming_list() -> R {
    let api = hidapi::HidApi::new().map_err(|e| e.to_string())?;
    let mut out = std::collections::BTreeMap::new();
    // Seuls les appareils qui se présentent comme clavier ou souris : un casque n'est ni l'un ni l'autre.
    let via_if = |d: &hidapi::DeviceInfo| d.usage_page() == 0xff60 && d.usage() == 0x61;
    let inputs: std::collections::HashSet<(u16, u16)> = api.device_list()
        .filter(|d| (d.usage_page() == 1 && (d.usage() == 2 || d.usage() == 6)) || via_if(d))
        .map(|d| (d.vendor_id(), d.product_id())).collect();
    const AUDIO: [&str; 10] = ["headset", "headphone", "earbud", "speaker", "arctis", "kraken", "blackshark", "barracuda", "virtuoso", "microphone"];
    for d in api.device_list() {
        let low = d.product_string().unwrap_or("").to_lowercase();
        if !inputs.contains(&(d.vendor_id(), d.product_id())) || AUDIO.iter().any(|w| low.contains(w)) {
            continue;
        }
        if d.vendor_id() == 0x3554 && d.product_id() == 0xf523 {
            continue; // récepteur de la Terra Pro : déjà sur la carte souris
        }
        let w60 = d.vendor_id() == protocol::VID && d.product_id() == protocol::PID;
        let via = d.usage_page() == 0xff60 && d.usage() == 0x61; // claviers VIA/Vial
        if w60 || !(via || GAMING.contains(&d.vendor_id())) {
            continue;
        }
        let name = d.product_string().unwrap_or("").trim();
        let id = format!("{:04x}:{:04x}", d.vendor_id(), d.product_id());
        out.entry(id.clone()).or_insert_with(|| if name.is_empty() { id } else { name.to_string() });
    }
    Ok(json!(out))
}

fn flags(s: other::State) -> [bool; 5] {
    [s.win, s.shift_tab, s.alt_tab, s.alt_f4, s.six_key]
}

#[tauri::command(async)]
fn other_get() -> R {
    let _g = lock();
    let (p, s) = other::read()?;
    Ok(json!({"profile": p, "flags": flags(s)}))
}

#[tauri::command(async)]
fn other_set(profile: u8, f: [bool; 5]) -> Result<(), String> {
    let _g = lock();
    let (_, cur) = other::read()?;
    let new = other::State { win: f[0], shift_tab: f[1], alt_tab: f[2], alt_f4: f[3], six_key: f[4] };
    other::set(profile, cur, new)
}

#[tauri::command(async)]
fn backup_now() -> Result<String, String> {
    let _g = lock();
    backup::export()
}

#[tauri::command(async)]
fn backup_list() -> Vec<String> {
    backup::list()
}

#[tauri::command(async)]
fn backup_restore(path: String) -> Result<String, String> {
    let _g = lock();
    if !backup::list().contains(&path) {
        return Err("Sauvegarde introuvable".into());
    }
    backup::restore(&path)
}

/// Copie le profil actif dans Téléchargements pour le partager.
#[tauri::command(async)]
fn profile_export() -> Result<String, String> {
    let _g = lock();
    let path = backup::export()?;
    let home = std::env::var("USERPROFILE").map_err(|e| e.to_string())?;
    let name = path.rsplit('/').next().unwrap_or("profil.txt");
    let dest = format!("{home}\\Downloads\\Clavier-W60-{name}");
    std::fs::copy(&path, &dest).map_err(|e| e.to_string())?;
    Ok(dest)
}

#[tauri::command(async)]
fn profile_import(text: String) -> Result<String, String> {
    let _g = lock();
    backup::import(&text)
}

/// Ouvre la page des signalements dans le navigateur (adresse fixe).
#[tauri::command]
fn report_open() -> Result<(), String> {
    std::process::Command::new("explorer")
        .arg("https://github.com/henryfrfg-art/clavier/issues/new")
        .spawn().map(|_| ()).map_err(|e| e.to_string())
}

/// Supprime une sauvegarde, ou toutes si aucun chemin n'est donné.
#[tauri::command(async)]
fn backup_delete(path: Option<String>) -> Result<(), String> {
    let _g = lock();
    for p in backup::list() {
        if path.as_ref().map_or(true, |x| *x == p) {
            std::fs::remove_file(&p).map_err(|e| e.to_string())?;
        }
    }
    Ok(())
}

/// Barre de titre Windows claire ou sombre, selon la palette.
#[tauri::command]
fn bar_theme(window: tauri::WebviewWindow, dark: bool, color: u32, text: u32) {
    let _ = window.set_theme(Some(if dark { tauri::Theme::Dark } else { tauri::Theme::Light }));
    // Windows 11 : barre de titre et bordure de la couleur du fond. Sans effet sur Windows 10.
    #[cfg(windows)]
    if let Ok(h) = window.hwnd() {
        let h = h.0 as isize;
        // 35 = couleur de la barre, 34 = bordure, 36 = texte.
        for (attr, value) in [(35u32, color), (34, color), (36, text)] {
            unsafe { DwmSetWindowAttribute(h, attr, &value, 4) };
        }
    }
}

#[cfg(windows)]
#[link(name = "dwmapi")]
unsafe extern "system" {
    fn DwmSetWindowAttribute(hwnd: isize, attr: u32, value: *const u32, size: u32) -> i32;
}

use tauri_plugin_updater::UpdaterExt;

#[tauri::command]
fn app_version(app: tauri::AppHandle) -> String {
    app.package_info().version.to_string()
}

/// Au lancement et au clic : rien n'est installé sans accord.
#[tauri::command]
async fn update_check(app: tauri::AppHandle) -> Result<Option<Value>, String> {
    let up = app.updater().map_err(|e| e.to_string())?;
    Ok(up.check().await.map_err(|e| e.to_string())?.map(|u| json!({"version": u.version, "notes": u.body.unwrap_or_default()})))
}

/// Télécharge, vérifie la signature, installe et relance.
#[tauri::command]
async fn update_install(app: tauri::AppHandle) -> Result<(), String> {
    let up = app.updater().map_err(|e| e.to_string())?;
    if let Some(u) = up.check().await.map_err(|e| e.to_string())? {
        u.download_and_install(|_, _| {}, || {}).await.map_err(|e| e.to_string())?;
        app.restart();
    }
    Ok(())
}

fn main() {
    tauri::Builder::default()
        .plugin(tauri_plugin_updater::Builder::new().build())
        .invoke_handler(tauri::generate_handler![
            layout, read_keys, switch_profile, light_get, light_set, actuation_set, remap_get, remap_set, band_get, band_set, poll_get, poll_set, socd_get, socd_set, other_get, other_set, backup_now, backup_list, backup_restore, bar_theme, report_open, backup_delete, profile_export, profile_import, gaming_list, app_version, update_check, update_install, devices, hid::hid_list, hid::hid_open, hid::hid_close, hid::hid_write, hid::hid_feature_send, hid::hid_feature_get, hid::hid_read
        ])
        .run(tauri::generate_context!())
        .expect("erreur au lancement");
}
