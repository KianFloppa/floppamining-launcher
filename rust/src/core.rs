//! Everything the launcher does besides drawing: settings, folders, downloads, installing, the game's login file,
//! shortcuts / autostart / notifications. Same files and folders as the Godot launcher (1.x-2.5), so the Rust
//! launcher (3.0) takes over an existing install without anything being downloaded or set up again.

use sha2::{Digest, Sha256};
use std::collections::BTreeMap;
use std::fs;
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::time::Duration;

/// From Cargo.toml (3.3.2: it was a second hand-kept number; 3.3.0/3.3.1 left it at 3.2.0 and updated themselves to
/// themselves in a loop). Old notes: 3.2.0 FloppaChat button; 3.1.6 hide in-work games; 3.1.5 Mining "Version 1.0".
pub const LAUNCHER_VERSION: &str = env!("CARGO_PKG_VERSION");
pub const APP_NAME: &str = "Floppa Launcher";
pub const SITE: &str = "https://floppamining.com";
pub const API: &str = "https://api.floppamining.com";
pub const LOCK_PORT: u16 = 47731; // Floppa Mining holds this local port while it runs
pub const SELF_PORT: u16 = 47732; // the launcher holds this one: one launcher at a time; the game sends "update" here
pub const IS_LINUX: bool = cfg!(target_os = "linux");

pub struct Game {
    pub id: &'static str,
    pub title: &'static str,
    pub tag: &'static str,
    pub dir: &'static str,
    pub manifest: &'static str,
    pub news: &'static str,
    pub exe: &'static str,
    pub site: &'static str,
    pub notes: &'static str,   // 3.1.1: the "Patch notes" button (a game without patch note pages links its download page)
    pub in_work: bool,         // 3.1.6: not finished yet (public test, open beta): hidden while "Hide in-work games" is on
    pub cancelled: bool,       // 3.9.2: a cancelled project, still playable: hidden while "Hide cancelled games" is on
    pub home: &'static str,    // 3.1.4: the game's own website; its main picture (the hero) is the launcher's background
    pub kind: &'static str,    // 3.6.0: the game menu's second line ("Digging game · free to play"), like floppaland.com
    pub color: [u8; 3],        // 3.6.0: its title colour in the game menu (the colours of floppaland.com's game menu)
}

pub const GAMES: [Game; 6] = [
    Game { id: "mining", title: "Floppa Mining", tag: "FREE TO PLAY", dir: "game", manifest: "/launcher/latest.json",
        news: "/launcher/news.json", exe: "FloppaMining.exe", site: "https://floppamining.com",
        notes: "https://floppamining.com/updates/", in_work: false, cancelled: false, home: "https://floppamining.com",
        kind: "Digging game", color: [0xff, 0xd1, 0x66] },
    Game { id: "felony", title: "Floppa Felony", tag: "PUBLIC TEST", dir: "felony", manifest: "/launcher/felony.json",
        news: "/launcher/felony_news.json", exe: "FloppaFelony.exe", site: "https://felony.floppaland.com",
        notes: "https://felony.floppaland.com/updates/", in_work: true, cancelled: false, home: "https://felony.floppaland.com",
        kind: "Cops & robbers", color: [0xe0, 0x8a, 0x3c] },
    // 3.1 (2026-11-19): Floppa Mystery, public test (its own manifest + news on floppamining.com, like Felony)
    Game { id: "mystery", title: "Floppa Mystery", tag: "OPEN BETA", dir: "mystery", manifest: "/launcher/mystery.json",
        news: "/launcher/mystery_news.json", exe: "FloppaMystery.exe", site: "https://floppamining.com/download",
        notes: "https://floppamining.com/download/", in_work: true, cancelled: false, home: "https://floppamystery.pages.dev",
        kind: "Murder mystery", color: [0xd8, 0xdc, 0xe4] },
    // 3.5.6 (2026-11-27): Floppa Bedwars, early test (manifest + news on floppamining.com, like Mystery). 3.7.2: open
    // beta, shown to everyone. 3.7.3 (2026-12-03, Kian: "aim and bedwars should be hidden theyre still in-work"): in-work
    // 3.9.1 (2026-12-04, Kian: a cancelled project, but its servers stay online): tag CANCELLED. 3.9.2 (Kian: "a
    // seperate checkmark for hide cancelled games (on by default)"): not in-work any more but cancelled: hidden while
    // "Hide cancelled games" is on, in its own "Cancelled" part of the game menu, with a notice on its page
    Game { id: "bedwars", title: "Floppa Bedwars", tag: "CANCELLED", dir: "bedwars", manifest: "/launcher/bedwars.json",
        news: "/launcher/bedwars_news.json", exe: "FloppaBedwars.exe", site: "https://floppabedwars.pages.dev",
        notes: "https://floppabedwars.pages.dev/updates/", in_work: false, cancelled: true, home: "https://floppabedwars.pages.dev",
        kind: "Team battles", color: [0xff, 0x6b, 0x5e] },
    // 3.6.3 (2026-11-30): Floppa Aim, the aim trainer (manifest + news on floppamining.com, like Bedwars); 3.7.3: in-work
    Game { id: "aim", title: "Floppa Aim", tag: "NEW", dir: "aim", manifest: "/launcher/aim.json",
        news: "/launcher/aim_news.json", exe: "FloppaAim.exe", site: "https://floppaaim.pages.dev",
        notes: "https://floppaaim.pages.dev/updates/", in_work: true, cancelled: false, home: "https://floppaaim.pages.dev",
        kind: "Aim trainer", color: [0x3c, 0xd2, 0xff] },
    // 3.7.0 (2026-12-02): Floppa Rivals, the free-for-all arena shooter, early test against bots (manifest + news on
    // floppamining.com, like Aim); in-work: hidden while "Hide in-work games" is on (the default)
    Game { id: "rivals", title: "Floppa Rivals", tag: "EARLY TEST", dir: "rivals", manifest: "/launcher/rivals.json",
        news: "/launcher/rivals_news.json", exe: "FloppaRivals.exe", site: "https://flopparivals.pages.dev",
        notes: "https://flopparivals.pages.dev/updates/", in_work: true, cancelled: false, home: "https://flopparivals.pages.dev",
        kind: "Arena shooter", color: [0xff, 0x8a, 0x3d] },
];

/// The games the launcher shows (3.1.6). With "Hide in-work games" on (the default), a game that is not finished
/// yet only shows if it is already installed on this PC, so nobody loses a game they play by updating the launcher.
/// 3.9.2: "Hide cancelled games" (on by default) does the same for cancelled games.
pub fn shown_games(hide_in_work: bool, hide_cancelled: bool) -> Vec<&'static Game> {
    // 3.6.1 (Kian): "Hide in-work games" hides them, installed or not (until 3.6.0 an installed one still showed).
    // Their files stay; turning the setting off shows them again.
    GAMES.iter().filter(|g| !(hide_in_work && g.in_work) && !(hide_cancelled && g.cancelled)).collect()
}

fn has_files(id: &str) -> bool {
    std::fs::read_dir(game_dir(id)).map(|mut d| d.next().is_some()).unwrap_or(false)
}

/// Is any game installed in the games folder in use? (3.5.5: a fresh Linux install asks for the folder first)
pub fn any_game_installed() -> bool {
    GAMES.iter().any(|g| has_files(g.id))
}

pub fn game(id: &str) -> &'static Game {
    GAMES.iter().find(|g| g.id == id).unwrap_or(&GAMES[0])
}

pub fn edition() -> &'static str {
    if IS_LINUX { "Linux" } else { "Windows" }
}

