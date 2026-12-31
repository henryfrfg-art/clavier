use hidapi::{HidApi, HidDevice};
use std::thread::sleep;
use std::time::{Duration, Instant};

const VID: u16 = 0x2e3c;
const PID: u16 = 0xc368;
const USAGE_PAGE: u16 = 0xff1b;
const USAGE: u16 = 0x0091;

/// (Hz, code envoyé au clavier)
pub const RATES: [(u16, u8); 4] = [(1000, 0x01), (2000, 0x02), (4000, 0x04), (8000, 0x08)];

pub fn code_to_hz(code: u8) -> Option<u16> {
    RATES.iter().find(|(_, c)| *c == code).map(|(h, _)| *h)
}

fn open(api: &HidApi) -> Result<HidDevice, String> {
    for d in api.device_list() {
        if d.vendor_id() == VID
            && d.product_id() == PID
            && d.usage_page() == USAGE_PAGE
            && d.usage() == USAGE
        {
            return api.open_path(d.path()).map_err(|e| format!("ouverture: {e}"));
        }
    }
    Err("clavier introuvable (site wraith.software fermé ?)".into())
}

fn read_on(dev: &HidDevice) -> Result<u8, String> {
    let mut b = [0u8; 64];
    b[0] = 0x01;
    b[1] = 0x21;
    b[5] = 0x01;
    b[6] = 0x09;
    dev.write(&b).map_err(|e| format!("écriture: {e}"))?;
    let t0 = Instant::now();
    while t0.elapsed() < Duration::from_millis(1500) {
        let mut r = [0u8; 65];
        let n = dev.read_timeout(&mut r, 200).map_err(|e| format!("lecture: {e}"))?;
        // réponse : 21 00 00 00 02 09 VV 00  (octet 0 = report ID)
        if n >= 8 && r[1] == 0x21 && r[5] == 0x02 && r[6] == 0x09 {
            return Ok(r[7]);
        }
    }
    Err("pas de réponse du clavier".into())
}

/// Lecture seule de la valeur courante (code brut).
pub fn read_rate() -> Result<u8, String> {
    let api = HidApi::new().map_err(|e| e.to_string())?;
    let dev = open(&api)?;
    read_on(&dev)
}

fn write_on(dev: &HidDevice, code: u8) -> Result<(), String> {
    if !RATES.iter().any(|(_, c)| *c == code) {
        return Err("valeur refusée".into());
    }
    let mut b = [0u8; 64];
    b[0] = 0x01;
    b[1] = 0x21;
    b[6] = 0x09;
    b[7] = 0x01;
    b[8] = code;
    dev.write(&b).map_err(|e| format!("écriture: {e}"))?;
    Ok(())
}

/// Attend que le clavier réapparaisse et renvoie la valeur lue (max ~25 s).
fn wait_and_read(progress: &dyn Fn(String)) -> Result<u8, String> {
    let t0 = Instant::now();
    sleep(Duration::from_secs(2));
    while t0.elapsed() < Duration::from_secs(25) {
        progress(format!("Attente de la reconnexion… {} s", t0.elapsed().as_secs()));
        if let Ok(v) = read_rate() {
            return Ok(v);
        }
        sleep(Duration::from_millis(700));
    }
    Err("le clavier n'est pas revenu en 25 s".into())
}

/// Change le polling rate, attend la reconnexion, relit, vérifie.
/// En cas d'écart : tente de remettre l'ancienne valeur.
pub fn change(target: u8, progress: &dyn Fn(String)) -> Result<u8, String> {
    let old = read_rate()?;
    if old == target {
        return Ok(old);
    }
    progress("Envoi…".into());
    {
        let api = HidApi::new().map_err(|e| e.to_string())?;
        let dev = open(&api)?;
        write_on(&dev, target)?;
        // l'ack peut ne pas arriver si le clavier se déconnecte déjà
        let mut r = [0u8; 65];
        let _ = dev.read_timeout(&mut r, 500);
    }
    let now = wait_and_read(progress)?;
    if now == target {
        return Ok(now);
    }
    progress("Valeur inattendue, retour à l'ancienne valeur…".into());
    {
        let api = HidApi::new().map_err(|e| e.to_string())?;
        let dev = open(&api)?;
        write_on(&dev, old)?;
    }
    let back = wait_and_read(progress)?;
    Err(format!(
        "écart : attendu {:?} Hz, lu {:?} Hz ; après retour : {:?} Hz",
        code_to_hz(target), code_to_hz(now), code_to_hz(back)
    ))
}