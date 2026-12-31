use hidapi::{HidApi, HidDevice};
use std::time::{Duration, Instant};

const VID: u16 = 0x2e3c;
const PID: u16 = 0xc368;
const BLOCK: usize = 528;

fn open(api: &HidApi) -> Result<HidDevice, String> {
    for d in api.device_list() {
        if d.vendor_id() == VID && d.product_id() == PID
            && d.usage_page() == 0xff1b && d.usage() == 0x0091 {
            return api.open_path(d.path()).map_err(|e| format!("ouverture: {e}"));
        }
    }
    Err("clavier introuvable (site fermé ?)".into())
}

fn profile(dev: &HidDevice) -> Result<u8, String> {
    let mut b = [0u8; 64];
    b[0] = 1; b[1] = 0x21; b[6] = 0x11;
    dev.write(&b).map_err(|e| e.to_string())?;
    let t = Instant::now();
    while t.elapsed() < Duration::from_millis(1500) {
        let mut r = [0u8; 65];
        let n = dev.read_timeout(&mut r, 200).map_err(|e| e.to_string())?;
        if n >= 8 && r[1] == 0x21 && r[5] == 0x03 && r[6] == 0x11 {
            return Ok(r[7]);
        }
    }
    Err("profil illisible".into())
}

fn read_block(dev: &HidDevice) -> Result<Vec<u8>, String> {
    let mut b = [0u8; 64];
    b[0] = 1; b[1] = 0x18; b[2] = 0x80;
    dev.write(&b).map_err(|e| e.to_string())?;
    let mut blk = vec![0u8; BLOCK];
    let mut got = [false; 10];
    let t = Instant::now();
    while t.elapsed() < Duration::from_millis(2000) {
        let mut r = [0u8; 65];
        let n = dev.read_timeout(&mut r, 200).map_err(|e| e.to_string())?;
        if n >= 6 && r[1] == 0x18 && r[2] == 0x80 {
            let idx = r[4] as usize;
            let len = r[5] as usize;
            if idx < 10 && idx * 56 + len <= BLOCK && 6 + len <= 65 {
                blk[idx * 56..idx * 56 + len].copy_from_slice(&r[6..6 + len]);
                got[idx] = true;
            }
        }
        if got.iter().all(|g| *g) { return Ok(blk); }
    }
    Err("bloc 18 80 incomplet".into())
}

fn write_block(dev: &HidDevice, blk: &[u8]) -> Result<(), String> {
    for idx in 0..10usize {
        let len = if idx == 9 { 24 } else { 56 };
        let mut b = [0u8; 64];
        b[0] = 1; b[1] = 0x18; b[2] = 0x00; b[4] = idx as u8; b[5] = len as u8;
        b[6..6 + len].copy_from_slice(&blk[idx * 56..idx * 56 + len]);
        dev.write(&b).map_err(|e| format!("écriture: {e}"))?;
        let mut r = [0u8; 65];
        let n = dev.read_timeout(&mut r, 500).map_err(|e| e.to_string())?;
        if n == 0 { return Err(format!("pas d'ack paquet {idx}")); }
    }
    Ok(())
}

pub fn offset(l: usize, c: usize) -> usize { 4 * (22 * l + c) }

/// Lecture seule : (octet type, code) de la touche.
pub fn read_key(l: usize, c: usize) -> Result<(u8, u8), String> {
    let api = HidApi::new().map_err(|e| e.to_string())?;
    let dev = open(&api)?;
    let blk = read_block(&dev)?;
    let o = offset(l, c);
    Ok((blk[o], blk[o + 1]))
}

/// code = 0 remet la touche par défaut.
/// allow_p1 = true seulement si l'utilisateur a confirmé ET qu'une sauvegarde a été faite.
pub fn set_key(l: usize, c: usize, code: u8, allow_p1: bool) -> Result<String, String> {
    if !(1..=5).contains(&l) || c > 14 { return Err("touche hors grille".into()); }
    if code != 0 && !(0x04..=0xE7).contains(&code) { return Err("code refusé".into()); }
    let api = HidApi::new().map_err(|e| e.to_string())?;
    let dev = open(&api)?;
    let p = profile(&dev)?;
    if p == 1 && !allow_p1 { return Err("profil 1 : écriture non autorisée".into()); }
    let old = read_block(&dev)?;
    let mut new = old.clone();
    let o = offset(l, c);
    new[o] = 0;
    new[o + 1] = code;
    write_block(&dev, &new)?;
    let after = read_block(&dev)?;
    if after == new {
        return Ok(format!("OK profil {p} : L{l}C{c:02} = 0x{code:02x} vérifié"));
    }
    let _ = write_block(&dev, &old);
    let back = read_block(&dev).map(|b| b == old).unwrap_or(false);
    Err(format!("écart à la relecture ; retour arrière {}", if back { "OK" } else { "ÉCHEC" }))
}

/// Lecture seule : (profil actif, bloc remap de 528 octets). Vérifie que le profil n'a pas bougé.
pub fn export() -> Result<(u8, Vec<u8>), String> {
    let api = HidApi::new().map_err(|e| e.to_string())?;
    let dev = open(&api)?;
    let p = profile(&dev)?;
    let blk = read_block(&dev)?;
    if profile(&dev)? != p {
        return Err("le profil a changé pendant la lecture".into());
    }
    Ok((p, blk))
}

/// Restaure le bloc remap. Refuse le profil 1 et tout profil actif différent de `expected`.
pub fn restore(expected: u8, blk: &[u8]) -> Result<String, String> {
    if blk.len() != BLOCK { return Err("bloc remap de taille invalide".into()); }
    let api = HidApi::new().map_err(|e| e.to_string())?;
    let dev = open(&api)?;
    let p = profile(&dev)?;
    if p == 1 { return Err("profil 1 : écriture refusée".into()); }
    if p != expected {
        return Err(format!("profil actif {p}, attendu {expected} : écriture annulée"));
    }
    let old = read_block(&dev)?;
    if old == blk {
        return Ok("remap déjà identique, rien écrit".into());
    }
    write_block(&dev, blk)?;
    let after = read_block(&dev)?;
    if after == blk {
        return Ok("remap restauré et vérifié".into());
    }
    let _ = write_block(&dev, &old);
    let back = read_block(&dev).map(|b| b == old).unwrap_or(false);
    Err(format!(
        "écart à la relecture ; retour arrière {}",
        if back { "OK" } else { "ÉCHEC" }
    ))
}