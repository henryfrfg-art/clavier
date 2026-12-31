//! Protocole Wraith W60.
//! Lecture : profil actif + 61 touches.
//! Ecritures : changement de profil, reglage de touches (modes 00, 0c, 0d).

use hidapi::{HidApi, HidDevice};
use std::collections::HashMap;
use std::time::{Duration, Instant};

pub const VID: u16 = 0x2e3c;
pub const PID: u16 = 0xc368;
pub const USAGE_PAGE: u16 = 0xff1b;
pub const USAGE: u16 = 0x0091;

/// Limites du site (pas de 0,02 mm) :
/// actuation 0,10 a 3,40 mm, sensibilite appui/relachement 0,02 a 1,70 mm.
pub const MIN_STEPS: u8 = 5;
pub const MAX_ACT_STEPS: u8 = 170;
pub const MAX_SENS_STEPS: u8 = 85;
#[allow(dead_code)]
pub const MAX_STEPS: u8 = MAX_ACT_STEPS;

/// Limite temporaire pendant la phase de test de l'ecriture multi-touches.
pub const MAX_KEYS: usize = 61;

/// Colonnes presentes pour chaque rangee (L1..L5). 61 touches.
pub const LAYOUT: [&[u8]; 5] = [
    &[0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 14],
    &[0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 14],
    &[0, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 14],
    &[0, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12],
    &[0, 1, 2, 6, 9, 10, 11, 12],
];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct KeySetting {
    pub mode: u8,
    pub v: [u8; 4],
}

impl KeySetting {
    /// Premiere valeur convertie en mm (pas de 0,02 mm).
    pub fn v1_mm(&self) -> f32 {
        self.v[0] as f32 * 0.02
    }
}

/// (touche, valeur attendue, nouvelle valeur)
pub type Change = ((u8, u8), KeySetting, KeySetting);

pub fn mm_to_steps(mm: f32) -> u8 {
    ((mm / 0.02).round() as i32).clamp(MIN_STEPS as i32, MAX_ACT_STEPS as i32) as u8
}

pub fn sens_to_steps(mm: f32) -> u8 {
    ((mm / 0.02).round() as i32).clamp(1, MAX_SENS_STEPS as i32) as u8
}

/// Reglage ACTUEL que l'appli sait lire et modifier (tolerant : on doit pouvoir
/// corriger une touche meme si sa valeur depasse les limites du site).
pub fn is_valid(k: &KeySetting) -> bool {
    matches!(k.mode, 0x00 | 0x0c | 0x0d)
        && k.v[0] == k.v[1]
        && (MIN_STEPS..=MAX_ACT_STEPS).contains(&k.v[0])
        && (1..=MAX_ACT_STEPS).contains(&k.v[2])
        && (1..=MAX_ACT_STEPS).contains(&k.v[3])
}

/// Reglage que l'appli accepte d'ECRIRE : memes limites que le site
/// (sensibilites jusqu'a 1,70 mm ; en mode 00 elles sont ignorees par le clavier).
pub fn is_valid_new(k: &KeySetting) -> bool {
    let sens_max = if k.mode == 0x00 {
        MAX_ACT_STEPS
    } else {
        MAX_SENS_STEPS
    };
    matches!(k.mode, 0x00 | 0x0c | 0x0d)
        && k.v[0] == k.v[1]
        && (MIN_STEPS..=MAX_ACT_STEPS).contains(&k.v[0])
        && (1..=sens_max).contains(&k.v[2])
        && (1..=sens_max).contains(&k.v[3])
}

pub struct Snapshot {
    pub profile: u8,
    pub keys: Vec<((u8, u8), KeySetting)>,
    pub missing: Vec<(u8, u8)>,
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
            .ok_or_else(|| {
                "Clavier non detecte. Branche-le et ferme l'onglet wraith.software.".to_string()
            })?;
        info.open_device(&api).map_err(|e| {
            format!("Ouverture impossible : {e}. Ferme l'onglet wraith.software.")
        })?
    };
    Ok((api, dev))
}

fn drain(dev: &HidDevice) {
    let mut junk = [0u8; 64];
    while dev.read_timeout(&mut junk, 10).unwrap_or(0) > 0 {}
}

/// Profil actif (1..4). Commande : 21 00 00 00 00 11, reponse : 21 00 00 00 03 11 NN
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

/// Changement de profil : 21 00 00 00 00 12 NN, ack : 21 00 00 00 02 12 ..
fn send_switch(dev: &HidDevice, p: u8) -> bool {
    let mut b = [0u8; 64];
    b[0] = 1;
    b[1] = 0x21;
    b[6] = 0x12;
    b[7] = p;
    if dev.write(&b).is_err() {
        return false;
    }
    let t = Instant::now();
    while t.elapsed() < Duration::from_millis(500) {
        let mut x = [0u8; 64];
        let n = dev.read_timeout(&mut x, 50).unwrap_or(0);
        if n >= 8 && x[1] == 0x21 && x[5] == 0x02 && x[6] == 0x12 {
            return true;
        }
    }
    false
}