// ---------------------------------------------------------------- folders
/// The launcher's own folder (Godot custom user dir "FloppaMining"): %APPDATA%\FloppaMining, ~/.local/share/FloppaMining
pub fn data_dir() -> PathBuf {
    base_data().join("FloppaMining")
}

fn base_data() -> PathBuf {
    if cfg!(windows) {
        std::env::var_os("APPDATA").map(PathBuf::from).unwrap_or_else(|| PathBuf::from("."))
    } else {
        std::env::var_os("XDG_DATA_HOME").map(PathBuf::from).filter(|p| p.is_absolute())
            .unwrap_or_else(|| home().join(".local/share"))
    }
}

pub fn home() -> PathBuf {
    std::env::var_os("HOME").or_else(|| std::env::var_os("USERPROFILE")).map(PathBuf::from).unwrap_or_default()
}

pub fn game_dir(id: &str) -> PathBuf {
    install_base().join(game(id).dir)
}

// ---------------------------------------------------------------- install folder (3.5.4, Linux)
// Kian 2026-11-26: "linux the launcher: add the option where to install the files instead of throwing it in .share".
// launcher.cfg [launcher] install_dir = a folder the player picked ("" = the launcher's own folder, as before).
// The games go into "<picked folder>/FloppaGames/<game>": a folder of our own inside the picked one, so Uninstall and
// Repair can never touch anything else that is in the picked folder.
static INSTALL_DIR: std::sync::RwLock<Option<PathBuf>> = std::sync::RwLock::new(None);
pub const INSTALL_SUB: &str = "FloppaGames";

/// The folder that holds the games' folders: the picked one (+ FloppaGames) or the launcher's own.
pub fn install_base() -> PathBuf {
    match INSTALL_DIR.read().ok().and_then(|g| g.clone()) {
        Some(p) => p.join(INSTALL_SUB),
        None => data_dir(),
    }
}

/// "" or a path that is not absolute = back to the launcher's own folder.
pub fn set_install_dir(picked: &str) {
    let p = PathBuf::from(picked.trim());
    if let Ok(mut g) = INSTALL_DIR.write() {
        *g = if picked.trim().is_empty() || !p.is_absolute() { None } else { Some(p) };
    }
}

/// Can games be installed in this folder? Makes "<picked>/FloppaGames" and writes a test file there.
pub fn check_install_dir(picked: &Path) -> Result<(), String> {
    if !picked.is_absolute() {
        return Err("Pick a full folder path.".into());
    }
    if picked.starts_with(data_dir()) {
        return Err("That folder is inside the launcher's own folder. Pick another one.".into());
    }
    let sub = picked.join(INSTALL_SUB);
    fs::create_dir_all(&sub).map_err(|_| "Can't create a folder there (no permission?).".to_string())?;
    let t = sub.join(".write_test");
    fs::write(&t, b"ok").map_err(|_| "Can't write in that folder (no permission?).".to_string())?;
    let _ = fs::remove_file(&t);
    Ok(())
}

/// Moves every installed game from one games folder to another. A plain rename when both are on the same disk, else
/// copy and then delete. A game that is already in the new place is left alone there. Returns how many were moved.
pub fn move_installs(from: &Path, to: &Path) -> Result<usize, String> {
    if from == to {
        return Ok(0);
    }
    let mut n = 0;
    for g in GAMES {
        let (src, dst) = (from.join(g.dir), to.join(g.dir));
        let has = |d: &Path| fs::read_dir(d).map(|mut x| x.next().is_some()).unwrap_or(false);
        if !has(&src) || has(&dst) {
            continue;
        }
        let _ = fs::remove_dir(&dst); // an empty folder would stop the rename
        fs::create_dir_all(to).map_err(|_| "Can't create the new folder.".to_string())?;
        if fs::rename(&src, &dst).is_err() {
            copy_tree(&src, &dst).map_err(|_| format!("Couldn't copy {} to the new folder (is there enough space?). Nothing was removed.", g.title))?;
            let _ = fs::remove_dir_all(&src);
        }
        n += 1;
    }
    Ok(n)
}

fn copy_tree(src: &Path, dst: &Path) -> std::io::Result<()> {
    fs::create_dir_all(dst)?;
    for e in fs::read_dir(src)? {
        let e = e?;
        let to = dst.join(e.file_name());
        if e.file_type()?.is_dir() {
            copy_tree(&e.path(), &to)?;
        } else {
            fs::copy(e.path(), &to)?; // keeps the run permission
        }
    }
    Ok(())
}

/// Asks for a folder with the desktop's own dialog (zenity on GNOME and most others, kdialog on KDE).
/// None = no dialog program on this PC; Some(None) = cancelled. Blocks until the dialog closes: call it on a thread.
pub fn pick_folder(start: &Path) -> Option<Option<PathBuf>> {
    // 3.6.0: Windows' own folder dialog (the same one Explorer uses)
    #[cfg(windows)]
    {
        return Some(rfd::FileDialog::new().set_title(crate::i18n::tr("Where should the Floppa games be installed?")).set_directory(start).pick_folder());
    }
    #[allow(unreachable_code)]
    let st = start.to_string_lossy().to_string();
    let tries: [(&str, Vec<String>); 2] = [
        ("zenity", vec!["--file-selection".into(), "--directory".into(), format!("--title={}", crate::i18n::tr("Where should the Floppa games be installed?")), format!("--filename={st}/")]),
        ("kdialog", vec!["--title".into(), crate::i18n::tr("Where should the Floppa games be installed?"), "--getexistingdirectory".into(), st.clone()]),
    ];
    for (prog, args) in tries {
        let Ok(out) = std::process::Command::new(prog).args(&args).output() else { continue };
        let p = String::from_utf8_lossy(&out.stdout).trim().to_string();
        return Some(if out.status.success() && !p.is_empty() { Some(PathBuf::from(p)) } else { None });
    }
    None
}

/// Floppa Mining's own folder (its login file): %APPDATA%\Godot\app_userdata\Floppa Mining
pub fn mining_user_dir() -> PathBuf {
    base_data().join(if IS_LINUX { "godot" } else { "Godot" }).join("app_userdata/Floppa Mining")
}

// ---------------------------------------------------------------- Godot ConfigFile (launcher.cfg, the game's account.cfg)
/// The [section] key=value files Godot writes. Values stay as Godot text (true, 12, "text"), so keys this launcher
/// doesn't know are kept as they are.
#[derive(Default, Clone)]
pub struct Cfg {
    pub path: PathBuf,
    pub data: BTreeMap<String, BTreeMap<String, String>>,
}

impl Cfg {
    pub fn load(path: PathBuf) -> Cfg {
        let mut c = Cfg { path, data: BTreeMap::new() };
        let Ok(text) = fs::read_to_string(&c.path) else { return c };
        let mut sec = String::new();
        for line in text.lines() {
            let l = line.trim();
            if l.is_empty() || l.starts_with(';') {
                continue;
            }
            if l.starts_with('[') && l.ends_with(']') {
                sec = l[1..l.len() - 1].to_string();
                continue;
            }
            if let Some((k, v)) = l.split_once('=') {
                c.data.entry(sec.clone()).or_default().insert(k.trim().to_string(), v.trim().to_string());
            }
        }
        c
    }

    pub fn save(&self) {
        let mut out = String::new();
        for (sec, kv) in &self.data {
            out += &format!("[{sec}]\n\n");
            for (k, v) in kv {
                out += &format!("{k}={v}\n");
            }
            out += "\n";
        }
        if let Some(p) = self.path.parent() {
            let _ = fs::create_dir_all(p);
        }
        let _ = fs::write(&self.path, out);
    }

