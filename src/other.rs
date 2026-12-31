//! Page "Autre" : verrouillages Windows et mode 6 Key / N Key.
//! Lecture  : 01 -> 01 00 00 00 12 ... ; data[20] = bits, data[22] = 6 Key
//!            bits : 0x01 Windows, 0x02 Shift+Tab, 0x04 Alt+F4, 0x08 Alt+Tab
//! Écriture : 14 00 00 00 01, état complet : data[12] Windows, [13] Shift+Tab,
//!            [14] Alt+F4, [15] Alt+Tab, [18] 6 Key

use crate::protocol::{PID, USAGE, USAGE_PAGE, VID};
use hidapi::{HidApi, HidDevice};
use std::time::{Duration, Instant};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct State {
    pub win: bool,
    pub shift_tab: bool,
    pub alt_f4: bool,
    pub alt_tab: bool,
    pub six_key: bool,
}

fn open() -> Result<(HidApi, HidDevice), String> {
    let api = HidApi::new().map_err(|e| format!("Erreur HID : {e}"))?;
    let dev = api
        .device_list()
        .find(|d| {
            d.vendor_id() == VID
                && d.product_id() == PID
                && d.usage_page() == USAGE_PAGE
                && d.usage() == USAGE
        })
        .ok_or_else(|| "Clavier non détecté".to_string())?
        .open_device(&api)
        .map_err(|e| format!("Ouverture impossible : {e}"))?;
    Ok((api, dev))
}

fn drain(dev: &HidDevice) {
    let mut junk = [0u8; 64];
    while dev.read_timeout(&mut junk, 10).unwrap_or(0) > 0 {}
}

fn ask(dev: &HidDevice, cmd: &[u8; 64], ok: impl Fn(&[u8; 64]) -> bool) -> Option<[u8; 64]> {
    drain(dev);
    dev.write(cmd).ok()?;
    let t = Instant::now();
    while t.elapsed() < Duration::from_millis(500) {
        let mut x = [0u8; 64];
        let n = dev.read_timeout(&mut x, 50).unwrap_or(0);
        if n >= 24 && ok(&x) {
            return Some(x);
        }
    }
    None
}

fn read_profile(dev: &HidDevice) -> Option<u8> {
    let mut b = [0u8; 64];
    b[0] = 1;
    b[1] = 0x21;
    b[6] = 0x11;
    let x = ask(dev, &b, |x| x[1] == 0x21 && x[5] == 0x03 && x[6] == 0x11)?;
    Some(x[7]).filter(|p| (1..=4).contains(p))
}

fn read_state(dev: &HidDevice) -> Option<State> {
    let mut b = [0u8; 64];
    b[0] = 1;
    b[1] = 0x01;
    let x = ask(dev, &b, |x| x[1] == 0x01 && x[5] == 0x12)?;
    let (bits, six) = (x[21], x[23]);
    if bits > 0x0f || six > 1 {
        return None;
    }
    Some(State {
        win: bits & 0x01 != 0,
        shift_tab: bits & 0x02 != 0,
        alt_f4: bits & 0x04 != 0,
        alt_tab: bits & 0x08 != 0,
        six_key: six == 1,
    })
}

fn write_state(dev: &HidDevice, s: &State) -> bool {
    let mut b = [0u8; 64];
    b[0] = 1;
    b[1] = 0x14;
    b[5] = 0x01;
    b[13] = s.win as u8;
    b[14] = s.shift_tab as u8;
    b[15] = s.alt_f4 as u8;
    b[16] = s.alt_tab as u8;
    b[19] = s.six_key as u8;
    let sent = dev.write(&b).is_ok();
    std::thread::sleep(Duration::from_millis(200));
    sent
}

/// Lecture seule : (profil actif, état).
pub fn read() -> Result<(u8, State), String> {
    let (_api, dev) = open()?;
    let p = read_profile(&dev).ok_or("Profil actif illisible.")?;
    let s = read_state(&dev).ok_or("État illisible ou format inattendu.")?;
    Ok((p, s))
}

/// Relit avant, vérifie après, revient en arrière si écart.
pub fn set(profile: u8, expected: State, new: State) -> Result<(), String> {
    let (_api, dev) = open()?;
    if read_profile(&dev) != Some(profile) {
        return Err("Profil différent ou illisible : écriture annulée.".to_string());
    }
    if read_state(&dev) != Some(expected) {
        return Err("L'état a changé depuis l'affichage : écriture annulée.".to_string());
    }
    let sent = write_state(&dev, &new);
    if sent && read_state(&dev) == Some(new) && read_profile(&dev) == Some(profile) {
        return Ok(());
    }
    if read_profile(&dev) != Some(profile) {
        return Err("Le profil a changé pendant l'écriture : relis l'état.".to_string());
    }
    write_state(&dev, &expected);
    Err(if read_state(&dev) == Some(expected) {
        "Écriture non confirmée. Retour arrière RÉUSSI.".to_string()
    } else {
        "Écriture non confirmée. Retour arrière INCOMPLET : relis l'état.".to_string()
    })
}