pub fn switch_profile(target: u8) -> Result<u8, String> {
    if !(1..=4).contains(&target) {
        return Err("Profil demande invalide (1 a 4).".to_string());
    }
    let (_api, dev) = open()?;
    drain(&dev);
    let before = read_profile(&dev)
        .ok_or_else(|| "Profil actif illisible : changement annule.".to_string())?;
    if before == target {
        return Ok(before);
    }
    let acked = send_switch(&dev, target);
    // Relecture rapprochée : on s'arrête dès que le clavier confirme.
    let mut after = None;
    for _ in 0..10 {
        std::thread::sleep(Duration::from_millis(30));
        drain(&dev);
        after = read_profile(&dev);
        if after == Some(target) {
            return Ok(target);
        }
    }
    let _ = send_switch(&dev, before);
    std::thread::sleep(Duration::from_millis(300));
    drain(&dev);
    let back = read_profile(&dev);
    Err(format!(
        "Changement vers le profil {target} non confirme (ack : {acked}, lu : {after:?}). \
         Retour au profil {before} tente, profil lu ensuite : {back:?}."
    ))
}

fn read_key(dev: &HidDevice, l: u8, c: u8) -> Option<KeySetting> {
    let mut b = [0u8; 64];
    b[0] = 1;
    b[1] = 0x21;
    b[5] = 0x18;
    b[6] = 5;
    b[7] = l;
    b[8] = c;
    dev.write(&b).ok()?;
    let t = Instant::now();
    while t.elapsed() < Duration::from_millis(300) {
        let mut x = [0u8; 64];
        let n = dev.read_timeout(&mut x, 50).unwrap_or(0);
        if n >= 18 && x[1] == 0x21 && x[6] == 5 && x[16] == l && x[17] == c {
            return Some(KeySetting {
                mode: x[7],
                v: [x[8], x[9], x[10], x[11]],
            });
        }
    }
    None
}

/// Lit les 61 touches. None si une seule manque (apres une relecture).
fn read_snapshot(dev: &HidDevice) -> Option<HashMap<(u8, u8), KeySetting>> {
    let mut map = HashMap::new();
    for (r, cols) in LAYOUT.iter().enumerate() {
        for &c in cols.iter() {
            let l = (r + 1) as u8;
            let s = read_key(dev, l, c).or_else(|| read_key(dev, l, c))?;
            map.insert((l, c), s);
        }
    }
    Some(map)
}

/// Ecrit le meme reglage sur une ou plusieurs touches :
/// 21 00 00 00 18 [mode], masque (octet 6+C |= 1<<L), v1..v4 aux octets 28..31.
fn write_keys(dev: &HidDevice, keys: &[(u8, u8)], k: KeySetting) -> bool {
    let mut b = [0u8; 64];
    b[0] = 1;
    b[1] = 0x21;
    b[5] = 0x18;
    b[6] = k.mode;
    for &(l, c) in keys {
        b[7 + c as usize] |= 1 << l;
    }
    b[29] = k.v[0];
    b[30] = k.v[1];
    b[31] = k.v[2];
    b[32] = k.v[3];
    if dev.write(&b).is_err() {
        return false;
    }
    let t = Instant::now();
    while t.elapsed() < Duration::from_millis(500) {
        let mut x = [0u8; 64];
        let n = dev.read_timeout(&mut x, 50).unwrap_or(0);
        if n >= 6 && x[1] == 0x21 && x[5] == 0x01 {
            return true;
        }
    }
    false
}

/// Groupe des touches par reglage identique (un paquet par groupe).
fn group_by_setting(items: &[((u8, u8), KeySetting)]) -> Vec<(KeySetting, Vec<(u8, u8)>)> {
    let mut groups: Vec<(KeySetting, Vec<(u8, u8)>)> = Vec::new();
    for (key, s) in items {
        match groups.iter_mut().find(|g| g.0 == *s) {
            Some(g) => g.1.push(*key),
            None => groups.push((*s, vec![*key])),
        }
    }
    groups
}

