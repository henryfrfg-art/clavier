use crate::lighting::{self, Light, Target};
use crate::socd;
use crate::{deadband, protocol, remap};
use std::fs;
use std::time::{SystemTime, UNIX_EPOCH};

const DIR: &str = "backups";

struct Backup {
    profile: u8,
    keys: Vec<((u8, u8), protocol::KeySetting)>,
    remap: Vec<u8>,
    deadband: Option<Vec<u8>>,
    light: Option<Vec<u8>>,
    ambient: Option<Vec<u8>>,
    socd: Option<Vec<u8>>,
}

fn extras(b: &Backup) -> [(&'static str, &Option<Vec<u8>>); 3] {
    [("light", &b.light), ("ambient", &b.ambient), ("socd", &b.socd)]
}

fn restore_light(t: Target, profile: u8, saved: &Option<Vec<u8>>, name: &str) -> String {
    let Some(raw) = saved.as_ref().and_then(|v| <[u8; 12]>::try_from(v.as_slice()).ok()) else {
        return format!("{name} absent de la sauvegarde");
    };
    let res = lighting::read(t)
        .and_then(|(_, cur)| lighting::set(t, profile, cur, Light::from_raw(raw)));
    match res {
        Ok(()) => format!("{name} restauré"),
        Err(e) => format!("ERREUR {name} : {e}"),
    }
}

fn restore_socd(profile: u8, saved: &Option<Vec<u8>>) -> String {
    let Some(new) = saved.as_ref().and_then(|v| socd::Config::unpack(v)) else {
        return "SOCD absent de la sauvegarde".to_string();
    };
    match socd::read().and_then(|(_, cur)| socd::set(profile, &cur, &new)) {
        Ok(()) => "SOCD restauré".to_string(),
        Err(e) => format!("ERREUR SOCD : {e}"),
    }
}

fn to_hex(b: &[u8]) -> String {
    b.iter().map(|x| format!("{:02x}", x)).collect()
}

fn from_hex(h: &str) -> Result<Vec<u8>, String> {
    let h = h.trim();
    if h.len() % 2 != 0 {
        return Err("bloc hexadécimal invalide".into());
    }
    let mut v = Vec::new();
    for i in (0..h.len()).step_by(2) {
        v.push(
            u8::from_str_radix(&h[i..i + 2], 16)
                .map_err(|_| "bloc hexadécimal invalide".to_string())?,
        );
    }
    Ok(v)
}

fn to_text(b: &Backup) -> String {
    let mut s = String::from("WRAITH-W60-BACKUP v1\n");
    s.push_str(&format!("profile={}\n", b.profile));
    for ((l, c), k) in &b.keys {
        s.push_str(&format!(
            "key {} {} {} {} {} {} {}\n",
            l, c, k.mode, k.v[0], k.v[1], k.v[2], k.v[3]
        ));
    }
    s.push_str(&format!("remap={}\n", to_hex(&b.remap)));
    if let Some(d) = &b.deadband {
        s.push_str(&format!("deadband={}\n", to_hex(d)));
    }
    for (name, value) in extras(b) {
        if let Some(v) = value {
            s.push_str(&format!("{name}={}\n", to_hex(v)));
        }
    }
    s
}

fn load(path: &str) -> Result<Backup, String> {
    let txt = fs::read_to_string(path).map_err(|e| format!("lecture fichier: {e}"))?;
    let mut lines = txt.lines();
    if lines.next() != Some("WRAITH-W60-BACKUP v1") {
        return Err("fichier de sauvegarde non reconnu".into());
    }
    let mut profile = 0u8;
    let mut keys = Vec::new();
    let mut blk = Vec::new();
    let mut db: Option<Vec<u8>> = None;
    let (mut light, mut ambient, mut sc) = (None, None, None);
    for line in lines {
        if let Some(p) = line.strip_prefix("profile=") {
            profile = p.trim().parse().map_err(|_| "profil illisible".to_string())?;
        } else if let Some(k) = line.strip_prefix("key ") {
            let n: Vec<u8> = k
                .split_whitespace()
                .map(|x| x.parse::<u8>().map_err(|_| "ligne touche invalide".to_string()))
                .collect::<Result<_, _>>()?;
            if n.len() != 7 {
                return Err("ligne touche invalide".into());
            }
            keys.push((
                (n[0], n[1]),
                protocol::KeySetting { mode: n[2], v: [n[3], n[4], n[5], n[6]] },
            ));
        } else if let Some(h) = line.strip_prefix("remap=") {
            blk = from_hex(h)?;
        } else if let Some(h) = line.strip_prefix("deadband=") {
            db = Some(from_hex(h)?);
        } else if let Some(h) = line.strip_prefix("light=") {
            light = Some(from_hex(h)?);
        } else if let Some(h) = line.strip_prefix("ambient=") {
            ambient = Some(from_hex(h)?);
        } else if let Some(h) = line.strip_prefix("socd=") {
            sc = Some(from_hex(h)?);
        }
    }
    if !(1..=4).contains(&profile) {
        return Err("profil invalide dans le fichier".into());
    }
    if keys.len() != 61 {
        return Err(format!("{} touches au lieu de 61", keys.len()));
    }
    if blk.len() != 528 {
        return Err(format!("bloc remap de {} octets au lieu de 528", blk.len()));
    }
    if let Some(d) = &db {
        if d.len() != 264 {
            return Err(format!("bloc dead band de {} octets au lieu de 264", d.len()));
        }
    }
    Ok(Backup { profile, keys, remap: blk, deadband: db, light, ambient, socd: sc })
}

/// Sauvegarde du profil 1 avant sa première modification de la session.
pub fn auto_p1() -> Result<String, String> {
    static DONE: std::sync::Mutex<bool> = std::sync::Mutex::new(false);
    let mut done = DONE.lock().map_err(|_| "verrou".to_string())?;
    if *done {
        return Ok(String::new());
    }
    let path = export()?;
    *done = true;
    Ok(format!(" Sauvegarde auto : {path}"))
}

/// Sauvegarde le profil actif. Retourne le chemin du fichier.
pub fn export() -> Result<String, String> {
    let snap = protocol::read_all()?;
    if !snap.missing.is_empty() {
        return Err(format!(
            "{} touche(s) illisible(s) : sauvegarde annulée",
            snap.missing.len()
        ));
    }
    let (p, blk) = remap::export()?;
    let (pd, dbk) = deadband::export()?;
    if p != snap.profile || pd != snap.profile {
        return Err("le profil a changé pendant la sauvegarde : recommence".into());
    }
    let (pl, light) = lighting::read(Target::Keyboard)?;
    let (pa, ambient) = lighting::read(Target::Ambient)?;
    let (ps, sc) = socd::read()?;
    if pl != p || pa != p || ps != p {
        return Err("le profil a changé pendant la sauvegarde : recommence".into());
    }
    let b = Backup {
        profile: p,
        keys: snap.keys,
        remap: blk,
        deadband: Some(dbk),
        light: Some(light.raw().to_vec()),
        ambient: Some(ambient.raw().to_vec()),
        socd: Some(sc.pack()).filter(|_| sc.writable),
    };
    fs::create_dir_all(DIR).map_err(|e| format!("création dossier: {e}"))?;
    let ts = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);
    let path = format!("{DIR}/profil{p}_{ts}.txt");
    fs::write(&path, to_text(&b)).map_err(|e| format!("écriture fichier: {e}"))?;
    // Vérification : le fichier doit se relire à l'identique.
    let back = load(&path)?;
    if back.keys != b.keys
        || back.remap != b.remap
        || back.deadband != b.deadband
        || back.profile != b.profile
        || back.light != b.light
        || back.ambient != b.ambient
        || back.socd != b.socd
    {
        return Err("le fichier relu ne correspond pas : sauvegarde invalide".into());
    }
    Ok(path)
}