    fn raw(&self, sec: &str, key: &str) -> Option<&String> {
        self.data.get(sec).and_then(|m| m.get(key))
    }

    pub fn get_bool(&self, sec: &str, key: &str, def: bool) -> bool {
        match self.raw(sec, key).map(|s| s.as_str()) {
            Some("true") => true,
            Some("false") => false,
            _ => def,
        }
    }

    pub fn get_str(&self, sec: &str, key: &str, def: &str) -> String {
        match self.raw(sec, key) {
            Some(v) if v.starts_with('"') && v.ends_with('"') && v.len() >= 2 => unescape(&v[1..v.len() - 1]),
            Some(v) => v.clone(),
            None => def.to_string(),
        }
    }

    pub fn set_bool(&mut self, sec: &str, key: &str, v: bool) {
        self.data.entry(sec.into()).or_default().insert(key.into(), v.to_string());
    }

    pub fn set_str(&mut self, sec: &str, key: &str, v: &str) {
        self.data.entry(sec.into()).or_default().insert(key.into(), format!("\"{}\"", escape(v)));
    }
}

fn escape(s: &str) -> String {
    s.replace('\\', "\\\\").replace('"', "\\\"").replace('\n', "\\n")
}

fn unescape(s: &str) -> String {
    let mut o = String::new();
    let mut it = s.chars();
    while let Some(c) = it.next() {
        if c == '\\' {
            match it.next() {
                Some('n') => o.push('\n'),
                Some('t') => o.push('\t'),
                Some(x) => o.push(x),
                None => {}
            }
        } else {
            o.push(c);
        }
    }
    o
}

// ---------------------------------------------------------------- versions
/// Floppa Mining: "1.6.11" -> "Open Beta 1.6.11"; old prototype numbers (15.x) -> "Prototype ...".
/// 3.1.5 (Kian 2026-11-22: the full release is "Version 1.0"): builds 2.x.y are shown as "Version 1.x.y" ("2.0.0" ->
/// "Version 1.0", "2.0.3" -> "Version 1.0.3"). The build number keeps counting up so old launchers and games still see
/// each update as newer. Same rule as the game (scripts/game_version.gd), the site (patch notes "v") and the server.
pub fn vname(v: &str) -> String {
    let major: i64 = v.split('.').next().and_then(|x| x.parse().ok()).unwrap_or(0);
    if major >= 10 { return format!("Prototype {v}"); }
    if major < 2 { return format!("Open Beta {v}"); }
    let mut p: Vec<String> = v.split('.').map(|x| x.to_string()).collect();
    p[0] = (major - 1).to_string();
    while p.len() > 2 && p.last().map(|x| x == "0").unwrap_or(false) { p.pop(); }
    format!("Version {}", p.join("."))
}

/// Floppa Felony keeps the old names (its builds are numbered 116, 122 ...: "Prototype 122").
fn vname_old(v: &str) -> String {
    let major: i64 = v.split('.').next().and_then(|x| x.parse().ok()).unwrap_or(0);
    format!("{}{v}", if major >= 10 { "Prototype " } else { "Open Beta " })
}

/// 3.1: the version's name for a game: Floppa Mystery's builds are "Test 0.1.0" (its patch notes use the same words).
pub fn vname_for(game_id: &str, v: &str) -> String {
    match game_id {
        "mystery" => format!("Open beta {v}"),
        "bedwars" => format!("Cancelled {v}"),   // 3.9.1: a cancelled project (3.7.2 "Open beta", before "Early test")
        "aim" => format!("Version {v}"),
        "rivals" => format!("Early test {v}"),
        "felony" => vname_old(v),
        _ => vname(v),
    }
}

/// 3.0.4: a release date ("2026-11-18") the short way: "today", "yesterday", "3 days ago", else "18 Nov 2026".
pub fn short_date(iso: &str) -> String {
    let p: Vec<i64> = iso.split('-').map(|x| x.parse().unwrap_or(0)).collect();
    if p.len() != 3 || p[0] < 2000 { return iso.to_string(); }
    let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs() as i64).unwrap_or(0);
    let today = (now + 3600) / 86400;   // the players are mostly in Europe: close enough for "today"
    let ago = today - days_from_civil(p[0], p[1], p[2]);
    const M: [&str; 12] = ["Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec"];
    // 3.8.0: in the launcher's language ("vor 3 Tagen", "3 дня назад"); other languages write the date with numbers
    let lang = crate::i18n::lang();
    match ago {
        0 => crate::i18n::tr("today"),
        1 => crate::i18n::tr("yesterday"),
        2..=6 => {
            let n = crate::i18n::count(ago as u64, "day");
            match lang { "de" => format!("vor {n}"), "pl" => format!("{n} temu"), "uk" | "ru" => format!("{n} {}", if lang == "uk" { "тому" } else { "назад" }), _ => format!("{n} ago") }
        }
        _ if lang != "en" => format!("{:02}.{:02}.{}", p[2], p[1], p[0]),
        _ => format!("{} {} {}", p[2], M[((p[1] - 1).clamp(0, 11)) as usize], p[0]),
    }
}

/// Days since 1970-01-01 (Howard Hinnant's civil date algorithm).
fn days_from_civil(y: i64, m: i64, d: i64) -> i64 {
    let y = if m <= 2 { y - 1 } else { y };
    let era = (if y >= 0 { y } else { y - 399 }) / 400;
    let yoe = y - era * 400;
    let mp = (m + 9) % 12;
    let doy = (153 * mp + 2) / 5 + d - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    era * 146097 + doe - 719468
}

pub fn newer(a: &str, b: &str) -> bool {
    let pa: Vec<i64> = a.split('.').map(|x| x.parse().unwrap_or(0)).collect();
    let pb: Vec<i64> = b.split('.').map(|x| x.parse().unwrap_or(0)).collect();
    for i in 0..pa.len().max(pb.len()) {
        let (x, y) = (pa.get(i).copied().unwrap_or(0), pb.get(i).copied().unwrap_or(0));
        if x != y {
            return x > y;
        }
    }
    false
}

pub fn mb(bytes: u64) -> String {
    if bytes > 0 { format!("{:.0} MB", bytes as f64 / 1048576.0) } else { "size unknown".into() }
}

// ---------------------------------------------------------------- network
fn agent() -> ureq::Agent {
    ureq::Agent::config_builder()
        .timeout_global(Some(Duration::from_secs(20)))
        .http_status_as_error(false)
        .user_agent(format!("FloppaLauncher/{LAUNCHER_VERSION}"))
        .build()
        .into()
}

pub fn get_json(url: &str) -> Option<serde_json::Value> {
    let sep = if url.contains('?') { '&' } else { '?' };
    let t = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0);
    let mut r = agent().get(&format!("{url}{sep}t={t}")).call().ok()?;
    if r.status() != 200 {
        return None;
    }
    let s = r.body_mut().with_config().limit(4 << 20).read_to_string().ok()?;
    serde_json::from_str(&s).ok()
}

/// 3.1.4: the main picture of a game's website: the first image marked fetchpriority="high" (every Floppa site marks
/// its hero picture so, for loading speed). A full address, or a path on that site.
pub fn hero_url(html: &str, home: &str) -> Option<String> {
    let at = html.find("fetchpriority=\"high\"")?;
    let start = html[..at].rfind("<img")?;
    let tag = &html[start..at + 22];
    let i = tag.find(" src=\"")? + 6;
    let src = &tag[i..i + tag[i..].find('"')?];
    if src.starts_with("http") { return Some(src.to_string()); }
    let host_end = home.find("://").map(|k| k + 3).and_then(|k| home[k..].find('/').map(|e| k + e)).unwrap_or(home.len());
    Some(format!("{}{}{}", &home[..host_end], if src.starts_with('/') { "" } else { "/" }, src))
}

