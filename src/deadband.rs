//! Dead band : lecture et ecriture (bloc de 264 octets).
//! 2 octets par touche (haut puis bas), case = 22*L + C, 1 pas = 0,02 mm.

use crate::protocol::{LAYOUT, PID, USAGE, USAGE_PAGE, VID};
use hidapi::{HidApi, HidDevice};
use std::time::{Duration, Instant};

/// 50 pas de 0,02 mm = 1,00 mm (limite du site).
pub const MAX_STEPS: u8 = 50;

/// (touche, valeur attendue (haut, bas), nouvelle valeur (haut, bas))
pub type Change = ((u8, u8), (u8, u8), (u8, u8));

pub fn offset(l: usize, c: usize) -> usize {
    2 * (22 * l + c)
}

pub fn key_exists(l: usize, c: usize) -> bool {
    (1..=5).contains(&l) && LAYOUT[l - 1].contains(&(c as u8))
}

fn open() -> Result<(HidApi, HidDevice), String> {
    let api = HidApi::new().map_err(|e| format!("Erreur HID : {e}"))?;
    let dev = {
        let info = api
            .device_list()
            .find(|d| {
                d.vendor_id() == VID
                    && d.product_id() == PID
                    && d.usage_page() == USAGE_PAGE
                    && d.usage() == USAGE
            })
            .ok_or_else(|| "Clavier non detecte".to_string())?;
        info.open_device(&api)
            .map_err(|e| format!("Ouverture impossible : {e}"))?
    };
    Ok((api, dev))
}

fn drain(dev: &HidDevice) {
    let mut junk = [0u8; 64];
    while dev.read_timeout(&mut junk, 10).unwrap_or(0) > 0 {}
}

fn read_profile(dev: &HidDevice) -> Option<u8> {
    let mut b = [0u8; 64];
    b[0] = 1;
    b[1] = 0x21;
    b[6] = 0x11;
    dev.write(&b).ok()?;
    let t = Instant::now();
    while t.elapsed() < Duration::from_millis(500) {
        let mut x = [0u8; 64];
        let n = dev.read_timeout(&mut x, 50).unwrap_or(0);
        if n >= 8 && x[1] == 0x21 && x[5] == 0x03 && x[6] == 0x11 {
            let p = x[7];
            return if (1..=4).contains(&p) { Some(p) } else { None };
        }
    }
    None
}

fn read_dev(dev: &HidDevice) -> Option<Vec<u8>> {
    let mut b = [0u8; 64];
    b[0] = 1;
    b[1] = 0x26;
    dev.write(&b).ok()?;
    let mut block = vec![0u8; 264];
    let mut got = [false; 5];
    let t = Instant::now();
    while t.elapsed() < Duration::from_millis(800) && !got.iter().all(|g| *g) {
        let mut x = [0u8; 64];
        let n = dev.read_timeout(&mut x, 50).unwrap_or(0);
        if n >= 6 && x[1] == 0x26 && x[2] == 0 {
            let idx = x[4] as usize;
            let len = x[5] as usize;
            if idx < 5 && len <= 58 && n >= 6 + len {
                for j in 0..len {
                    block[idx * 58 + j] = x[6 + j];
                }
                got[idx] = true;
            }
        }
    }
    if got.iter().all(|g| *g) {
        Some(block)
    } else {
        None
    }
}

fn read_retry(dev: &HidDevice) -> Option<Vec<u8>> {
    read_dev(dev).or_else(|| read_dev(dev))
}

fn write_dev(dev: &HidDevice, block: &[u8]) -> bool {
    for idx in 0..5usize {
        let len = if idx == 4 { 32 } else { 58 };
        let mut b = [0u8; 64];
        b[0] = 1;
        b[1] = 0x26;
        b[2] = 1;
        b[4] = idx as u8;
        b[5] = len as u8;
        for j in 0..len {
            b[6 + j] = block[idx * 58 + j];
        }
        if dev.write(&b).is_err() {
            return false;
        }
        let mut acked = false;
        let t = Instant::now();
        while t.elapsed() < Duration::from_millis(500) {
            let mut x = [0u8; 64];
            let n = dev.read_timeout(&mut x, 50).unwrap_or(0);
            if n >= 3 && x[1] == 0x26 && x[2] == 1 {
                acked = true;
                break;
            }
        }
        if !acked {
            return false;
        }
    }
    true
}

/// Ecrit le bloc `newb`, relit tout, et revient a `before` si ecart.
fn write_verified(
    dev: &HidDevice,
    profile: u8,
    before: &[u8],
    newb: &[u8],
) -> Result<(), String> {
    let acked = write_dev(dev, newb);
    std::thread::sleep(Duration::from_millis(150));
    drain(dev);
    let after = read_retry(dev);
    let p2 = read_profile(dev);
    if after.as_deref() == Some(newb) && p2 == Some(profile) {
        return Ok(());
    }
    if p2 == Some(profile) {
        let _ = write_dev(dev, before);
        std::thread::sleep(Duration::from_millis(150));
        drain(dev);
        let back = read_retry(dev);
        let restored = back.as_deref() == Some(before);
        return Err(format!(
            "Ecriture non confirmee (acks : {acked}). Retour arriere : {}.",
            if restored {
                "REUSSI, valeurs d'origine retrouvees"
            } else {
                "INCOMPLET, relis le clavier"
            }
        ));
    }
    Err(format!(
        "Le profil a change pendant l'ecriture (lu : {p2:?}). Relis le clavier."
    ))
}

