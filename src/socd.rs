//! SOCD : 20 paires de touches mutuellement exclusives, propres à chaque profil.
//! Lecture  : 24 02 -> 24 02 00 00 06 [interrupteur] 00 00 00 [raccourci1] [raccourci2]
//!            24 01 -> 2 paquets 24 01 00 [0|1] 28 [10 entrées de 4 octets]
//! Écriture : 24 03 00 00 01 [interrupteur]
//!            puis 24 00 00 [0|1] 28 [10 entrées de 4 octets] (deux paquets)
//! Entrée   : [actif 0/1] [modèle 0..3] [touche 1 (code USB)] [touche 2 (code USB)]

use crate::protocol::{PID, USAGE, USAGE_PAGE, VID};
use hidapi::{HidApi, HidDevice};
use std::time::{Duration, Instant};

pub const SLOTS: usize = 20;
const PER: usize = 10;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Entry {
    /// 0..=3 : modèles 1 à 4 du site.
    pub model: u8,
    pub k1: u8,
    pub k2: u8,
}

#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Config {
    pub switch: bool,
    pub entries: Vec<Entry>,
    /// Faux si le clavier renvoie un format inattendu : lecture seule.
    pub writable: bool,
}

impl Config {
    /// Format de sauvegarde : interrupteur puis les 20 entrées.
    pub fn pack(&self) -> Vec<u8> {
        let mut v = vec![self.switch as u8];
        v.extend_from_slice(&self.to_raw());
        v
    }

    pub fn unpack(b: &[u8]) -> Option<Config> {
        if b.len() != 1 + SLOTS * 4 || b[0] > 1 {
            return None;
        }
        let mut raw = [0u8; SLOTS * 4];
        raw.copy_from_slice(&b[1..]);
        Some(Config::parse(b[0] == 1, &raw)).filter(|c| c.writable)
    }

    fn to_raw(&self) -> [u8; SLOTS * 4] {
        let mut raw = [0u8; SLOTS * 4];
        for (i, e) in self.entries.iter().take(SLOTS).enumerate() {
            raw[i * 4] = 1;
            raw[i * 4 + 1] = e.model;
            raw[i * 4 + 2] = e.k1;
            raw[i * 4 + 3] = e.k2;
        }
        raw
    }

    fn parse(switch: bool, raw: &[u8; SLOTS * 4]) -> Config {
        let mut entries = Vec::new();
        let mut ok = true;
        let mut ended = false;
        for i in 0..SLOTS {
            let s = &raw[i * 4..i * 4 + 4];
            if s[0] == 1 {
                if ended || s[1] > 3 {
                    ok = false;
                }
                entries.push(Entry {
                    model: s[1],
                    k1: s[2],
                    k2: s[3],
                });
            } else {
                if s[0] != 0 || s[1] != 0 || s[2] != 0 || s[3] != 0 {
                    ok = false;
                }
                ended = true;
            }
        }
        Config {
            switch,
            entries,
            writable: ok,
        }
    }
}