/// A download that asks "changed since this ETag?": (status, body, the new ETag). 304 = not changed, no body.
pub fn get_if_changed(url: &str, etag: &str, limit: u64) -> Option<(u16, Vec<u8>, String)> {
    let mut q = agent().get(url);
    if !etag.is_empty() {
        q = q.header("if-none-match", etag);
    }
    let mut r = q.call().ok()?;
    let code = r.status().as_u16();
    let tag = r.headers().get("etag").and_then(|v| v.to_str().ok()).unwrap_or("").to_string();
    if code != 200 {
        return Some((code, vec![], tag));
    }
    let body = r.body_mut().with_config().limit(limit).read_to_vec().ok()?;
    Some((code, body, tag))
}

pub fn get_bytes(url: &str, limit: u64) -> Option<Vec<u8>> {
    let mut r = agent().get(url).call().ok()?;
    if r.status() != 200 {
        return None;
    }
    r.body_mut().with_config().limit(limit).read_to_vec().ok()
}

/// Game server call: (status code, json body); code 0 = no connection.
pub fn api(method: &str, url: &str, body: Option<serde_json::Value>, login: Option<(&str, &str)>) -> (u16, serde_json::Value) {
    let url = url.to_string();
    let a = agent();
    let auth = login.filter(|(i, t)| !i.is_empty() && !t.is_empty()).map(|(i, t)| format!("Bearer {i}.{t}"));
    let res = if method == "GET" {
        let mut q = a.get(&url);
        if let Some(h) = &auth {
            q = q.header("authorization", h);
        }
        q.call()
    } else {
        let mut q = a.post(&url).header("content-type", "application/json");
        if let Some(h) = &auth {
            q = q.header("authorization", h);
        }
        q.send(body.unwrap_or(serde_json::json!({})).to_string())
    };
    match res {
        Ok(mut r) => {
            let code = r.status().as_u16();
            let s = r.body_mut().read_to_string().unwrap_or_default();
            (code, serde_json::from_str(&s).unwrap_or(serde_json::json!({})))
        }
        Err(_) => (0, serde_json::json!({})),
    }
}

/// Download to a file, reporting (bytes so far, total) now and then. No time limit (big files on slow internet).
pub fn download(url: &str, to: &Path, progress: &dyn Fn(u64, u64)) -> Result<(), String> {
    let a: ureq::Agent = ureq::Agent::config_builder()
        .timeout_connect(Some(Duration::from_secs(20)))
        .http_status_as_error(false)
        .user_agent(format!("FloppaLauncher/{LAUNCHER_VERSION}"))
        .build()
        .into();
    let mut r = a.get(url).call().map_err(|e| format!("The download couldn't start ({e})."))?;
    if r.status() != 200 {
        return Err(format!("The download failed (HTTP {}). Check your internet and try again.", r.status()));
    }
    let total: u64 = r.headers().get("content-length").and_then(|v| v.to_str().ok()).and_then(|v| v.parse().ok()).unwrap_or(0);
    if let Some(p) = to.parent() {
        let _ = fs::create_dir_all(p);
    }
    let mut f = fs::File::create(to).map_err(|_| "Couldn't save the download (is there enough space?).".to_string())?;
    let mut rd = r.body_mut().with_config().limit(u64::MAX).reader();
    let mut buf = vec![0u8; 256 * 1024];
    let mut got = 0u64;
    loop {
        let n = rd.read(&mut buf).map_err(|_| "The download stopped. Check your internet and try again.".to_string())?;
        if n == 0 {
            break;
        }
        f.write_all(&buf[..n]).map_err(|_| "Couldn't save the download (is there enough space?).".to_string())?;
        got += n as u64;
        progress(got, total);
    }
    Ok(())
}

pub fn sha256_file(p: &Path) -> String {
    let Ok(mut f) = fs::File::open(p) else { return String::new() };
    let mut h = Sha256::new();
    let mut buf = vec![0u8; 1 << 20];
    loop {
        match f.read(&mut buf) {
            Ok(0) => break,
            Ok(n) => h.update(&buf[..n]),
            Err(_) => return String::new(),
        }
    }
    h.finalize().iter().map(|b| format!("{b:02x}")).collect()
}

// ---------------------------------------------------------------- install
pub fn extract(zip_path: &Path, to: &Path) -> Result<(), String> {
    let _ = fs::remove_dir_all(to);
    fs::create_dir_all(to).map_err(|_| "Couldn't write the game files (is there enough space?).".to_string())?;
    let f = fs::File::open(zip_path).map_err(|_| "The download couldn't be opened.".to_string())?;
    let mut z = zip::ZipArchive::new(f).map_err(|_| "The download couldn't be opened.".to_string())?;
    for i in 0..z.len() {
        let mut e = z.by_index(i).map_err(|_| "The download is damaged.".to_string())?;
        let Some(rel) = e.enclosed_name() else { continue }; // no absolute paths or ".."
        let out = to.join(rel);
        if e.is_dir() {
            let _ = fs::create_dir_all(&out);
            continue;
        }
        if let Some(p) = out.parent() {
            let _ = fs::create_dir_all(p);
        }
        let mut w = fs::File::create(&out).map_err(|_| "Couldn't write the game files (is there enough space?).".to_string())?;
        std::io::copy(&mut e, &mut w).map_err(|_| "Couldn't write the game files (is there enough space?).".to_string())?;
    }
    Ok(())
}

pub fn installed_version(id: &str, exe: &str) -> String {
    let d = game_dir(id);
    if !d.join(exe).exists() {
        return String::new();
    }
    fs::read_to_string(d.join("version.txt")).map(|s| s.trim().to_string()).unwrap_or_default()
}

/// Download, check and install a game build into its folder. Runs on a worker thread.
pub fn install(id: &str, url: &str, sha: &str, version: &str, exe: &str, progress: &dyn Fn(u64, u64)) -> Result<(), String> {
    install_into(&game_dir(id), "download.zip", url, sha, version, exe, progress)
}

// ---------------------------------------------------------------- 3.9.0: updates by file
// Kian 2026-12-03 ("continue improve everything in optimization"): a build is a list of files (the manifest's "files":
// {"base": url, "list": [{path, size, sha256, zsize}]}). Each file is a zstd blob named after its sha256
// (`<base><sha256>.zst`), shared by every version that has the very same file. The launcher only downloads the files
// whose sha256 differs from what the game folder holds: the engine (exe), the Rust library and the music don't change
// with most updates, so an update is the game data (~10 MB) instead of the whole build (~60 MB).

/// One file of a build: where it goes in the game folder, its size and sha256 unpacked, the size of its blob.
#[derive(Clone, Debug)]
pub struct GameFile {
    pub path: String,
    pub size: u64,
    pub sha256: String,
    pub zsize: u64,
}

/// The manifest's "files" block: (blob base url, files). None when it is missing or anything in it looks wrong (then
/// the launcher takes the zip as before).
pub fn parse_files(v: &serde_json::Value) -> Option<(String, Vec<GameFile>)> {
    let base = v.get("base")?.as_str()?.to_string();
    // https only (the local test site of --site=http://127.0.0.1:... too); every file is checked by its sha256 anyway
    if !(base.starts_with("https://") || base.starts_with("http://127.0.0.1:") || base.starts_with("http://localhost:")) {
        return None;
    }
    let mut out = Vec::new();
    for e in v.get("list")?.as_array()? {
        let path = e.get("path")?.as_str()?.to_string();
        // only plain relative paths inside the game folder (no "..", no root, no drive)
        if path.is_empty() || !Path::new(&path).components().all(|c| matches!(c, std::path::Component::Normal(_))) {
            return None;
        }
        let sha = e.get("sha256")?.as_str()?.to_lowercase();
        if sha.len() != 64 || !sha.chars().all(|c| c.is_ascii_hexdigit()) {
            return None;
        }
        let size = e.get("size")?.as_u64()?;
        let zsize = e.get("zsize").and_then(|v| v.as_u64()).unwrap_or(size);
        out.push(GameFile { path, size, sha256: sha, zsize });
    }
    if out.is_empty() { None } else { Some((base, out)) }
}

