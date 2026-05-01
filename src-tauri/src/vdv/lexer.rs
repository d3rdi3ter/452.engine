// vdv/lexer.rs – VDV451 Format Lexer
//
// VDV451 ist ein qualifiziertes ASCII-Format (Dateiendung .x10).
// Jede Datei beschreibt EINE Tabelle. Der Aufbau ist wie folgt:
//
//   mod;<ModifikationsKennung>
//   src;<Quellekennung>
//   chs;<Zeichensatz>         z.B. ISO8859-1
//   dve;<Versionsinfo>
//   fft;<FreierFeldTyp>       (optional)
//   tbl;<TabellenName>
//   atr;<Attributname1>;<Attributname2>;...
//   frm;<Format1>;<Format2>;...
//   rec;<Wert1>;<Wert2>;...   (Datensatz, beliebig viele)
//   end;<Anzahl rec-Zeilen>
//
// Regeln:
//  - Trennzeichen: Semikolon
//  - Zeichenkodierung: Default ISO-8859-1, steht in chs;
//  - Leere Felder sind erlaubt: ";;" = leeres Feld
//  - Kommentarzeilen beginnen mit % (selten)

use std::collections::HashMap;

/// Mögliche VDV451-Zeilenkennungen (Deskriptoren)
#[derive(Debug, Clone, PartialEq)]
pub enum Descriptor {
    Mod,  // mod; Modifikationskennung
    Src,  // src; Quellekennung
    Chs,  // chs; Zeichensatz
    Dve,  // dve; Dateiversion
    Fft,  // fft; Freier Feldtyp
    Tbl,  // tbl; Tabellenname
    Atr,  // atr; Attributnamen (Spaltendefinition)
    Frm,  // frm; Formate
    Rec,  // rec; Datensatz
    End,  // end; Anzahl Datensätze
    Comment,
    Unknown(String),
}

impl Descriptor {
    fn from_str(s: &str) -> Self {
        match s.to_ascii_lowercase().as_str() {
            "mod" => Self::Mod,
            "src" => Self::Src,
            "chs" => Self::Chs,
            "dve" => Self::Dve,
            "fft" => Self::Fft,
            "tbl" => Self::Tbl,
            "atr" => Self::Atr,
            "frm" => Self::Frm,
            "rec" => Self::Rec,
            "end" => Self::End,
            "%" => Self::Comment,
            other => Self::Unknown(other.to_string()),
        }
    }
}

/// Eine geparste Zeile im VDV451-Format
#[derive(Debug, Clone)]
pub struct LexedLine {
    pub descriptor: Descriptor,
    pub fields: Vec<String>,
}

/// Konvertiert ISO-8859-1 Bytes in einen UTF-8 String.
/// Jedes Byte 0x00–0xFF wird direkt als Unicode-Codepoint gemappt (Latin-1 Supplement).
pub fn latin1_to_utf8(bytes: &[u8]) -> String {
    bytes.iter().map(|&b| b as char).collect()
}

/// Erkennt die Zeichenkodierung aus dem chs;-Feld und gibt true zurück
/// wenn Latin-1 / ISO-8859-1 konvertiert werden muss.
pub fn needs_latin1_conversion(chs: &str) -> bool {
    let lower = chs.to_ascii_lowercase();
    lower.contains("8859") || lower.contains("latin") || lower.contains("iso8859")
}

/// Parst eine einzelne Zeile in Deskriptor + Felder.
/// Berücksichtigt leere Felder zwischen Semikola korrekt.
pub fn lex_line(raw: &str) -> Option<LexedLine> {
    let trimmed = raw.trim_end_matches(['\r', '\n', ' ']);
    if trimmed.is_empty() {
        return None;
    }
    // Kommentarzeilen
    if trimmed.starts_with('%') {
        return Some(LexedLine { descriptor: Descriptor::Comment, fields: vec![] });
    }

    let mut parts = trimmed.splitn(2, ';');
    let desc_str = parts.next()?.trim();
    let rest = parts.next().unwrap_or("");

    let descriptor = Descriptor::from_str(desc_str);

    // Felder durch Semikolon trennen – leere Felder werden als leerer String bewahrt
    let fields: Vec<String> = rest
        .split(';')
        .map(|f| f.trim_end_matches(['\r', '\n']).to_string())
        .collect();

    Some(LexedLine { descriptor, fields })
}

// ─────────────────────────────────────────────────────────────────────────────

/// Repräsentiert eine vollständig geparste VDV451-Datei
#[derive(Debug, Clone)]
pub struct VdvFile {
    /// Originaler Tabellenname (deutsch oder englisch)
    pub table_name: String,
    /// Zeichensatz aus chs;-Feld
    pub charset: String,
    /// Quellkennung aus src;
    pub source: Option<String>,
    /// Modifikationskennung aus mod;
    pub modification: Option<String>,
    /// Spaltenreihenfolge aus atr;
    pub columns: Vec<String>,
    /// Datensätze: Jede Row ist eine Map Spaltenname → Wert
    pub rows: Vec<HashMap<String, String>>,
}

impl VdvFile {
    /// Gibt den Wert einer Spalte in einer bestimmten Zeile zurück
    pub fn get<'a>(&self, row: &'a HashMap<String, String>, col: &str) -> Option<&'a str> {
        row.get(col).map(|s| s.as_str())
    }
}

/// Lexer-Zustandsmaschine für eine VDV451-Datei.
/// Verarbeitet Bytes (wichtig für Latin-1 → UTF-8 Konvertierung).
pub struct Lexer {
    is_latin1: bool,
}

impl Lexer {
    pub fn new() -> Self {
        Self { is_latin1: true } // Defensiver Default: immer Latin-1 annehmen
    }

