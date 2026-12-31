//! Éclairage clavier (commande 07) et lumière ambiante (commande 08).
//! Lecture  : <id> 01 -> <id> 00 00 00 0c [12 octets]
//! Écriture : <id> 00 00 00 0e [12 octets]
//! Les 12 octets (data[5..=16]) :
//!   [0] effet   [1] luminosité 0..4 (site : 1..5)   [2] vitesse 0..4 (site : 1..5)
//!   [3..6] couleur RVB   [6..10] options d'effet (direction...) non décodées
//!   [10] inconnu   [11] extinction (1 = éteint)
//! Changement d'effet du clavier : le site envoie d'abord 17 00 00 00 02 (ack 17 ...).

use crate::protocol::{PID, USAGE, USAGE_PAGE, VID};
use hidapi::{HidApi, HidDevice};
use std::time::{Duration, Instant};

pub const MAX_LEVEL: u8 = 4;
pub const AMBIENT_OFF: u8 = 0x05;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Target {
    Keyboard,
    Ambient,
}

impl Target {
    fn id(self) -> u8 {
        match self {
            Target::Keyboard => 0x07,
            Target::Ambient => 0x08,
        }
    }
}

pub struct Effect {
    pub code: u8,
    pub name: &'static str,
    /// L'effet utilise le réglage de vitesse.
    pub speed: bool,
    /// L'effet a une option de direction (non gérée pour l'instant).
    pub dir: bool,
    /// Valeurs par défaut des octets d'options, comme les envoie le site.
    opts: [u8; 4],
}

const fn eff(code: u8, name: &'static str, speed: bool, dir: bool, opts: [u8; 4]) -> Effect {
    Effect {
        code,
        name,
        speed,
        dir,
        opts,
    }
}

static KB_EFFECTS: [Effect; 15] = [
    eff(0x02, "Wave", true, true, [0, 0xff, 0, 0]),
    eff(0x03, "Neon", true, false, [0, 0, 0, 0]),
    eff(0x09, "Stars", true, false, [0, 0, 0, 0]),
    eff(0x04, "Radar", true, true, [0, 0, 0, 0]),
    eff(0x00, "Static", false, false, [0, 0, 0, 0]),
    eff(0x07, "Aurora", true, true, [0, 0, 0, 4]),
    eff(0x08, "Ripple", true, false, [0, 0, 0, 0]),
    eff(0x0f, "Marquee", true, true, [0, 0, 0, 0]),
    eff(0x01, "Breathing", true, false, [0, 0, 0, 0]),
    eff(0x0b, "Crosshair", true, false, [0, 0, 0, 0]),
    eff(0x10, "Fireworks", true, false, [0, 0, 0, 0]),
    eff(0x0e, "Auto Ripple", true, false, [0, 0, 0, 0]),
    eff(0x0c, "Speed Response", false, true, [0, 0, 0, 2]),
    eff(0x06, "Single Key Light", true, false, [0, 0, 0, 0]),
    eff(0x0a, "Custom", false, false, [0, 0, 0, 0]),
];

static AMB_EFFECTS: [Effect; 5] = [
    eff(0x02, "Wave", true, false, [0, 0, 0, 0]),
    eff(0x04, "Neon", true, false, [0, 0xff, 0, 0]),
    eff(0x00, "Static", false, false, [0, 0, 0, 0]),
    eff(0x01, "Breathing", true, false, [0, 0, 0, 0]),
    eff(AMBIENT_OFF, "Off", false, false, [0, 0, 0, 0]),
];

/// Sens possibles d'un effet du clavier : (valeur de data[14], nom).
pub fn directions(t: Target, code: u8) -> &'static [(u8, &'static str)] {
    if t != Target::Keyboard {
        return &[];
    }
    match code {
        0x02 => &[(0, "Gauche"), (1, "Droite"), (2, "Haut"), (3, "Bas"), (5, "Intérieur"), (4, "Extérieur")],
        0x04 => &[(0, "Rotation vers la gauche"), (1, "Rotation vers la droite")],
        0x07 => &[(5, "Intérieur"), (4, "Extérieur")],
        0x0f => &[(0, "Gauche"), (1, "Droite")],
        0x0c => &[(3, "Bas"), (2, "Haut")],
        _ => &[],
    }
}