/// Profil reçu d'un ami : seuls l'actionnement et le rapid trigger sont appliqués,
/// car ce sont les valeurs dont les limites sont contrôlées avant écriture.
pub fn import(text: &str) -> Result<String, String> {
    if text.len() > 64_000 {
        return Err("fichier trop gros pour être un profil".into());
    }
    fs::create_dir_all(DIR).map_err(|e| format!("création dossier: {e}"))?;
    let tmp = format!("{DIR}/import.tmp");
    fs::write(&tmp, text).map_err(|e| format!("écriture fichier: {e}"))?;
    let b = load(&tmp)?;
    let cur = protocol::read_all()?;
    if cur.profile == 1 {
        return Err("choisis d'abord le profil 2, 3 ou 4".into());
    }
    if !cur.missing.is_empty() {
        return Err("lecture du clavier incomplète : import annulé".into());
    }
    let changes: Vec<protocol::Change> = b
        .keys
        .iter()
        .filter_map(|(k, new)| {
            let old = cur.keys.iter().find(|x| x.0 == *k)?.1;
            if old != *new { Some((*k, old, *new)) } else { None }
        })
        .collect();
    if changes.is_empty() {
        return Ok("Le profil est déjà identique, rien écrit.".into());
    }
    export()?; // copie de l'ancien réglage, pour pouvoir revenir en arrière
    protocol::set_keys(cur.profile, &changes)?;
    Ok(format!("{} touche(s) importée(s) sur le profil {}.", changes.len(), cur.profile))
}