/// files.json in the game folder: path -> sha256 of the files the launcher put there (and checked).
const FILE_INDEX: &str = "files.json";

fn read_index(dir: &Path) -> BTreeMap<String, String> {
    fs::read_to_string(dir.join(FILE_INDEX)).ok()
        .and_then(|t| serde_json::from_str::<BTreeMap<String, String>>(&t).ok())
        .unwrap_or_default()
}

fn write_index(dir: &Path, idx: &BTreeMap<String, String>) -> Result<(), String> {
    let t = serde_json::to_string_pretty(idx).unwrap_or_default();
    fs::write(dir.join(FILE_INDEX), t).map_err(|_| "Couldn't finish installing.".to_string())
}

/// The files of `files` that the game folder doesn't hold yet (missing, other size or other sha256). Without `full`,
/// a file files.json lists with the same sha256 and the same size counts as there; otherwise (or with `full`, for
/// Repair) it is hashed. What was hashed and matches goes into files.json, so the next check is quick.
pub fn files_needed(dir: &Path, files: &[GameFile], full: bool) -> Vec<GameFile> {
    let mut idx = read_index(dir);
    let mut learned = false;
    let mut need = Vec::new();
    for f in files {
        let p = dir.join(&f.path);
        let len = fs::metadata(&p).map(|m| m.len()).ok();
        if len != Some(f.size) {
            need.push(f.clone());
            continue;
        }
        if !full && idx.get(&f.path) == Some(&f.sha256) {
            continue;
        }
        if sha256_file(&p) == f.sha256 {
            if idx.get(&f.path) != Some(&f.sha256) {
                idx.insert(f.path.clone(), f.sha256.clone());
                learned = true;
            }
        } else {
            idx.remove(&f.path);
            learned = true;
            need.push(f.clone());
        }
    }
    if learned && dir.exists() {
        let _ = write_index(dir, &idx);
    }
    need
}

/// Unpack one downloaded blob to `out`, checking size and sha256 on the way.
fn unpack_blob(blob: &Path, out: &Path, f: &GameFile) -> Result<(), String> {
    let damaged = || "The download was damaged. Click to try again.".to_string();
    let inp = fs::File::open(blob).map_err(|_| "The download couldn't be opened.".to_string())?;
    let mut dec = zstd::stream::read::Decoder::new(inp).map_err(|_| damaged())?;
    if let Some(p) = out.parent() {
        fs::create_dir_all(p).map_err(|_| "Couldn't write the game files (is there enough space?).".to_string())?;
    }
    let mut w = fs::File::create(out).map_err(|_| "Couldn't write the game files (is there enough space?).".to_string())?;
    let mut h = Sha256::new();
    let mut n = 0u64;
    let mut buf = vec![0u8; 1 << 20];
    loop {
        let k = dec.read(&mut buf).map_err(|_| damaged())?;
        if k == 0 {
            break;
        }
        n += k as u64;
        if n > f.size {
            return Err(damaged());
        }
        h.update(&buf[..k]);
        w.write_all(&buf[..k]).map_err(|_| "Couldn't write the game files (is there enough space?).".to_string())?;
    }
    w.flush().map_err(|_| "Couldn't write the game files (is there enough space?).".to_string())?;
    let got: String = h.finalize().iter().map(|b| format!("{b:02x}")).collect();
    if n != f.size || got != f.sha256 {
        return Err(damaged());
    }
    Ok(())
}

/// Bring the game folder to `files`: download the blobs of the files that differ into `<folder>_dl`, unpack and check
/// each one there, then move them into the game folder (only after all of them arrived whole), remove files an earlier
/// install by file put there that this build no longer has, write files.json and version.txt. An update stopped
/// half way leaves a mix of old and new files and the old version.txt: the next try finds what still differs.
/// `full` (Repair): hash every file instead of trusting files.json. Runs on a worker thread.
pub fn install_files(dir: &Path, base: &str, files: &[GameFile], version: &str, exe: &str, full: bool,
                     progress: &dyn Fn(u64, u64)) -> Result<(), String> {
    let need = files_needed(dir, files, full);
    let total: u64 = need.iter().map(|f| f.zsize.max(1)).sum();
    progress(0, total);
    let name = dir.file_name().and_then(|n| n.to_str()).unwrap_or("game").to_string();
    let stage = dir.with_file_name(format!("{name}_dl"));
    let _ = fs::remove_dir_all(&stage);
    if !need.is_empty() {
        fs::create_dir_all(&stage).map_err(|_| "Couldn't write the game files (is there enough space?).".to_string())?;
    }
    let mut done = 0u64;
    for f in &need {
        let blob = stage.join(format!("{}.zst", f.sha256));
        let url = format!("{base}{}.zst", f.sha256);
        let before = done;
        let r = download(&url, &blob, &|g, _| progress(before + g.min(f.zsize.max(1)), total))
            .and_then(|_| unpack_blob(&blob, &stage.join("files").join(&f.path), f));
        let _ = fs::remove_file(&blob);
        if let Err(e) = r {
            let _ = fs::remove_dir_all(&stage);
            return Err(e);
        }
        done += f.zsize.max(1);
        progress(done, total);
    }
    fs::create_dir_all(dir).map_err(|_| "Couldn't write the game files (is there enough space?).".to_string())?;
    let mut idx = read_index(dir);
    for f in &need {
        let to = dir.join(&f.path);
        if let Some(p) = to.parent() {
            let _ = fs::create_dir_all(p);
        }
        if fs::rename(stage.join("files").join(&f.path), &to).is_err() {
            let _ = write_index(dir, &idx);
            let _ = fs::remove_dir_all(&stage);
            return Err("Couldn't finish installing. Is the game still open?".into());
        }
        idx.insert(f.path.clone(), f.sha256.clone());
    }
    let _ = fs::remove_dir_all(&stage);
    // files an earlier install by file put there that this build doesn't have any more (never other files)
    let keep: std::collections::BTreeSet<&str> = files.iter().map(|f| f.path.as_str()).collect();
    for old in idx.keys().filter(|p| !keep.contains(p.as_str())).cloned().collect::<Vec<_>>() {
        let p = dir.join(&old);
        if Path::new(&old).components().all(|c| matches!(c, std::path::Component::Normal(_))) {
            let _ = fs::remove_file(&p);
        }
        idx.remove(&old);
    }
    write_index(dir, &idx)?;
    set_runnable(&dir.join(exe));
    fs::write(dir.join("version.txt"), version).map_err(|_| "Couldn't finish installing.".to_string())?;
    Ok(())
}

// ---------------------------------------------------------------- FloppaChat (3.2): an app next to the games, not a game
// The chat of the Floppa games (repo floppachat, desktop/). Its own manifest, its own folder, its own button in the top
// bar; it never shows in the game switcher. It holds CHAT_PORT while it runs ("show" there brings it to the front).
pub const CHAT_MANIFEST: &str = "/launcher/chat.json";
pub const CHAT_PORT: u16 = 47740;

pub fn chat_dir() -> PathBuf {
    data_dir().join("floppachat")
}

