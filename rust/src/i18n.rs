//! 3.8.0 (Kian 2026-12-03): the launcher in English, German, Polish, Ukrainian and Russian, built in (no download).
//!
//! The launcher keeps working with its English texts (the update and install logic compares some of them); only what
//! is drawn goes through `tr()`. `i18n.txt` holds the translations: an English line, then one line per language
//! ("de ...", "pl ...", "uk ...", "ru ..."). `{}` stands for a part that changes (a version, a name, a number); the
//! translation puts the parts back in the same order, or by number ({1}, {2}) when the order differs. A part is
//! translated too when the table knows it ("nothing yet", "Version 1.5.26"). Unknown text stays English.
use std::collections::HashMap;
use std::sync::atomic::{AtomicU8, Ordering};
use std::sync::{Mutex, OnceLock};

/// (code, the language's own name). The order is the order in the settings.
pub const LANGS: [(&str, &str); 5] = [("en", "English"), ("de", "Deutsch"), ("pl", "Polski"), ("uk", "Українська"), ("ru", "Русский")];

static LANG: AtomicU8 = AtomicU8::new(0);
static CACHE: OnceLock<Mutex<HashMap<String, String>>> = OnceLock::new();

struct Table {
    exact: HashMap<&'static str, [&'static str; 4]>,
    /// templates with {}: (the English parts between the {}, the translations), most specific first
    tpl: Vec<(Vec<&'static str>, [&'static str; 4])>,
}
static TABLE: OnceLock<Table> = OnceLock::new();

fn table() -> &'static Table {
    TABLE.get_or_init(|| {
        let mut exact = HashMap::new();
        let mut tpl = Vec::new();
        let text: &'static str = include_str!("i18n.txt");
        let mut en: Option<&'static str> = None;
        let mut tr: [&'static str; 4] = [""; 4];
        let mut flush = |en: Option<&'static str>, tr: [&'static str; 4]| {
            let Some(e) = en else { return };
            if e.contains("{}") { tpl.push((e.split("{}").collect::<Vec<_>>(), tr)); } else { exact.insert(e, tr); }
        };
        for line in text.lines() {
            if line.starts_with('#') { continue; }
            if line.trim().is_empty() {
                flush(en.take(), tr);
                tr = [""; 4];
                continue;
            }
            if en.is_none() { en = Some(line); continue; }
            let (code, rest) = line.split_at(line.find(' ').unwrap_or(line.len()));
            if let Some(i) = LANGS.iter().position(|l| l.0 == code).filter(|i| *i > 0) { tr[i - 1] = rest.trim_start(); }
        }
        flush(en.take(), tr);
        // most literal text first, so "Launcher {} is ready: ..." wins over a shorter one that also fits
        tpl.sort_by_key(|(parts, _)| std::cmp::Reverse(parts.iter().map(|p| p.len()).sum::<usize>()));
        Table { exact, tpl }
    })
}

/// The language now in use ("en", "de", ...).
pub fn lang() -> &'static str { LANGS[LANG.load(Ordering::Relaxed) as usize].0 }

/// Use a language ("auto" or unknown = the system's, if the launcher has it, else English).
pub fn set(code: &str) {
    let code = if code == "auto" || !LANGS.iter().any(|l| l.0 == code) { system() } else { code };
    let i = LANGS.iter().position(|l| l.0 == code).unwrap_or(0);
    LANG.store(i as u8, Ordering::Relaxed);
    if let Some(c) = CACHE.get() { if let Ok(mut c) = c.lock() { c.clear(); } }
}

/// The system's language when the launcher has it, else "en".
pub fn system() -> &'static str {
    #[cfg(windows)]
    {
        // the display language of Windows (primary language id: 0x07 German, 0x15 Polish, 0x22 Ukrainian, 0x19 Russian)
        let id = unsafe { windows_sys::Win32::Globalization::GetUserDefaultUILanguage() } & 0x3ff;
        return match id { 0x07 => "de", 0x15 => "pl", 0x22 => "uk", 0x19 => "ru", _ => "en" };
    }
    #[cfg(not(windows))]
    {
        for k in ["LC_ALL", "LC_MESSAGES", "LANG", "LANGUAGE"] {
            if let Ok(v) = std::env::var(k) {
                let v = v.to_lowercase();
                if v.is_empty() || v == "c" || v.starts_with("c.") || v == "posix" { continue; }
                for (code, _) in LANGS { if v.starts_with(code) { return code; } }
                return "en";
            }
        }
        "en"
    }
}

/// Does the language need the font with Polish letters and Cyrillic first (Sniglet has neither)?
pub fn needs_wide_font() -> bool { matches!(lang(), "pl" | "uk" | "ru") }

