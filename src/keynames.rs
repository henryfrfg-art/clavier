/// Noms des codes USB HID (noms QWERTY, comme dans la norme USB).
fn name(code: u8) -> Option<String> {
    if crate::kbd::azerty() {
        let fr = match code {
            0x04 => "Q", 0x14 => "A", 0x1A => "Z", 0x1D => "W", 0x10 => ", ?",
            0x33 => "M", 0x36 => "; .", 0x37 => ": /", 0x38 => "! §",
            _ => "",
        };
        if !fr.is_empty() {
            return Some(fr.to_string());
        }
    }
    let s = match code {
        0x04..=0x1D => return Some(((b'A' + code - 0x04) as char).to_string()),
        0x1E..=0x26 => return Some(((b'1' + code - 0x1E) as char).to_string()),
        0x27 => "0",
        0x28 => "Entrée",
        0x29 => "Échap",
        0x2A => "Retour arr.",
        0x2B => "Tab",
        0x2C => "Espace",
        0x2D => "- _",
        0x2E => "= +",
        0x2F => "[ {",
        0x30 => "] }",
        0x31 => "\\ |",
        0x32 => "# ~",
        0x33 => "; :",
        0x34 => "' \"",
        0x35 => "` ~",
        0x36 => ", <",
        0x37 => ". >",
        0x38 => "/ ?",
        0x39 => "Verr Maj",
        0x3A..=0x45 => return Some(format!("F{}", code - 0x39)),
        0x46 => "Impr écran",
        0x47 => "Arrêt défil",
        0x48 => "Pause",
        0x49 => "Inser",
        0x4A => "Début",
        0x4B => "Page préc.",
        0x4C => "Suppr",
        0x4D => "Fin",
        0x4E => "Page suiv.",
        0x4F => "Flèche →",
        0x50 => "Flèche ←",
        0x51 => "Flèche ↓",
        0x52 => "Flèche ↑",
        0x53 => "Verr Num",
        0x64 => "< > (ISO)",
        0x68..=0x73 => return Some(format!("F{}", code - 0x68 + 13)),
        _ => return None,
    };
    Some(s.to_string())
}

/// Liste des cibles proposées dans le menu.
pub fn all() -> Vec<(u8, String)> {
    (0x04u8..=0x73).filter_map(|c| name(c).map(|n| (c, n))).collect()
}

/// Texte pour un code (0 = touche d'origine).
pub fn label(code: u8) -> String {
    if code == 0 {
        "Défaut".to_string()
    } else {
        name(code).unwrap_or_else(|| format!("0x{code:02x}"))
    }
}