pub fn chat_exe() -> &'static str {
    if IS_LINUX { "FloppaChat" } else { "FloppaChat.exe" }
}

pub fn chat_installed() -> String {
    let d = chat_dir();
    if !d.join(chat_exe()).exists() {
        return String::new();
    }
    fs::read_to_string(d.join("version.txt")).map(|s| s.trim().to_string()).unwrap_or_default()
}

pub fn chat_running() -> bool {
    port_held(CHAT_PORT)
}

/// Bring the open FloppaChat to the front.
pub fn chat_show() {
    if let Ok(mut s) = std::net::TcpStream::connect_timeout(&std::net::SocketAddr::from(([127, 0, 0, 1], CHAT_PORT)), Duration::from_millis(500)) {
        let _ = s.write_all(b"show");
    }
}

pub fn chat_start() -> Result<(), String> {
    std::process::Command::new(chat_dir().join(chat_exe())).current_dir(chat_dir()).spawn()
        .map(|_| ()).map_err(|_| "FloppaChat couldn't start. Click FloppaChat again to repair it.".to_string())
}

/// Download, check and unpack a zip into `dir` (a game or FloppaChat). Runs on a worker thread.
pub fn install_into(dir: &Path, zip_name: &str, url: &str, sha: &str, version: &str, exe: &str, progress: &dyn Fn(u64, u64)) -> Result<(), String> {
    let zip = data_dir().join(zip_name);
    let _ = fs::remove_file(&zip);
    download(url, &zip, progress)?;
    if !sha.is_empty() && sha256_file(&zip) != sha.to_lowercase() {
        let _ = fs::remove_file(&zip);
        return Err("The download was damaged. Click to try again.".into());
    }
    let dir = dir.to_path_buf();
    let tmp = dir.with_file_name(format!("{}_new", dir.file_name().and_then(|n| n.to_str()).unwrap_or("app")));
    let r = extract(&zip, &tmp);
    let _ = fs::remove_file(&zip);
    if let Err(e) = r {
        let _ = fs::remove_dir_all(&tmp);
        return Err(e);
    }
    let _ = fs::remove_dir_all(&dir);
    fs::rename(&tmp, &dir).map_err(|_| "Couldn't finish installing. Is the game still open?".to_string())?;
    set_runnable(&dir.join(exe));
    fs::write(dir.join("version.txt"), version).map_err(|_| "Couldn't finish installing.".to_string())?;
    Ok(())
}

#[cfg(unix)]
pub fn set_runnable(p: &Path) {
    use std::os::unix::fs::PermissionsExt;
    if let Ok(m) = fs::metadata(p) {
        let mut perm = m.permissions();
        perm.set_mode(perm.mode() | 0o755);
        let _ = fs::set_permissions(p, perm);
    }
}
#[cfg(not(unix))]
pub fn set_runnable(_p: &Path) {}

// ---------------------------------------------------------------- self-update
/// Windows and Linux let a running program be renamed: rename ourselves to .old, put the new exe in our place,
/// start it and quit. The new launcher deletes the .old file when it starts.
/// 3.5: download and check the new launcher next to this one as "<exe>.new" (nothing is replaced yet).
pub fn self_update_prepare(url: &str, sha: &str) -> Result<PathBuf, String> {
    let zip = data_dir().join("launcher_update.zip");
    download(url, &zip, &|_, _| {})?;
    if !sha.is_empty() && sha256_file(&zip) != sha.to_lowercase() {
        let _ = fs::remove_file(&zip);
        return Err("damaged".into());
    }
    let f = fs::File::open(&zip).map_err(|e| e.to_string())?;
    let mut z = zip::ZipArchive::new(f).map_err(|e| e.to_string())?;
    let want = if IS_LINUX { ".x86_64" } else { ".exe" };
    let mut data = Vec::new();
    for i in 0..z.len() {
        let mut e = z.by_index(i).map_err(|e| e.to_string())?;
        if e.name().map(|n| n.to_lowercase().ends_with(want)).unwrap_or(false) {
            e.read_to_end(&mut data).map_err(|e| e.to_string())?;
        }
    }
    let _ = fs::remove_file(&zip);
    if data.len() < 1_000_000 {
        return Err("no launcher in the zip".into());
    }
    let me = std::env::current_exe().map_err(|e| e.to_string())?;
    let new = PathBuf::from(format!("{}.new", me.display()));
    fs::write(&new, &data).map_err(|_| "couldn't write".to_string())?;
    set_runnable(&new);
    Ok(new)
}

/// 3.5: put the prepared launcher in place of this one (this exe becomes "<exe>.old", removed at the next start).
/// restart: start the new one and quit; otherwise only swap (closing the launcher: the next start is the new one).
pub fn self_update_apply(new: &Path, restart: bool) -> Result<(), String> {
    let me = std::env::current_exe().map_err(|e| e.to_string())?;
    let old = PathBuf::from(format!("{}.old", me.display()));
    let _ = fs::remove_file(&old);
    fs::rename(&me, &old).map_err(|e| e.to_string())?;
    if fs::rename(new, &me).is_err() {
        let _ = fs::rename(&old, &me);
        return Err("couldn't put the new launcher in place".into());
    }
    set_runnable(&me);
    if restart {
        let _ = std::process::Command::new(&me).spawn();
        std::process::exit(0);
    }
    Ok(())
}

/// Download, check, replace and restart in one go (right after the launcher starts, nothing to interrupt).
pub fn self_update(url: &str, sha: &str) -> Result<(), String> {
    let new = self_update_prepare(url, sha)?;
    self_update_apply(&new, true)
}

pub fn remove_old_exe() {
    if let Ok(me) = std::env::current_exe() {
        let _ = fs::remove_file(format!("{}.old", me.display()));
    }
}

// ---------------------------------------------------------------- the game
/// Floppa Mining listens on 127.0.0.1:LOCK_PORT while it runs: if we can't take the port, it is open.
pub fn mining_running() -> bool {
    std::net::TcpListener::bind(("127.0.0.1", LOCK_PORT)).is_err()
}

/// 3.1.2: Floppa Mystery holds this local port while it runs (like Mining's LOCK_PORT): one Floppa game at a time.
pub const MYSTERY_LOCK_PORT: u16 = 47733;
/// 3.5.6: Floppa Bedwars holds 47734 while it runs (it also refuses to start while Mining or Mystery runs).
pub const BEDWARS_LOCK_PORT: u16 = 47734;
/// 3.6.3: Floppa Aim holds 47735 while it runs.
pub const AIM_LOCK_PORT: u16 = 47735;
/// 3.7.0: Floppa Rivals holds 47736 while it runs.
pub const RIVALS_LOCK_PORT: u16 = 47736;

pub fn port_held(port: u16) -> bool {
    std::net::TcpListener::bind(("127.0.0.1", port)).is_err()
}

/// The game finds the launcher through this file when a new version is out (it starts it with --update).
pub fn write_path_file() {
    let d = mining_user_dir();
    let _ = fs::create_dir_all(&d);
    if let Ok(me) = std::env::current_exe() {
        let _ = fs::write(d.join("launcher_path.txt"), me.display().to_string());
    }
}

pub fn open_url(u: &str) {
    let _ = open::that_detached(u);
}

pub fn open_folder(p: &Path) {
    let _ = fs::create_dir_all(p);
    let _ = open::that_detached(p);
}

