//! Accès USB HID pour les pilotes de souris (remplace WebHID : pas de fenêtre de choix).
use hidapi::{HidApi, HidDevice};
use serde_json::{json, Value};
use std::collections::HashMap;
use std::sync::{Arc, Mutex};

type Dev = Arc<Mutex<HidDevice>>;
static OPEN: Mutex<Option<HashMap<String, Dev>>> = Mutex::new(None);
type R<T> = Result<T, String>;

fn err(e: impl std::fmt::Display) -> String {
    e.to_string()
}

fn get(id: &str) -> R<Dev> {
    OPEN.lock().map_err(err)?.as_ref().and_then(|m| m.get(id).cloned()).ok_or_else(|| "Périphérique fermé".into())
}

#[tauri::command(async)]
pub fn hid_list() -> R<Vec<Value>> {
    let api = HidApi::new().map_err(err)?;
    let mut out = Vec::new();
    for d in api.device_list() {
        // Ni les interfaces clavier/souris de Windows, ni le W60 (géré à part).
        let generic = d.usage_page() == 1 && matches!(d.usage(), 2 | 6);
        if generic || (d.vendor_id() == crate::protocol::VID && d.product_id() == crate::protocol::PID) {
            continue;
        }
        let Ok(dev) = d.open_device(&api) else { continue };
        let mut buf = [0u8; 4096];
        let Ok(n) = dev.get_report_descriptor(&mut buf) else { continue };
        out.push(json!({"id": d.path().to_string_lossy(), "vendorId": d.vendor_id(), "productId": d.product_id(),
            "productName": d.product_string().unwrap_or(""), "descriptor": &buf[..n]}));
    }
    Ok(out)
}

#[tauri::command(async)]
pub fn hid_open(id: String) -> R<()> {
    let api = HidApi::new().map_err(err)?;
    let path = std::ffi::CString::new(id.clone()).map_err(err)?;
    let dev = api.open_path(&path).map_err(err)?;
    OPEN.lock().map_err(err)?.get_or_insert_with(HashMap::new).insert(id, Arc::new(Mutex::new(dev)));
    Ok(())
}

#[tauri::command(async)]
pub fn hid_close(id: String) -> R<()> {
    if let Some(m) = OPEN.lock().map_err(err)?.as_mut() {
        m.remove(&id);
    }
    Ok(())
}

#[tauri::command(async)]
pub fn hid_write(id: String, data: Vec<u8>) -> R<()> {
    get(&id)?.lock().map_err(err)?.write(&data).map(|_| ()).map_err(err)
}

#[tauri::command(async)]
pub fn hid_feature_send(id: String, data: Vec<u8>) -> R<()> {
    get(&id)?.lock().map_err(err)?.send_feature_report(&data).map_err(err)
}

#[tauri::command(async)]
pub fn hid_feature_get(id: String, rid: u8) -> R<Vec<u8>> {
    let mut buf = vec![0u8; 1025];
    buf[0] = rid;
    let n = get(&id)?.lock().map_err(err)?.get_feature_report(&mut buf).map_err(err)?;
    buf.truncate(n);
    Ok(buf)
}

#[tauri::command(async)]
pub fn hid_read(id: String) -> R<Vec<u8>> {
    let mut buf = [0u8; 1025];
    let n = get(&id)?.lock().map_err(err)?.read_timeout(&mut buf, 15).map_err(err)?;
    Ok(buf[..n].to_vec())
}