/// Change le reglage d'une ou plusieurs touches, avec garde-fous :
/// profil + 61 touches relus avant, 61 touches relues apres, seules les touches
/// visees doivent avoir change ; sinon retour arriere de TOUT ce qui a bouge.
pub fn set_keys(profile: u8, changes: &[Change]) -> Result<(), String> {
    if changes.is_empty() {
        return Err("Aucune touche selectionnee.".to_string());
    }
    if changes.len() > MAX_KEYS {
        return Err(format!(
            "Limite de test : {MAX_KEYS} touches maximum par ecriture."
        ));
    }
    for (i, (key, exp, new)) in changes.iter().enumerate() {
        let (l, c) = *key;
        let exists = (1..=5).contains(&l) && LAYOUT[(l - 1) as usize].contains(&c);
        if !exists {
            return Err("Touche inconnue.".to_string());
        }
        if changes[..i].iter().any(|x| x.0 == *key) {
            return Err("Touche en double.".to_string());
        }
        if !is_valid(exp) {
            return Err("Reglage actuel non reconnu : modification refusee.".to_string());
        }
        if !is_valid_new(new) {
            return Err(
                "Nouveau reglage hors des limites du site (actuation 0,10 a 3,40 mm, \
                 sensibilite 0,02 a 1,70 mm) : modification refusee."
                    .to_string(),
            );
        }
    }

    let (_api, dev) = open()?;
    drain(&dev);

    // 1. Verifications prealables.
    let p = read_profile(&dev)
        .ok_or_else(|| "Profil actif illisible : ecriture annulee.".to_string())?;
    if p != profile {
        return Err(format!(
            "Le profil actif est {p}, pas {profile} : ecriture annulee. Relis le clavier."
        ));
    }
    let before = read_snapshot(&dev)
        .ok_or_else(|| "Lecture complete du clavier impossible : ecriture annulee.".to_string())?;
    for (key, exp, _) in changes {
        if before.get(key) != Some(exp) {
            return Err(
                "Une touche a change depuis l'affichage : ecriture annulee. Relis le clavier."
                    .to_string(),
            );
        }
    }
    let todo: Vec<((u8, u8), KeySetting)> = changes
        .iter()
        .filter(|c| c.1 != c.2)
        .map(|c| (c.0, c.2))
        .collect();
    if todo.is_empty() {
        return Ok(());
    }

    // 2. Ecriture : un paquet par groupe de reglage identique.
    let mut acks = Vec::new();
    for (setting, keys) in &group_by_setting(&todo) {
        acks.push(write_keys(&dev, keys, *setting));
        std::thread::sleep(Duration::from_millis(100));
        drain(&dev);
    }

    // 3. Relecture complete et verification.
    let after = read_snapshot(&dev);
    let p2 = read_profile(&dev);
    let ok = match (&after, p2) {
        (Some(a), Some(pp)) if pp == profile => before.iter().all(|(k, b)| {
            let expected = changes.iter().find(|c| c.0 == *k).map(|c| c.2).unwrap_or(*b);
            a.get(k) == Some(&expected)
        }),
        _ => false,
    };
    if ok {
        return Ok(());
    }

    // 4. Ecart : retour arriere de tout ce qui a change (si le profil est le meme).
    if p2 == Some(profile) {
        let mut restore: Vec<(u8, u8)> = todo.iter().map(|t| t.0).collect();
        if let Some(a) = &after {
            for (k, b) in &before {
                if a.get(k) != Some(b) && !restore.contains(k) {
                    restore.push(*k);
                }
            }
        }
        let items: Vec<((u8, u8), KeySetting)> =
            restore.iter().map(|k| (*k, before[k])).collect();
        for (setting, keys) in &group_by_setting(&items) {
            let _ = write_keys(&dev, keys, *setting);
            std::thread::sleep(Duration::from_millis(100));
            drain(&dev);
        }
        let back = read_snapshot(&dev);
        let restored = back.as_ref() == Some(&before);
        return Err(format!(
            "Ecriture non confirmee (acks : {acks:?}). Retour arriere : {}.",
            if restored {
                "REUSSI, toutes les touches ont retrouve leur valeur d'origine"
            } else {
                "INCOMPLET, relis le clavier et verifie les touches"
            }
        ));
    }
    Err(format!(
        "Le profil a change pendant l'ecriture (profil lu : {p2:?}). Relis le clavier."
    ))
}

/// Lecture seule : profil actif et 61 touches.
pub fn read_all() -> Result<Snapshot, String> {
    let (_api, dev) = open()?;
    drain(&dev);
    let profile = read_profile(&dev)
        .ok_or_else(|| "Profil actif illisible : lecture annulee par securite.".to_string())?;
    let mut keys = Vec::new();
    let mut missing = Vec::new();
    for (r, cols) in LAYOUT.iter().enumerate() {
        for &c in cols.iter() {
            let l = (r + 1) as u8;
            match read_key(&dev, l, c) {
                Some(s) => keys.push(((l, c), s)),
                None => missing.push((l, c)),
            }
        }
    }
    if read_profile(&dev) != Some(profile) {
        return Err("Le profil actif a change pendant la lecture : relis le clavier.".to_string());
    }
    Ok(Snapshot {
        profile,
        keys,
        missing,
    })
}