// ---------------------------------------------------------------- shortcuts, autostart (no PowerShell, no extra programs)
/// Where Windows really keeps a folder (Desktop, Start menu programs), also when it was moved (OneDrive).
#[cfg(windows)]
fn known_folder(id: &windows_sys::core::GUID) -> Option<PathBuf> {
    use std::os::windows::ffi::OsStringExt;
    let mut p: windows_sys::core::PWSTR = std::ptr::null_mut();
    let hr = unsafe { windows_sys::Win32::UI::Shell::SHGetKnownFolderPath(id, 0, std::ptr::null_mut(), &mut p) };
    if hr < 0 || p.is_null() {
        if !p.is_null() {
            unsafe { windows_sys::Win32::System::Com::CoTaskMemFree(p as *const _) };
        }
        return None;
    }
    let mut n = 0usize;
    while unsafe { *p.add(n) } != 0 {
        n += 1;
    }
    let s = std::ffi::OsString::from_wide(unsafe { std::slice::from_raw_parts(p, n) });
    unsafe { windows_sys::Win32::System::Com::CoTaskMemFree(p as *const _) };
    Some(PathBuf::from(s))
}

// 3.6.0 (Kian 2026-11-28: "a checkmark would mean it has to create a new one if deleted automatically and that would be
// virus like"): until 3.5.6 the desktop and Start menu shortcuts were made again at every start while their checkmark
// was on, so a shortcut the player deleted came back. Now a shortcut is only made when the player asks for it (the
// first-start window, or "Create ..." in the settings). An existing one is only refreshed (the launcher may have moved);
// a deleted one stays deleted.
pub const SHORTCUTS: [&str; 2] = ["desktop", "startmenu"];

/// Where a shortcut lives: "desktop" or "startmenu" (Linux: the app menu).
pub fn shortcut_path(key: &str) -> Option<PathBuf> {
    #[cfg(windows)]
    {
        let dir = match key {
            "desktop" => known_folder(&windows_sys::Win32::UI::Shell::FOLDERID_Desktop)
                .or_else(|| std::env::var_os("USERPROFILE").map(|u| PathBuf::from(u).join("Desktop"))),
            "startmenu" => known_folder(&windows_sys::Win32::UI::Shell::FOLDERID_Programs)
                .or_else(|| std::env::var_os("APPDATA").map(|a| PathBuf::from(a).join("Microsoft/Windows/Start Menu/Programs"))),
            _ => None,
        };
        dir.map(|d| d.join("Floppa Launcher.lnk"))
    }
    #[cfg(not(windows))]
    {
        let home = home();
        match key {
            "desktop" => Some(std::process::Command::new("xdg-user-dir").arg("DESKTOP").output().ok()
                .map(|o| String::from_utf8_lossy(&o.stdout).trim().to_string()).filter(|s| !s.is_empty())
                .map(PathBuf::from).unwrap_or_else(|| home.join("Desktop")).join("floppa-launcher.desktop")),
            "startmenu" => Some(home.join(".local/share/applications/floppa-launcher.desktop")),
            _ => None,
        }
    }
}

pub fn shortcut_exists(key: &str) -> bool {
    shortcut_path(key).map(|p| p.exists()).unwrap_or(false)
}

/// Makes (or remakes) one shortcut to this launcher.
pub fn make_shortcut(key: &str) -> Result<(), String> {
    let me = std::env::current_exe().map_err(|e| e.to_string())?;
    let path = shortcut_path(key).ok_or("no folder for that shortcut")?;
    write_shortcut(&me, &path, "")?;
    refresh_icons();
    Ok(())
}

pub fn remove_shortcut(key: &str) {
    if let Some(p) = shortcut_path(key) { let _ = fs::remove_file(p); }
    refresh_icons();
}

fn write_shortcut(me: &Path, path: &Path, extra: &str) -> Result<(), String> {
    if let Some(d) = path.parent() { let _ = fs::create_dir_all(d); }
    #[cfg(windows)]
    {
        let _ = extra;
        let _ = fs::remove_file(path);
        let mut l = mslnk::ShellLink::new(me).map_err(|e| e.to_string())?;
        l.set_working_dir(me.parent().map(|p| p.display().to_string()));
        l.set_icon_location(Some(me.display().to_string()));
        l.set_name(Some(APP_NAME.to_string()));
        l.create_lnk(path).map_err(|e| e.to_string())
    }
    #[cfg(not(windows))]
    {
        let icon = data_dir().join("launcher_icon.png");
        let _ = fs::create_dir_all(data_dir());
        if !icon.exists() { let _ = fs::write(&icon, include_bytes!("../assets/tray.png")); }
        let entry = format!("[Desktop Entry]\nType=Application\nName=Floppa Launcher\nComment=Install, update and play the Floppa games\nExec=\"{}\"{}\nIcon={}\nTerminal=false\nCategories=Game;\nStartupWMClass=Floppa Launcher\n", me.display(), extra, icon.display());
        fs::write(path, entry).map_err(|e| e.to_string())?;
        set_runnable(path);
        Ok(())
    }
}

fn refresh_icons() {
    #[cfg(windows)]
    unsafe {
        windows_sys::Win32::UI::Shell::SHChangeNotify(windows_sys::Win32::UI::Shell::SHCNE_ASSOCCHANGED as i32,
            windows_sys::Win32::UI::Shell::SHCNF_IDLIST, std::ptr::null(), std::ptr::null());
    }
}

/// Every start: existing shortcuts follow the launcher (it may have moved), "Start with Windows" as set.
/// Never makes a shortcut the player didn't ask for.
pub fn apply_system(cfg: &Cfg) {
    let Ok(me) = std::env::current_exe() else { return };
    #[cfg(windows)]
    for key in SHORTCUTS {
        if let Some(p) = shortcut_path(key) {
            let _ = fs::remove_file(p.with_file_name("Floppa Mining.lnk"));   // the name before 3.5.3
            if p.exists() { let _ = write_shortcut(&me, &p, ""); }
        }
    }
    #[cfg(not(windows))]
    for key in SHORTCUTS {
        if let Some(p) = shortcut_path(key) { if p.exists() { let _ = write_shortcut(&me, &p, ""); } }
    }
    set_autostart(cfg.get_bool("win", "autostart", false));
}

/// "Start with Windows / the PC (in the tray)": only when the player turned it on (Settings).
pub fn set_autostart(on: bool) {
    let Ok(me) = std::env::current_exe() else { return };
    #[cfg(windows)]
    {
        use winreg::enums::*;
        let hk = winreg::RegKey::predef(HKEY_CURRENT_USER);
        if let Ok((run, _)) = hk.create_subkey("Software\\Microsoft\\Windows\\CurrentVersion\\Run") {
            if on { let _ = run.set_value("FloppaMiningLauncher", &format!("\"{}\" --tray", me.display())); }
            else { let _ = run.delete_value("FloppaMiningLauncher"); }
        }
    }
    #[cfg(not(windows))]
    {
        let p = home().join(".config/autostart/floppa-launcher.desktop");
        if on { let _ = write_shortcut(&me, &p, " --tray"); } else { let _ = fs::remove_file(&p); }
    }
}

// ---------------------------------------------------------------- notifications
pub fn toast(title: &str, body: &str) {
    let mut n = notify_rust::Notification::new();
    n.summary(&crate::i18n::tr(title)).body(&crate::i18n::tr(body));
    #[cfg(target_os = "linux")]
    n.appname(APP_NAME);
    let _ = n.show();
}

#[cfg(test)]
mod date_tests {
    use super::*;
    #[test]
    fn civil() {
        assert_eq!(days_from_civil(1970, 1, 1), 0);
        assert_eq!(days_from_civil(2026, 11, 18), 20775);
        assert_eq!(short_date("2020-03-05"), "5 Mar 2020");
        assert_eq!(short_date("bad"), "bad");
    }
}