/// Liste des sauvegardes, la plus récente en premier.
pub fn list() -> Vec<String> {
    let mut v: Vec<(SystemTime, String)> = Vec::new();
    if let Ok(rd) = fs::read_dir(DIR) {
        for e in rd.flatten() {
            let p = e.path();
            if p.extension().and_then(|x| x.to_str()) == Some("txt") {
                let t = e.metadata().and_then(|m| m.modified()).unwrap_or(UNIX_EPOCH);
                v.push((t, p.to_string_lossy().replace('\\', "/")));
            }
        }
    }
    v.sort_by(|a, b| b.0.cmp(&a.0));
    v.into_iter().map(|x| x.1).collect()
}

/// Restaure une sauvegarde (profil actif = profil du fichier, jamais le profil 1).
pub fn restore(path: &str) -> Result<String, String> {
    let b = load(path)?;
    if b.profile == 1 {
        return Err("restauration sur le profil 1 refusée pour l'instant".into());
    }
    let cur = protocol::read_all()?;
    if cur.profile != b.profile {
        return Err(format!(
            "le profil actif est {}, la sauvegarde est celle du profil {} : change de profil d'abord",
            cur.profile, b.profile
        ));
    }
    if !cur.missing.is_empty() {
        return Err("lecture du clavier incomplète : restauration annulée".into());
    }
    let changes: Vec<protocol::Change> = b
        .keys
        .iter()
        .filter_map(|(k, new)| {
            let old = cur.keys.iter().find(|x| x.0 == *k)?.1;
            if old != *new { Some((*k, old, *new)) } else { None }
        })
        .collect();
    let n = changes.len();
    if n > 0 {
        protocol::set_keys(b.profile, &changes)?;
    }
    let r = remap::restore(b.profile, &b.remap)?;
    let d = match &b.deadband {
        Some(blk) => deadband::restore(b.profile, blk)?,
        None => "dead band absent de cette sauvegarde (ancien format), non touché".to_string(),
    };
    let lk = restore_light(Target::Keyboard, b.profile, &b.light, "éclairage clavier");
    let la = restore_light(Target::Ambient, b.profile, &b.ambient, "éclairage ambiant");
    let s = restore_socd(b.profile, &b.socd);
    Ok(format!(
        "profil {} : {} touche(s) d'actuation restaurée(s) ; {} ; {} ; {} ; {} ; {}",
        b.profile, n, r, d, lk, la, s
    ))
}