pub fn valid_entry(e: &Entry) -> bool {
    e.model <= 3
        && (0x04..=0xE7).contains(&e.k1)
        && (0x04..=0xE7).contains(&e.k2)
        && e.k1 != e.k2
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
            .ok_or_else(|| "Clavier non détecté".to_string())?;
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

fn read_switch(dev: &HidDevice) -> Option<bool> {
    let mut b = [0u8; 64];
    b[0] = 1;
    b[1] = 0x24;
    b[2] = 0x02;
    dev.write(&b).ok()?;
    let t = Instant::now();
    while t.elapsed() < Duration::from_millis(500) {
        let mut x = [0u8; 64];
        let n = dev.read_timeout(&mut x, 50).unwrap_or(0);
        if n >= 8 && x[1] == 0x24 && x[2] == 0x02 && x[5] == 0x06 {
            return match x[6] {
                0 => Some(false),
                1 => Some(true),
                _ => None,
            };
        }
    }
    None
}

fn read_raw(dev: &HidDevice) -> Option<[u8; SLOTS * 4]> {
    let mut b = [0u8; 64];
    b[0] = 1;
    b[1] = 0x24;
    b[2] = 0x01;
    dev.write(&b).ok()?;
    let mut raw = [0u8; SLOTS * 4];
    let mut got = [false; 2];
    let t = Instant::now();
    while t.elapsed() < Duration::from_millis(800) && !got.iter().all(|g| *g) {
        let mut x = [0u8; 64];
        let n = dev.read_timeout(&mut x, 50).unwrap_or(0);
        if n >= 46 && x[1] == 0x24 && x[2] == 0x01 && x[5] == 0x28 {
            let idx = x[4] as usize;
            if idx < 2 {
                raw[idx * PER * 4..(idx + 1) * PER * 4].copy_from_slice(&x[6..46]);
                got[idx] = true;
            }
        }
    }
    if got.iter().all(|g| *g) {
        Some(raw)
    } else {
        None
    }
}

fn read_cfg(dev: &HidDevice) -> Option<Config> {
    let sw = read_switch(dev)?;
    let raw = read_raw(dev)?;
    Some(Config::parse(sw, &raw))
}

fn read_retry(dev: &HidDevice) -> Option<Config> {
    read_cfg(dev).or_else(|| read_cfg(dev))
}

fn write_cfg(dev: &HidDevice, c: &Config) -> bool {
    let raw = c.to_raw();
    let mut b = [0u8; 64];
    b[0] = 1;
    b[1] = 0x24;
    b[2] = 0x03;
    b[5] = 0x01;
    b[6] = c.switch as u8;
    if dev.write(&b).is_err() {
        return false;
    }
    std::thread::sleep(Duration::from_millis(5));
    for idx in 0..2usize {
        let mut b = [0u8; 64];
        b[0] = 1;
        b[1] = 0x24;
        b[2] = 0x00;
        b[4] = idx as u8;
        b[5] = 0x28;
        b[6..46].copy_from_slice(&raw[idx * PER * 4..(idx + 1) * PER * 4]);
        if dev.write(&b).is_err() {
            return false;
        }
        std::thread::sleep(Duration::from_millis(5));
    }
    true
}

/// Lecture seule : (profil actif, configuration SOCD).
pub fn read() -> Result<(u8, Config), String> {
    let (_api, dev) = open()?;
    drain(&dev);
    let p = read_profile(&dev).ok_or("Profil actif illisible.")?;
    let c = read_retry(&dev).ok_or("Lecture du SOCD impossible.")?;
    if read_profile(&dev) != Some(p) {
        return Err("Le profil a changé pendant la lecture.".to_string());
    }
    Ok((p, c))
}

/// Écrit `new` à la place de `expected`, avec garde-fous :
/// profil et SOCD relus avant, relecture complète après, retour arrière si écart.
pub fn set(profile: u8, expected: &Config, new: &Config) -> Result<(), String> {
    if !expected.writable || !new.writable {
        return Err("Format SOCD inattendu : écriture refusée.".to_string());
    }
    if new.entries.len() > SLOTS || !new.entries.iter().all(valid_entry) {
        return Err("Configuration SOCD invalide : écriture refusée.".to_string());
    }
    let (_api, dev) = open()?;
    drain(&dev);
    let p = read_profile(&dev).ok_or("Profil actif illisible : écriture annulée.")?;
    if p != profile {
        return Err(format!(
            "Le profil actif est {p}, pas {profile} : écriture annulée."
        ));
    }
    let before = read_retry(&dev).ok_or("Lecture du SOCD impossible : écriture annulée.")?;
    if before != *expected {
        return Err("Le SOCD a changé depuis l'affichage : écriture annulée. Relis-le.".to_string());
    }
    if before == *new {
        return Ok(());
    }
    let sent = write_cfg(&dev, new);
    std::thread::sleep(Duration::from_millis(200));
    drain(&dev);
    let after = read_retry(&dev);
    let p2 = read_profile(&dev);
    if sent && after.as_ref() == Some(new) && p2 == Some(profile) {
        return Ok(());
    }
    if p2 == Some(profile) {
        let _ = write_cfg(&dev, &before);
        std::thread::sleep(Duration::from_millis(200));
        drain(&dev);
        let back = read_retry(&dev);
        let restored = back.as_ref() == Some(&before);
        return Err(format!(
            "Écriture non confirmée. Retour arrière : {}.",
            if restored {
                "RÉUSSI, SOCD d'origine retrouvé"
            } else {
                "INCOMPLET, relis le SOCD"
            }
        ));
    }
    Err(format!(
        "Le profil a changé pendant l'écriture (lu : {p2:?}). Relis le SOCD."
    ))
}