pub fn read_block() -> Result<Vec<u8>, String> {
    let (_api, dev) = open()?;
    drain(&dev);
    read_retry(&dev).ok_or_else(|| "Bloc incomplet".to_string())
}

/// Lecture seule : (profil actif, bloc dead band de 264 octets).
pub fn export() -> Result<(u8, Vec<u8>), String> {
    let (_api, dev) = open()?;
    drain(&dev);
    let p = read_profile(&dev).ok_or("Profil actif illisible.")?;
    let blk = read_retry(&dev).ok_or("Lecture du bloc dead band impossible.")?;
    if read_profile(&dev) != Some(p) {
        return Err("Le profil a change pendant la lecture.".to_string());
    }
    Ok((p, blk))
}

/// Change le dead band d'une ou plusieurs touches, avec garde-fous.
/// `allow_p1` = true seulement si l'utilisateur a confirme pour le profil 1.
pub fn set_keys(profile: u8, changes: &[Change], allow_p1: bool) -> Result<(), String> {
    if changes.is_empty() {
        return Err("Aucune touche selectionnee.".to_string());
    }
    for (i, (key, _, new)) in changes.iter().enumerate() {
        if !key_exists(key.0 as usize, key.1 as usize) {
            return Err("Touche inconnue.".to_string());
        }
        if changes[..i].iter().any(|x| x.0 == *key) {
            return Err("Touche en double.".to_string());
        }
        if new.0 > MAX_STEPS || new.1 > MAX_STEPS {
            return Err(format!("Valeur maximale : {MAX_STEPS} pas."));
        }
    }
    if profile == 1 && !allow_p1 {
        return Err("Profil 1 : ecriture non autorisee.".to_string());
    }
    let (_api, dev) = open()?;
    drain(&dev);
    let p = read_profile(&dev).ok_or("Profil actif illisible : ecriture annulee.")?;
    if p != profile {
        return Err(format!(
            "Le profil actif est {p}, pas {profile} : ecriture annulee."
        ));
    }
    let before = read_retry(&dev).ok_or("Lecture du bloc impossible : ecriture annulee.")?;
    let mut newb = before.clone();
    for (key, exp, new) in changes {
        let o = offset(key.0 as usize, key.1 as usize);
        if (before[o], before[o + 1]) != *exp {
            return Err("Un reglage a change depuis l'affichage : ecriture annulee. Relis le clavier.".to_string());
        }
        newb[o] = new.0;
        newb[o + 1] = new.1;
    }
    if newb == before {
        return Ok(());
    }
    write_verified(&dev, profile, &before, &newb)
}

/// Restaure le bloc dead band. Refuse le profil 1 et tout profil actif different de `expected`.
pub fn restore(expected: u8, blk: &[u8]) -> Result<String, String> {
    if blk.len() != 264 {
        return Err("bloc dead band de taille invalide".to_string());
    }
    let (_api, dev) = open()?;
    drain(&dev);
    let p = read_profile(&dev).ok_or("Profil actif illisible.")?;
    if p == 1 {
        return Err("profil 1 : ecriture refusee".to_string());
    }
    if p != expected {
        return Err(format!("profil actif {p}, attendu {expected} : ecriture annulee"));
    }
    let before = read_retry(&dev).ok_or("Lecture du bloc impossible : ecriture annulee.")?;
    if before == blk {
        return Ok("dead band deja identique, rien ecrit".to_string());
    }
    write_verified(&dev, p, &before, blk)?;
    Ok("dead band restaure et verifie".to_string())
}

pub fn summary(block: &[u8]) -> String {
    let mut used = vec![false; block.len()];
    let mut list = Vec::new();
    for (r, cols) in LAYOUT.iter().enumerate() {
        for &c in cols.iter() {
            let l = r + 1;
            let o = offset(l, c as usize);
            used[o] = true;
            used[o + 1] = true;
            if block[o] != 0 || block[o + 1] != 0 {
                list.push(format!(
                    "L{l}C{c:02} haut={} bas={}",
                    block[o],
                    block[o + 1]
                ));
            }
        }
    }
    let others = block
        .iter()
        .zip(used.iter())
        .filter(|(b, u)| **b != 0 && !**u)
        .count();
    if list.is_empty() {
        format!("dead band : tout a 0 (autres octets non nuls : {others})")
    } else {
        format!("dead band : {} (autres : {others})", list.join(", "))
    }
}