pub fn effects(t: Target) -> &'static [Effect] {
    match t {
        Target::Keyboard => &KB_EFFECTS,
        Target::Ambient => &AMB_EFFECTS,
    }
}

pub fn find(t: Target, code: u8) -> Option<&'static Effect> {
    effects(t).iter().find(|e| e.code == code)
}

pub fn effect_name(t: Target, code: u8) -> String {
    match find(t, code) {
        Some(e) => e.name.to_string(),
        None => format!("effet n°{code} (non identifié)"),
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Light {
    raw: [u8; 12],
}

impl Light {
    /// Les 12 octets bruts (pour les sauvegardes).
    pub fn raw(&self) -> [u8; 12] {
        self.raw
    }
    pub fn from_raw(raw: [u8; 12]) -> Light {
        Light { raw }
    }
    pub fn effect(&self) -> u8 {
        self.raw[0]
    }
    pub fn brightness(&self) -> u8 {
        self.raw[1]
    }
    pub fn speed(&self) -> u8 {
        self.raw[2]
    }
    pub fn dir(&self) -> u8 {
        self.raw[9]
    }
    pub fn with_dir(&self, dir: u8) -> Light {
        let mut r = self.raw;
        r[9] = dir;
        Light { raw: r }
    }
    pub fn rgb(&self) -> [u8; 3] {
        [self.raw[3], self.raw[4], self.raw[5]]
    }
    pub fn on(&self) -> bool {
        self.raw[11] == 0
    }
    /// Format connu : on accepte d'écrire seulement dans ce cas.
    pub fn writable(&self) -> bool {
        self.raw[1] <= MAX_LEVEL && self.raw[2] <= MAX_LEVEL && self.raw[11] <= 1
    }
    pub fn with_levels(&self, brightness: u8, speed: u8) -> Light {
        let mut r = self.raw;
        r[1] = brightness.min(MAX_LEVEL);
        r[2] = speed.min(MAX_LEVEL);
        Light { raw: r }
    }
    pub fn with_color(&self, rgb: [u8; 3]) -> Light {
        let mut r = self.raw;
        r[3] = rgb[0];
        r[4] = rgb[1];
        r[5] = rgb[2];
        Light { raw: r }
    }
    pub fn with_power(&self, on: bool) -> Light {
        let mut r = self.raw;
        r[11] = if on { 0 } else { 1 };
        Light { raw: r }
    }
    /// Change l'effet et remet les options à leurs valeurs par défaut (comme le site).
    pub fn with_effect(&self, t: Target, code: u8) -> Light {
        let mut r = self.raw;
        r[0] = code;
        if let Some(e) = find(t, code) {
            r[6..10].copy_from_slice(&e.opts);
        }
        if t == Target::Ambient {
            r[11] = if code == AMBIENT_OFF { 1 } else { 0 };
        }
        Light { raw: r }
    }
    /// Comparaison des champs essentiels (utilisée quand l'effet change).
    fn core_eq(&self, o: &Light) -> bool {
        self.raw[0] == o.raw[0]
            && self.raw[1] == o.raw[1]
            && self.raw[2] == o.raw[2]
            && self.raw[9] == o.raw[9]
            && self.raw[11] == o.raw[11]
    }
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

fn read_light(dev: &HidDevice, t: Target) -> Option<Light> {
    let mut b = [0u8; 64];
    b[0] = 1;
    b[1] = t.id();
    b[2] = 0x01;
    dev.write(&b).ok()?;
    let start = Instant::now();
    while start.elapsed() < Duration::from_millis(500) {
        let mut x = [0u8; 64];
        let n = dev.read_timeout(&mut x, 50).unwrap_or(0);
        if n >= 18 && x[1] == t.id() && x[2] == 0x00 && x[5] == 0x0c {
            let mut raw = [0u8; 12];
            raw.copy_from_slice(&x[6..18]);
            return Some(Light { raw });
        }
    }
    None
}

fn read_retry(dev: &HidDevice, t: Target) -> Option<Light> {
    read_light(dev, t).or_else(|| read_light(dev, t))
}

/// Commande préparatoire du site avant un changement d'effet du clavier.
fn send_reset(dev: &HidDevice) -> bool {
    let mut b = [0u8; 64];
    b[0] = 1;
    b[1] = 0x17;
    b[5] = 0x02;
    if dev.write(&b).is_err() {
        return false;
    }
    let start = Instant::now();
    while start.elapsed() < Duration::from_millis(500) {
        let mut x = [0u8; 64];
        let n = dev.read_timeout(&mut x, 50).unwrap_or(0);
        if n >= 6 && x[1] == 0x17 {
            return true;
        }
    }
    false
}

fn write_light(dev: &HidDevice, t: Target, l: &Light, reset: bool) -> bool {
    if reset {
        if !send_reset(dev) {
            return false;
        }
        std::thread::sleep(Duration::from_millis(20));
    }
    let mut b = [0u8; 64];
    b[0] = 1;
    b[1] = t.id();
    b[5] = 0x0e;
    b[6..18].copy_from_slice(&l.raw);
    dev.write(&b).is_ok()
}

/// Lecture seule : (profil actif, éclairage).
pub fn read(t: Target) -> Result<(u8, Light), String> {
    let (_api, dev) = open()?;
    drain(&dev);
    let p = read_profile(&dev).ok_or("Profil actif illisible.")?;
    let l = read_retry(&dev, t).ok_or("Lecture de l'éclairage impossible.")?;
    if read_profile(&dev) != Some(p) {
        return Err("Le profil a changé pendant la lecture.".to_string());
    }
    Ok((p, l))
}

/// Écrit `new` à la place de `expected`, avec garde-fous :
/// profil et éclairage relus avant, relecture complète après, retour arrière si écart.
pub fn set(t: Target, profile: u8, expected: Light, new: Light) -> Result<(), String> {
    if !expected.writable() || !new.writable() {
        return Err("Format d'éclairage inattendu : écriture refusée.".to_string());
    }
    let (_api, dev) = open()?;
    drain(&dev);
    let p = read_profile(&dev).ok_or("Profil actif illisible : écriture annulée.")?;
    if p != profile {
        return Err(format!(
            "Le profil actif est {p}, pas {profile} : écriture annulée."
        ));
    }
    let before =
        read_retry(&dev, t).ok_or("Lecture de l'éclairage impossible : écriture annulée.")?;
    if before != expected {
        return Err("L'éclairage a changé depuis l'affichage : écriture annulée. Relis-le.".to_string());
    }
    if before == new {
        return Ok(());
    }
    let effect_change = before.effect() != new.effect();
    let reset = t == Target::Keyboard && effect_change;

    let sent = write_light(&dev, t, &new, reset);
    // Relecture rapprochée : on s'arrête dès que le clavier confirme.
    let mut after = None;
    for _ in 0..6 {
        std::thread::sleep(Duration::from_millis(25));
        drain(&dev);
        after = read_retry(&dev, t);
        let done = after.as_ref().is_some_and(|a| if effect_change { a.core_eq(&new) } else { *a == new });
        if done {
            break;
        }
    }
    let p2 = read_profile(&dev);
    let ok = match &after {
        Some(a) => {
            if effect_change {
                a.core_eq(&new)
            } else {
                *a == new
            }
        }
        None => false,
    };
    if sent && ok && p2 == Some(profile) {
        return Ok(());
    }
    if p2 == Some(profile) {
        let _ = write_light(&dev, t, &before, reset);
        std::thread::sleep(Duration::from_millis(150));
        drain(&dev);
        let back = read_retry(&dev, t);
        let restored = match &back {
            Some(b) => {
                if effect_change {
                    b.core_eq(&before)
                } else {
                    *b == before
                }
            }
            None => false,
        };
        return Err(format!(
            "Écriture non confirmée. Retour arrière : {}.",
            if restored {
                "RÉUSSI, éclairage d'origine retrouvé"
            } else {
                "INCOMPLET, relis l'éclairage"
            }
        ));
    }
    Err(format!(
        "Le profil a changé pendant l'écriture (lu : {p2:?}). Relis l'éclairage."
    ))
}