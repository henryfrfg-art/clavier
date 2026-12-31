//! Disposition physique du W60 (61 touches). l/c = rangée/colonne du protocole, w = largeur en unités.
//! Les noms sont les noms USB (QWERTY), comme sur le site.

pub struct KeyDef {
    pub l: u8,
    pub c: u8,
    pub w: f32,
    pub name: &'static str,
}

const fn k(l: u8, c: u8, w: f32, name: &'static str) -> KeyDef {
    KeyDef { l, c, w, name }
}

static ROW1: [KeyDef; 14] = [
    k(1, 0, 1.0, "Esc"),
    k(1, 1, 1.0, "1!"),
    k(1, 2, 1.0, "2@"),
    k(1, 3, 1.0, "3#"),
    k(1, 4, 1.0, "4$"),
    k(1, 5, 1.0, "5%"),
    k(1, 6, 1.0, "6^"),
    k(1, 7, 1.0, "7&"),
    k(1, 8, 1.0, "8*"),
    k(1, 9, 1.0, "9("),
    k(1, 10, 1.0, "0)"),
    k(1, 11, 1.0, "-_"),
    k(1, 12, 1.0, "=+"),
    k(1, 14, 2.0, "Back"),
];

static ROW2: [KeyDef; 14] = [
    k(2, 0, 1.5, "Tab"),
    k(2, 1, 1.0, "Q"),
    k(2, 2, 1.0, "W"),
    k(2, 3, 1.0, "E"),
    k(2, 4, 1.0, "R"),
    k(2, 5, 1.0, "T"),
    k(2, 6, 1.0, "Y"),
    k(2, 7, 1.0, "U"),
    k(2, 8, 1.0, "I"),
    k(2, 9, 1.0, "O"),
    k(2, 10, 1.0, "P"),
    k(2, 11, 1.0, "[{"),
    k(2, 12, 1.0, "]}"),
    k(2, 14, 1.5, "\\|"),
];

static ROW3: [KeyDef; 13] = [
    k(3, 0, 1.75, "Caps"),
    k(3, 2, 1.0, "A"),
    k(3, 3, 1.0, "S"),
    k(3, 4, 1.0, "D"),
    k(3, 5, 1.0, "F"),
    k(3, 6, 1.0, "G"),
    k(3, 7, 1.0, "H"),
    k(3, 8, 1.0, "J"),
    k(3, 9, 1.0, "K"),
    k(3, 10, 1.0, "L"),
    k(3, 11, 1.0, ";:"),
    k(3, 12, 1.0, "'\""),
    k(3, 14, 2.25, "Enter"),
];

static ROW4: [KeyDef; 12] = [
    k(4, 0, 2.25, "L-Shift"),
    k(4, 2, 1.0, "Z"),
    k(4, 3, 1.0, "X"),
    k(4, 4, 1.0, "C"),
    k(4, 5, 1.0, "V"),
    k(4, 6, 1.0, "B"),
    k(4, 7, 1.0, "N"),
    k(4, 8, 1.0, "M"),
    k(4, 9, 1.0, ",<"),
    k(4, 10, 1.0, ".>"),
    k(4, 11, 1.0, "/?"),
    k(4, 12, 2.75, "R-Shift"),
];

static ROW5: [KeyDef; 8] = [
    k(5, 0, 1.25, "L-Ctrl"),
    k(5, 1, 1.25, "L-Win"),
    k(5, 2, 1.25, "L-Alt"),
    k(5, 6, 6.25, "Space"),
    k(5, 9, 1.25, "R-Alt"),
    k(5, 10, 1.25, "Menu"),
    k(5, 11, 1.25, "R-Ctrl"),
    k(5, 12, 1.25, "Fn"),
];

pub static ROWS: [&[KeyDef]; 5] = [&ROW1, &ROW2, &ROW3, &ROW4, &ROW5];

pub fn name(l: u8, c: u8) -> &'static str {
    for row in ROWS.iter() {
        for key in row.iter() {
            if key.l == l && key.c == c {
                return key.name;
            }
        }
    }
    "?"
}

// Affichage AZERTY : seuls les noms changent, pas ce que tape le clavier.
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Once;

static AZERTY: AtomicBool = AtomicBool::new(false);
static LOADED: Once = Once::new();
const FILE: &str = "clavier.txt";

pub fn azerty() -> bool {
    LOADED.call_once(|| {
        let txt = std::fs::read_to_string(FILE).unwrap_or_default();
        AZERTY.store(txt.trim() == "azerty", Ordering::Relaxed);
    });
    AZERTY.load(Ordering::Relaxed)
}

pub fn set_azerty(on: bool) {
    azerty();
    AZERTY.store(on, Ordering::Relaxed);
    let _ = std::fs::write(FILE, if on { "azerty" } else { "qwerty" });
}

/// Nom affiché d'une touche selon la disposition choisie.
pub fn shown(name: &'static str) -> &'static str {
    if !azerty() {
        return name;
    }
    match name {
        "1!" => "1&", "2@" => "2é", "3#" => "3\"", "4$" => "4'", "5%" => "5(",
        "6^" => "6-", "7&" => "7è", "8*" => "8_", "9(" => "9ç", "0)" => "0à",
        "-_" => ")°", "Q" => "A", "W" => "Z", "[{" => "^¨", "]}" => "$£",
        "A" => "Q", ";:" => "M", "'\"" => "ù%", "\\|" => "*µ",
        "Z" => "W", "M" => ",?", ",<" => ";.", ".>" => ":/", "/?" => "!§",
        other => other,
    }
}