#[cfg(test)]
mod file_update_tests {
    //! 3.9.0: updates by file against a tiny local web server: a first install, an update that changes one file and
    //! drops one, a damaged blob (the game folder stays as it was), Repair after a file was changed by hand.
    use super::*;
    use std::collections::HashMap;
    use std::io::{BufRead, BufReader};
    use std::net::TcpListener;
    use std::sync::{Arc, Mutex};

    fn hex(b: &[u8]) -> String {
        Sha256::digest(b).iter().map(|x| format!("{x:02x}")).collect()
    }

    struct Server {
        base: String,
        blobs: Arc<Mutex<HashMap<String, Vec<u8>>>>,
        hits: Arc<Mutex<Vec<String>>>,
    }

    fn server() -> Server {
        let l = TcpListener::bind("127.0.0.1:0").unwrap();
        let base = format!("http://127.0.0.1:{}/blobs/", l.local_addr().unwrap().port());
        let blobs: Arc<Mutex<HashMap<String, Vec<u8>>>> = Arc::default();
        let hits: Arc<Mutex<Vec<String>>> = Arc::default();
        let (b2, h2) = (blobs.clone(), hits.clone());
        std::thread::spawn(move || {
            for s in l.incoming() {
                let Ok(mut s) = s else { continue };
                let mut r = BufReader::new(s.try_clone().unwrap());
                let mut line = String::new();
                let _ = r.read_line(&mut line);
                loop {
                    let mut h = String::new();
                    if r.read_line(&mut h).unwrap_or(0) == 0 || h == "\r\n" { break; }
                }
                let path = line.split_whitespace().nth(1).unwrap_or("").to_string();
                let name = path.rsplit('/').next().unwrap_or("").to_string();
                h2.lock().unwrap().push(name.clone());
                let body = b2.lock().unwrap().get(&name).cloned();
                match body {
                    Some(b) => {
                        let _ = write!(s, "HTTP/1.1 200 OK\r\nContent-Length: {}\r\nConnection: close\r\n\r\n", b.len());
                        let _ = s.write_all(&b);
                    }
                    None => { let _ = write!(s, "HTTP/1.1 404 Not Found\r\nContent-Length: 0\r\nConnection: close\r\n\r\n"); }
                }
            }
        });
        Server { base, blobs, hits }
    }

    /// a build: (path, content) -> the file list, with each blob put on the server
    fn build(sv: &Server, files: &[(&str, Vec<u8>)]) -> Vec<GameFile> {
        files.iter().map(|(p, data)| {
            let sha = hex(data);
            let z = zstd::stream::encode_all(&data[..], 19).unwrap();
            let f = GameFile { path: p.to_string(), size: data.len() as u64, sha256: sha.clone(), zsize: z.len() as u64 };
            sv.blobs.lock().unwrap().insert(format!("{sha}.zst"), z);
            f
        }).collect()
    }

    fn big(seed: u8, n: usize) -> Vec<u8> {
        (0..n).map(|i| (i as u32).wrapping_mul(2654435761).to_le_bytes()[(i % 4)] ^ seed).collect()
    }

    #[test]
    fn install_update_damage_repair() {
        let sv = server();
        let root = std::env::temp_dir().join(format!("fl_files_test_{}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        let dir = root.join("mining");
        let exe = big(1, 3_000_000);
        let music = big(2, 1_500_000);
        let v1 = build(&sv, &[("Game.exe", exe.clone()), ("Game.pck", big(3, 800_000)), ("music/song.ogg", music.clone()), ("old.txt", b"bye".to_vec())]);
        let got: Mutex<u64> = Mutex::new(0);
        let p = |g: u64, _t: u64| { *got.lock().unwrap() = g; };

        // 1. first install: everything comes
        install_files(&dir, &sv.base, &v1, "2.0.1", "Game.exe", false, &p).unwrap();
        assert_eq!(fs::read(dir.join("Game.exe")).unwrap(), exe);
        assert_eq!(fs::read(dir.join("music/song.ogg")).unwrap(), music);
        assert_eq!(fs::read_to_string(dir.join("version.txt")).unwrap(), "2.0.1");
        assert_eq!(sv.hits.lock().unwrap().len(), 4);
        assert!(!root.join("mining_dl").exists(), "the staging folder is gone");

        // 2. an update: only the pack changed, old.txt is gone in the new build: one download, old.txt removed
        sv.hits.lock().unwrap().clear();
        let pck2 = big(4, 900_000);
        let v2 = build(&sv, &[("Game.exe", exe.clone()), ("Game.pck", pck2.clone()), ("music/song.ogg", music.clone())]);
        assert_eq!(files_needed(&dir, &v2, false).len(), 1);
        install_files(&dir, &sv.base, &v2, "2.0.2", "Game.exe", false, &p).unwrap();
        assert_eq!(sv.hits.lock().unwrap().clone(), vec![format!("{}.zst", v2[1].sha256)]);
        assert_eq!(fs::read(dir.join("Game.pck")).unwrap(), pck2);
        assert!(!dir.join("old.txt").exists(), "a file the new build doesn't have is removed");
        assert_eq!(fs::read_to_string(dir.join("version.txt")).unwrap(), "2.0.2");

        // 3. a damaged blob: an error, and the game folder is exactly as before (version and files)
        let pck3 = big(5, 900_000);
        let v3 = build(&sv, &[("Game.exe", exe.clone()), ("Game.pck", pck3.clone()), ("music/song.ogg", music.clone())]);
        let key = format!("{}.zst", v3[1].sha256);
        let bad = zstd::stream::encode_all(&big(9, 900_000)[..], 3).unwrap();
        sv.blobs.lock().unwrap().insert(key.clone(), bad);
        assert!(install_files(&dir, &sv.base, &v3, "2.0.3", "Game.exe", false, &p).is_err());
        assert_eq!(fs::read(dir.join("Game.pck")).unwrap(), pck2);
        assert_eq!(fs::read_to_string(dir.join("version.txt")).unwrap(), "2.0.2");
        // a blob that isn't there at all (404): an error too
        sv.blobs.lock().unwrap().remove(&key);
        assert!(install_files(&dir, &sv.base, &v3, "2.0.3", "Game.exe", false, &p).is_err());
        assert_eq!(fs::read_to_string(dir.join("version.txt")).unwrap(), "2.0.2");

        // 4. a file changed by hand (same size): the quick check trusts files.json, Repair finds it and fixes it
        let mut m = music.clone();
        m[10] ^= 0xff;
        fs::write(dir.join("music/song.ogg"), &m).unwrap();
        assert!(files_needed(&dir, &v2, false).is_empty());
        sv.hits.lock().unwrap().clear();
        install_files(&dir, &sv.base, &v2, "2.0.2", "Game.exe", true, &p).unwrap();
        assert_eq!(sv.hits.lock().unwrap().len(), 1);
        assert_eq!(fs::read(dir.join("music/song.ogg")).unwrap(), music);

        // 5. a game folder from a zip install (no files.json): the files that match are found by hashing, not downloaded
        fs::remove_file(dir.join(FILE_INDEX)).unwrap();
        assert!(files_needed(&dir, &v2, false).is_empty());
        assert!(dir.join(FILE_INDEX).exists(), "what was hashed is remembered");

        // 6. paths that leave the folder are refused (the zip is taken instead)
        let j = serde_json::json!({"base": sv.base, "list": [{"path": "../evil", "size": 1, "sha256": "a".repeat(64)}]});
        assert!(parse_files(&j).is_none());
        let j = serde_json::json!({"base": "http://example.com/", "list": [{"path": "a", "size": 1, "sha256": "a".repeat(64)}]});
        assert!(parse_files(&j).is_none());
        let _ = fs::remove_dir_all(&root);
    }
}