    /// Liest Rohdaten (Bytes) ein und gibt eine strukturierte VdvFile zurück.
    pub fn parse_bytes(&mut self, raw_bytes: &[u8]) -> Result<VdvFile, String> {
        // Wir lesen zunächst zeilenweise als Latin-1 Strings
        let raw_str = latin1_to_utf8(raw_bytes);
        self.parse_str(&raw_str)
    }

    /// Verarbeitet einen bereits korrekt codierten String.
    pub fn parse_str(&mut self, content: &str) -> Result<VdvFile, String> {
        let mut table_name = String::new();
        let mut charset = "ISO8859-1".to_string();
        let mut source: Option<String> = None;
        let mut modification: Option<String> = None;
        let mut columns: Vec<String> = Vec::new();
        let mut rows: Vec<HashMap<String, String>> = Vec::new();
        let mut expected_count: Option<usize> = None;

        for raw_line in content.lines() {
            let line = match lex_line(raw_line) {
                Some(l) => l,
                None => continue,
            };

            match line.descriptor {
                Descriptor::Comment => continue,

                Descriptor::Chs => {
                    if let Some(chs) = line.fields.first() {
                        charset = chs.trim().to_string();
                        self.is_latin1 = needs_latin1_conversion(&charset);
                    }
                }

                Descriptor::Tbl => {
                    if let Some(name) = line.fields.first() {
                        table_name = name.trim().to_string();
                    }
                }

                Descriptor::Src => {
                    source = line.fields.first().map(|s| s.trim().to_string());
                }

                Descriptor::Mod => {
                    modification = line.fields.first().map(|s| s.trim().to_string());
                }

                Descriptor::Atr => {
                    // Spaltennamen – führende/trailing Leerzeichen entfernen
                    columns = line.fields.iter()
                        .map(|f| f.trim().to_uppercase())
                        .filter(|f| !f.is_empty())
                        .collect();
                }

                Descriptor::Frm => {
                    // Formatdefinitionen – aktuell nur protokolliert, nicht streng geprüft
                }

                Descriptor::Rec => {
                    if columns.is_empty() {
                        return Err(format!(
                            "rec; zeile vor atr; gefunden in Tabelle '{table_name}'"
                        ));
                    }

                    let mut row: HashMap<String, String> = HashMap::with_capacity(columns.len());
                    for (i, col) in columns.iter().enumerate() {
                        let val = line.fields.get(i).map(|s| s.trim().to_string())
                            .unwrap_or_default();
                        row.insert(col.clone(), val);
                    }
                    rows.push(row);
                }

                Descriptor::End => {
                    if let Some(count_str) = line.fields.first() {
                        if let Ok(n) = count_str.trim().parse::<usize>() {
                            expected_count = Some(n);
                        }
                    }
                }

                _ => {}
            }
        }

        // Optionale Konsistenzprüfung
        if let Some(expected) = expected_count {
            if rows.len() != expected {
                // Warnung, kein harter Fehler – manche Dateien weichen ab
                eprintln!(
                    "[lexer] Warnung: Tabelle '{}' erwartet {expected} Zeilen, gelesen {}",
                    table_name, rows.len()
                );
            }
        }

        if table_name.is_empty() {
            return Err("Kein tbl;-Deskriptor gefunden".into());
        }

        Ok(VdvFile {
            table_name,
            charset,
            source,
            modification,
            columns,
            rows,
        })
    }
}

// ─────────────────────────────────────────────────────────────────────────────
// Hilfsfunktionen für den Parser
// ─────────────────────────────────────────────────────────────────────────────

/// Parsed ein optionales Dezimalfeld sicher
pub fn parse_opt_i64(row: &HashMap<String, String>, col: &str) -> Option<i64> {
    row.get(col)?.trim().parse::<i64>().ok()
}

pub fn parse_opt_u32(row: &HashMap<String, String>, col: &str) -> Option<u32> {
    let s = row.get(col)?.trim();
    if s.is_empty() { return None; }
    s.parse::<u32>().ok()
}

pub fn parse_opt_u16(row: &HashMap<String, String>, col: &str) -> Option<u16> {
    let s = row.get(col)?.trim();
    if s.is_empty() { return None; }
    s.parse::<u16>().ok()
}

pub fn parse_opt_u8(row: &HashMap<String, String>, col: &str) -> Option<u8> {
    let s = row.get(col)?.trim();
    if s.is_empty() { return None; }
    s.parse::<u8>().ok()
}

pub fn parse_opt_bool(row: &HashMap<String, String>, col: &str) -> Option<bool> {
    let s = row.get(col)?.trim();
    match s {
        "1" | "true" | "TRUE" | "True" => Some(true),
        "0" | "false" | "FALSE" | "False" => Some(false),
        _ => None,
    }
}

pub fn parse_opt_str(row: &HashMap<String, String>, col: &str) -> Option<String> {
    let s = row.get(col)?.trim().to_string();
    if s.is_empty() { None } else { Some(s) }
}

pub fn get_i64(row: &HashMap<String, String>, col: &str) -> i64 {
    parse_opt_i64(row, col).unwrap_or(0)
}

pub fn get_u32(row: &HashMap<String, String>, col: &str) -> u32 {
    parse_opt_u32(row, col).unwrap_or(0)
}

pub fn get_u16(row: &HashMap<String, String>, col: &str) -> u16 {
    parse_opt_u16(row, col).unwrap_or(0)
}

pub fn get_u8(row: &HashMap<String, String>, col: &str) -> u8 {
    parse_opt_u8(row, col).unwrap_or(0)
}

pub fn get_str(row: &HashMap<String, String>, col: &str) -> String {
    row.get(col).map(|s| s.trim().to_string()).unwrap_or_default()
}