/// The text in the language now in use.
pub fn tr(s: &str) -> String {
    let li = LANG.load(Ordering::Relaxed) as usize;
    if li == 0 || s.is_empty() { return s.to_string(); }
    let cache = CACHE.get_or_init(|| Mutex::new(HashMap::new()));
    if let Ok(c) = cache.lock() { if let Some(v) = c.get(s) { return v.clone(); } }
    let out = translate(s, li, 0);
    if let Ok(mut c) = cache.lock() {
        if c.len() > 3000 { c.clear(); }   // download texts change every frame
        c.insert(s.to_string(), out.clone());
    }
    out
}

fn translate(s: &str, li: usize, depth: u8) -> String {
    let t = table();
    if let Some(v) = t.exact.get(s) {
        return if v[li - 1].is_empty() { s.to_string() } else { v[li - 1].replace("\\n", "\n") };
    }
    // a text with line breaks: each line on its own
    if s.contains('\n') && depth < 3 {
        let whole = t.exact.keys().find(|k| k.replace("\\n", "\n") == s).copied();
        if let Some(k) = whole { return translate(k, li, depth); }
    }
    if depth > 2 { return s.to_string(); }
    for (parts, v) in &t.tpl {
        let target = v[li - 1];
        if target.is_empty() { continue; }
        if let Some(caps) = capture(s, parts) {
            let caps: Vec<String> = caps.iter().map(|c| translate(c, li, depth + 1)).collect();
            let mut out = target.replace("\\n", "\n");
            if out.contains("{1}") {
                for (i, c) in caps.iter().enumerate() { out = out.replace(&format!("{{{}}}", i + 1), c); }
            } else {
                for c in &caps { if let Some(p) = out.find("{}") { out.replace_range(p..p + 2, c); } }
            }
            return out;
        }
    }
    s.to_string()
}

/// The parts of `s` where the template has {} (None: it doesn't fit). Each {} takes the shortest text that lets the
/// next literal part follow; the last one takes the rest.
fn capture(s: &str, parts: &[&str]) -> Option<Vec<String>> {
    let first = parts[0];
    let last = parts[parts.len() - 1];
    if !s.starts_with(first) || s.len() < first.len() + last.len() || !s.ends_with(last) { return None; }
    let mut rest = &s[first.len()..s.len() - last.len()];
    let mut caps = Vec::new();
    for mid in &parts[1..parts.len() - 1] {
        if mid.is_empty() { return None; }
        let at = rest.find(mid)?;
        caps.push(rest[..at].to_string());
        rest = &rest[at + mid.len()..];
    }
    caps.push(rest.to_string());
    Some(caps)
}

/// "1 player", "3 players": the right form of a counted word. forms = English (one, many); Polish, Ukrainian and
/// Russian have three forms (1 / 2-4 / 5+), German two.
pub fn count(n: u64, key: &str) -> String {
    let forms: [&str; 3] = match (lang(), key) {
        ("de", "player") => ["Spieler", "Spieler", "Spieler"],
        ("pl", "player") => ["gracz", "graczy", "graczy"],
        ("uk", "player") => ["гравець", "гравці", "гравців"],
        ("ru", "player") => ["игрок", "игрока", "игроков"],
        ("de", "day") => ["Tag", "Tagen", "Tagen"],
        ("pl", "day") => ["dzień", "dni", "dni"],
        ("uk", "day") => ["день", "дні", "днів"],
        ("ru", "day") => ["день", "дня", "дней"],
        (_, "player") => ["player", "players", "players"],
        _ => ["day", "days", "days"],
    };
    let i = match lang() {
        "pl" => if n == 1 { 0 } else if (2..=4).contains(&(n % 10)) && !(12..=14).contains(&(n % 100)) { 1 } else { 2 },
        "uk" | "ru" => if n % 10 == 1 && n % 100 != 11 { 0 } else if (2..=4).contains(&(n % 10)) && !(12..=14).contains(&(n % 100)) { 1 } else { 2 },
        _ => if n == 1 { 0 } else { 1 },
    };
    format!("{n} {}", forms[i])
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn templates_and_counts() {
        set("de");
        assert_eq!(tr("PLAY"), "SPIELEN");
        assert_eq!(tr("Installed: nothing yet   ·   Newest: Version 1.5.26 (today)   ·   Launcher 3.8.0 (Windows)"),
            "Installiert: noch nichts   ·   Neueste: Version 1.5.26 (heute)   ·   Launcher 3.8.0 (Windows)");
        assert_eq!(tr("something unknown"), "something unknown");
        set("ru");
        assert_eq!(count(1, "player"), "1 игрок");
        assert_eq!(count(3, "player"), "3 игрока");
        assert_eq!(count(11, "player"), "11 игроков");
        assert_eq!(count(22, "player"), "22 игрока");
        set("pl");
        assert_eq!(count(5, "player"), "5 graczy");
        assert_eq!(count(22, "player"), "22 graczy");
        set("en");
        assert_eq!(tr("PLAY"), "PLAY");
    }
}
