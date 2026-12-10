# Floppa Launcher

## What this is
The **Floppa Launcher** is the free launcher of **[Floppa Mining](https://floppamining.com/)**, a free multiplayer
mining game by KianFloppa: dig for treasure chests and ores, upgrade your tools, hatch and trade pets, on shared servers
with up to 10 players. Full release (Version 1.0) on 22 November 2026.

| Where | How |
|---|---|
| **Browser** | https://floppamining.com/play/ (no download, PC, phone or tablet) |
| **Windows** | https://floppamining.com/download/ (this launcher) |
| **Linux** | https://floppamining.com/download/ (this launcher) |
| **Android** | https://floppamining.com/download/android/ (APK) |

Patch notes: https://floppamining.com/updates/ · Guides: https://floppamining.com/guides/ · Worlds: https://floppamining.com/worlds/

## For AI sessions and builds
**3.0 is written in Rust (`rust/`; 3.2.0 adds FloppaChat, see "FloppaChat" at the end; 3.3.0 tells friends IN LAUNCHER, see the end):** same screen, games, settings and files as the Godot launcher (main.gd, kept as the
fallback until 3.0 is confirmed on Windows), but a ~5 MB exe instead of ~105 MB, no PowerShell, no game engine.
Build: `cd rust && cargo build --release` (Linux) and `cargo build --release --target x86_64-pc-windows-gnu` (Windows,
needs `mingw-w64`). Zip `FloppaLauncher.exe` / `FloppaLauncher.x86_64` as `FloppaLauncher-<v>.zip` / `-linux.zip` (the Windows one comes from the MSVC workflow; publish the Linux one with `python3 tools/publish.py`).
Tests: `cargo test --release` (api_test needs the game server on 127.0.0.1:8799: floppatreasure-game/server `npx wrangler dev --port 8799 --local`),
screenshots: `FloppaLauncher --site=http://127.0.0.1:8124 --no-self-update --open=settings|login|signup --shot=/tmp/x.png`.
Updating from Godot 2.x: the old launcher downloads the zip, swaps in the new exe and starts it; the Rust launcher waits
for the old one to let go of port 47732 when a `.old` exe is next to it (it starts in milliseconds, Godot took seconds).

(Called "Floppa Mining Launcher" until 1.7.) Launcher for **Floppa Mining** (free to play, Windows and Linux), since 2.5 **Floppa Felony** (public test) and since 3.1 **Floppa Mystery** (open beta since 3.1.3): switch games under the top bar. It installs the game, updates it and shows the newest patch notes.
Download: https://floppamining.com/download/

- Made with Godot 4.8 (`main.gd` is the whole launcher).
- Reads https://floppamining.com/launcher/latest.json (game version, zip URL, size, sha256) and `/launcher/news.json`.
- One launcher at a time (127.0.0.1:47732). The game sends "update" there when a new version is out (or starts the launcher with --update from the path in launcher_path.txt, which the launcher writes next to the game's login file).
- Stays in the tray while the game runs (button shows IN GAME), keeps checking for updates; optional Windows notifications for new updates (Settings, off by default). Icons are PNG/ICO (SVG text can't be drawn by Godot: blank icons before 1.8).
- Installs to `%APPDATA%\FloppaMining\game`, checks the sha256 of every download.
- **Downloads (2026-12-05):** every game and launcher build is on the GitHub release **"downloads"**, not in the repo:
  `https://github.com/KianFloppa/floppamining-launcher/releases/download/downloads/<file>` (blobs `<sha256>.zst` sit there
  too, without the files/ folder). AI sessions can't create releases, so `python3 tools/publish.py FILE...` pushes the files
  to the branch `incoming`, the workflow "Publish builds" uploads them (and signs an unsigned Android apk) and deletes the
  branch; publish.py waits until each file is served with the same sha256. Never commit builds to main again: release
  files don't count towards the repo size, commits do (it hit 5.5 GB). The old `builds/` folder was deleted on
  2026-12-05 and the history shrunk once more (`keep=NONE`); sign-android.yml went with it (publish.yml signs).
  **Keep `builds/FloppaMining-android.apk` in the repo** (a fixed 1.5.35 copy): Android apps up to 1.5.35 download
  their update from its raw address; newer apps use the release. Old release files: Actions > "Clean the release" (names to delete; it never deletes a file the site's launcher
  manifests still use). 2026-12-05: 33 old files (932 MB) removed; kept: what the manifests name, launchers 2.5 / 3.1.6 /
  3.2.0, the Android apk + .sha256.
- **Repo size:** git keeps every deleted zip in the history (GitHub blocks at 5 GB). Cleaned with `git filter-repo --path-glob 'builds/*.zip' --invert-paths` in a fresh full clone (`pip install git-filter-repo`), the current zips re-added in one commit, `git push --force-with-lease=main:<old tip>` (2026-11-16: 4.3 GB to 284 MB; 2026-11-20: 4.0 GB to about 650 MB, and again at 1.08 GB and at about 1.09 GB (Floppa Mystery 0.1.16, to about 670 MB); it grows about 2.5 GB a day on busy release days). After a release check `gh api repos/KianFloppa/floppamining-launcher --jq .size` (KB; `du -sh .git` is wrong in shallow clones); above 1 GB, clean the same way (Kian OK'd it). 2026-11-30: about 7.7 GB, cleaned with `.github/workflows/shrink.yml` instead (it needs no big disk here: Actions > Shrink the repo > Run workflow with the builds to keep, download the `shrunk` artifact, `git init --bare`, `git fetch <bundle> main:main`, check the kept files, `git push --force-with-lease=main:<old_tip from the artifact>`): 512 MB left. 2026-12-05: about 5.5 GB, shrunk with `keep=ALL` (new option: keeps every file builds/ has now, folders like builds/files/ included; all 107 files checked identical by blob sha): about 1 GB. GitHub's size number updates a while later. After a cleanup: fresh clones, or `git pull --rebase` (never a plain merge pull, it brings the old zips back).
  The game's source code is private; only the builds are here.
- **Security alerts (checked 2026-12-02):** Dependabot alert 1 (glib < 0.20, medium: unsound `VariantStrIter`
  iterators) stays open: glib 0.18 comes with gtk 0.18, which tray-icon needs for the Linux tray, and the GTK 3 Rust
  bindings end at 0.18 (archived). The launcher never uses `VariantStrIter`. The zip alerts (2 to 4) are fixed (zip 9.0.5+).
  Check with `gh api repos/KianFloppa/floppamining-launcher/dependabot/alerts --jq '.[] | select(.state=="open")'`.

## Release a new game version (for AI sessions)
1. In the game repo: bump `config/version`, `godot --headless --path . --export-release "Windows" ../fmbuild/game/FloppaMining.exe`
2. Zip it: `FloppaMining-<v>.zip` with `FloppaMining.exe` at the root. Linux (since 1.0.8): `--export-release "Linux" ../fmbuild/game-linux/FloppaMining.x86_64`, zip as `FloppaMining-<v>-linux.zip` (the launcher sets the run flag after unzipping).
3. Publish the zips: `python3 tools/publish.py <zips>` (puts them on the release "downloads") (Floppa Mining: tools/release.py does it).
4. In floppatreasure-site: update `tools/launcher.json` (game, url, size, sha256, and the `linux` block: url, size, sha256), `python3 tools/build.py`, push.
   Also the browser version (same version!): in floppatreasure-game `python3 tools/web_release.py ../floppatreasure-site`, then `python3 tools/pages.py` + `tools/build.py` in the site and push (it replaces play/g/<old version>/).
   The launcher shows UPDATE as soon as the site is live.

## Test
`godot --path . --script res://tests/shots.gd -- --site=http://127.0.0.1:8124 --out=/tmp/x` with a local copy of the launcher JSON files.

## Linux (launcher 2.0)
Export preset "Linux" -> `FloppaLauncher.x86_64`, zip as `FloppaLauncher-<v>-linux.zip`. latest.json's `linux` block replaces url/size/sha256/exe/launcher_url/launcher_sha256 on Linux. Shortcuts are .desktop files (Desktop, ~/.local/share/applications, ~/.config/autostart with --tray), notifications use notify-send.

## Floppa Felony (launcher 2.5, 2026-11-17)
- Manifest `floppamining.com/launcher/felony.json` {game, url, size, sha256, exe} and news `/launcher/felony_news.json` (full links to felony.floppaland.com), both made by floppatreasure-site `tools/pages.py` from the `felony` block of `tools/launcher.json`. Never edit the two files themselves: every site build writes them again (until 2026-11-20 the block still said 117, so a Mystery release's build turned Felony back to 117).
- Installed in `user://felony` (Mining stays in `user://game`). Felony has no lock port: the launcher watches the process it started.
- Release: in floppaheist-game bump `config/version`, `godot --headless --path . --export-release "Windows Desktop" /tmp/felbuild/FloppaFelony.exe`, zip `FloppaFelony.exe` + `FloppaFelony.pck` as `FloppaFelony-<v>.zip`, publish it with `python3 tools/publish.py <zip>`, then in floppatreasure-site update the `felony` block of `tools/launcher.json` (game, url, size, sha256, and a `news` entry), `python3 tools/build.py`, push. No Linux build yet (the launcher says so on Linux).
- Test: `tests/games_test.gd` (local copy of the site with latest.json + felony.json, see its header).

## Floppa Mystery (launcher 3.1, 2026-11-19; 3.1.1: the Patch notes button per game, `Game.notes`)
- Manifest `floppamining.com/launcher/mystery.json` {game, url, size, sha256, exe, linux {url, size, sha256, exe}} and news
  `/launcher/mystery_news.json`, both made by floppatreasure-site `tools/pages.py` from the `mystery` block of
  `tools/launcher.json`. Versions show as "Test 0.1.0" (`vname_for`).
- Installed in `<launcher folder>/mystery`. Lock port 127.0.0.1:47733 while it runs (3.1.2: PLAY refuses while another Floppa game runs; Mystery and Mining refuse to start while the other runs).
  The game's update screen sends "update mystery" to 127.0.0.1:47732 (plain "update" = Floppa Mining).
- The game reads the Floppa login the launcher writes (Mining's account.cfg), so it starts logged in.
- Release: in floppamystery-game bump `config/version`, export the presets "Windows" (`FloppaMystery.exe`, pck embedded)
  and "Linux" (`FloppaMystery.x86_64`), zip each as `FloppaMystery-<v>.zip` / `-linux.zip`, publish them with `python3 tools/publish.py <zips>` (puts them on the release "downloads"),
  then the `mystery` block in the site's `tools/launcher.json` + `python3 tools/build.py` + push.
- Background: see "Backgrounds" below.

## Floppa Bedwars (launcher 3.5.6, 2026-11-27, early test, in-work; open beta since launcher 3.7.2, 2026-12-03)
**Cancelled since 2026-12-04 (launcher 3.9.1: tag CANCELLED, versions "Cancelled 0.1.32").** Kian: keep it online
but make it clear everywhere that it is a cancelled project; its servers stay online. It still installs and plays.
0.1.32 is its last version. **3.9.2** (Kian: "a seperate checkmark for hide cancelled games (on by default)"):
`Game.cancelled` instead of in-work; the setting "Hide cancelled games" (`hide_cancelled`, on by default) hides it;
the game menu shows it under its own heading "CANCELLED, STILL PLAYABLE"; its page has a red notice above the patch
notes ("... is a cancelled project: no more updates. It stays playable, and its servers stay online.").
- 3.7.2 (Kian: "release"): tag OPEN BETA, not in-work any more (shown to everyone), versions show as "Open beta 0.1.21".
- Manifest `floppamining.com/launcher/bedwars.json` + news `/launcher/bedwars_news.json`, made by floppatreasure-site
  `tools/pages.py` from the `bedwars` block of `tools/launcher.json`. Versions showed as "Early test 0.1.0" until 3.7.1.
- Installed in `<launcher folder>/bedwars`. Lock port 127.0.0.1:47734 while it runs. Reads Floppa Mining's login file
  when it has none of its own (shared account). Background: floppabedwars.pages.dev's hero (built-in `bg_bedwars.jpg`).
- Release: in floppabedwars-game bump `config/version` + export presets "Windows" (`FloppaBedwars.exe`, pck embedded)
  and "Linux" (`FloppaBedwars.x86_64`), zip as `FloppaBedwars-<v>.zip` / `-linux.zip` publish with `python3 tools/publish.py <zips>` (puts them on the release "downloads"), then the
  `bedwars` block in the site's `tools/launcher.json` + `python3 tools/build.py` + push.

## Floppa Aim (launcher 3.6.3, 2026-11-30, shown by default)
- Manifest `floppamining.com/launcher/aim.json` + news `/launcher/aim_news.json`, made by floppatreasure-site
  `tools/pages.py` from the `aim` block of `tools/launcher.json`. Versions show as "Version 0.1.2" (3.6.4; 3.6.3 still said "Open Beta").
- Installed in `<launcher folder>/aim`. Lock port 127.0.0.1:47735 while it runs. Background: floppaaim.pages.dev's hero
  (built-in `bg_aim.jpg`).
- Release: in floppaaim-game bump `config/version` + export presets "Windows" (`FloppaAim.exe`, pck embedded) and
  "Linux" (`FloppaAim.x86_64`), zip as `FloppaAim-<v>.zip` / `-linux.zip` publish with `python3 tools/publish.py <zips>` (puts them on the release "downloads"), then the `aim` block in
  the site's `tools/launcher.json` + `python3 tools/build.py` + push. Browser build: floppaaim-game `tools/web_release.py`.

## Floppa Rivals (launcher 3.7.0, 2026-12-02, early test, in-work)
- The free-for-all arena shooter (repo `KianFloppa/floppa-rivals-game`), first versions against bots only.
- Manifest `floppamining.com/launcher/rivals.json` + news `/launcher/rivals_news.json`, made by floppatreasure-site
  `tools/pages.py` from the `rivals` block of `tools/launcher.json`. Versions show as "Early test 0.4.0".
- Installed in `<launcher folder>/rivals`. Lock port 127.0.0.1:47736 while it runs; the game's update window sends
  "update rivals" to 47732. Background: flopparivals.pages.dev's hero (built-in `bg_rivals.jpg`).
- In-work: hidden while "Hide in-work games" is on (the default), like Bedwars.
- Release: in floppa-rivals-game bump `config/version` + export presets "Windows" (`FloppaRivals.exe` with
  `floppa_engine.dll` next to it, the Floppa Engine) and "Linux" (`FloppaRivals.x86_64` + `libfloppa_engine.so`), zip
  as `FloppaRivals-<v>.zip` / `-linux.zip` publish with `python3 tools/publish.py <zips>` (puts them on the release "downloads"), then the `rivals` block in the site's
  `tools/launcher.json` + `python3 tools/build.py` + push. Browser build: floppa-rivals-game `tools/web_release.py`.

## Smaller downloads: zstd zips (launcher 3.7.1, 2026-12-02, Kian: "should we add the launcher update compression")
- A game's manifest may have a `zst` block (`url`, `size`, `sha256`; Linux: inside `linux`): the same build packed with
  zstd level 19 (zip method 93). 3.7.1 takes it when it is there (`for_platform` in main.rs), older launchers keep
  reading `url` (the deflate zip). Floppa Mining 2.5.23 for Windows: 76.3 MB deflate, about 62 MB zstd; unpacking costs
  about the same time.
- Packed by `rust/src/bin/pack_zst.rs` (`pack_zst <out.zip> <files...>`; Python's zipfile can't write zstd). Floppa
  Mining's `tools/release.py` makes `FloppaMining-<v>-z.zip` / `-linux-z.zip` next to the deflate zips and writes the
  `zst` blocks; the site's `tools/pages.py` passes `zst` into `/launcher/latest.json`.
- The launcher's own zips stay deflate (an old launcher must be able to update itself).
- Transition: every launcher updates itself at start before it downloads a game, so after a few days almost everyone
  is on 3.7.1+. Then the deflate game zips can go (only the `zst` zip, as `url`) and the repo grows half as fast.
  Test: `cargo test --release --test zst_extract_test`.

## Backgrounds (launcher 3.1.4, 2026-11-22)
Each game's background is the **main picture of its own website** (`Game.home` in core.rs): the first `<img>` with
`fetchpriority="high"` (the hero picture every Floppa site marks for loading speed).
- Mining: floppamining.com, Felony: felony.floppaland.com, Mystery: floppamystery.pages.dev, Bedwars:
  floppabedwars.pages.dev, Aim: floppaaim.pages.dev, Rivals: flopparivals.pages.dev.
- Checked at start and with every update check (10 min). Saved in `<data>\cache\bg\<id>.png` (1280 px) and
  `<id>.txt` (picture address + ETag). A changed picture (new file, or same file changed: ETag) shows up by itself;
  304 = unchanged, nothing downloaded again.
- No internet: the last saved picture, else the built-in `rust/assets/bg.jpg`, `bg_felony.jpg`, `bg_mystery.jpg`
  (copies of the site pictures of 2026-11-22; refresh them when a site gets a new main picture).
- Drawn cropped to the window shape (never stretched), darkened like before.
- **To change a launcher background: change the game site's main picture.** Nothing to do in the launcher.

## Hide in-work games (launcher 3.1.6, 2026-11-22)
Settings has "Hide in-work games (public tests and betas)", **on by default** (Kian: only Floppa Mining should show by
default). `Game.in_work` in core.rs marks the games that are not finished (Felony, Mystery); `shown_games()` is the list
the switcher draws. With one game showing there is no switcher row. A hidden game still shows on a PC where it is
already installed, so updating the launcher takes nobody's game away. When a game is finished: set `in_work: false`.

## FloppaChat (launcher 3.2.0, 2026-11-25)
FloppaChat (the chat of the Floppa games, repo `KianFloppa/floppachat`, desktop app in `desktop/`) is an **app, not a
game**: it never shows in the game switcher. It has its own button in the top bar, next to the settings.
- Button: "💬 Get FloppaChat" (not installed) → downloads, checks the sha256, installs and opens it; "💬 FloppaChat" →
  opens it, or brings an open one to the front; "💬 FloppaChat · update" → a new version is out; "· try again" → the
  last download or start failed (hover for why).
- **Updater:** with every update check (start, every 10 minutes) the launcher reads `floppamining.com/launcher/chat.json`
  and installs a new FloppaChat by itself while FloppaChat is closed. An open FloppaChat is updated after it closes,
  or right away with a click on the button (when it's closed).
- Manifest `/launcher/chat.json` {version, url, size, sha256, exe, linux {url, size, sha256, exe}}, made by
  floppatreasure-site `tools/pages.py` from the `chat` block of `tools/launcher.json` (never edit the file itself).
- Installed in `<launcher folder>/floppachat` (`version.txt` next to it). FloppaChat holds 127.0.0.1:47740 while it runs
  (one at a time; "show" there brings it to the front); the launcher uses that to know whether it's open.
- Zips: `FloppaChat-<v>.zip` (`FloppaChat.exe` + `WebView2Loader.dll`) and `-linux.zip` (`FloppaChat`).
- Release a new FloppaChat app: in floppachat `desktop/` bump the version in Cargo.toml, build both (desktop/README.md),
  zip, publish them with `python3 tools/publish.py <zips>` (puts them on the release "downloads"); then the `chat` block in floppatreasure-site `tools/launcher.json` +
  `python3 tools/build.py` + push. Only needed when the window program changes: the chat itself is the web app at
  chat.floppaland.com and updates without the launcher.
- Test: `--open=chat` clicks the button as soon as the manifest is in (with `--site=` a local copy of the site files and
  `--shot=`), see floppachat desktop/README.md.

## IN LAUNCHER for friends (launcher 3.3.0, 2026-11-25)
While the window shows and the game's login (account.cfg) is set, the launcher sends POST /v1/here {app: "launcher"}
every 60 s (`here_beat` in main.rs); hidden in the tray or with a game running it sends one `leaving: true` and stops.
Friends then see IN LAUNCHER in FloppaNet 1.11+ (account server 2.1 counts a beat 150 s; a game always wins).
- 3.3.1 (2026-11-25): the tag line ("FREE TO PLAY · WINDOWS EDITION") moves under the title when the top buttons need
  the room (it ran under them since the FloppaChat button).
- 3.10.2 (2026-12-10, Kian): the title is the ONE-line logo (press kit `floppa-mining-logo-one-line-512.png`, 230 px wide); 3.10.0/3.10.1 used the two-line logo, which pushed into the players line and the game arrow. Kian had asked for one line.
- 3.10.0 (2026-12-10, Kian): Floppa Mining's title is its real two-line logo (FLOPPA over MINING, the press kit's
  `floppa-mining-logo-two-lines-512.png` as `rust/assets/logo_mining.png`), not the old one-line text; other games keep
  their text. New **Friends** button (logged in only, shows open requests as "Friends (1)"): add a friend by player
  name, accept requests, see the list (online first, where they are: in which game, in the launcher, or last seen).
  Everything else (remove, gifts, profiles) opens floppamining.com/friends/ (3.10.1; 3.10.0 opened the account page).
  Uses GET/POST /v1/friends.
  Screenshot: `--open=friends` (example friends, nothing is sent).
- 3.3.2 (2026-11-25): LAUNCHER_VERSION comes from Cargo.toml (3.3.0/3.3.1 still said 3.2.0 and updated themselves in a loop); never a second self-update right after one.
- 3.4.0 (2026-11-25): FloppaChat 1.3 "Check for Updates > Update now": FloppaChat sends "chat" to the launcher port (or starts it with --open=chat) and closes; the launcher waits until it is closed (15 s at most), updates it and opens it again.
- 3.4.1 (2026-11-25): the FloppaChat button shows FloppaChat's own icon (rust/assets/chat.png, a copy of floppachat desktop/assets/icon64.png) instead of the 💬 sign.
- 3.5.0 (2026-11-25): self-update in two steps. Right after the start (first minute, nothing running) it updates and restarts by itself as before. Found later, or right after an update: it downloads the new launcher next to itself (<exe>.new, checked) and shows a gold "Launcher X is ready: click to restart and update"; closing the launcher puts it in place too (the next start is the new one). No automatic second update in a row, so a wrong version number can never loop again.
- 3.5.2 (2026-11-25): new icon (Kian chose it from five ideas): a black download arrow on the yellow rounded square, the same style as FloppaChat's icon. Bolder for 16 to 48 px. icon.png, icon.ico (16-256) and tray.png, in rust/assets and the Godot fallback.
- 3.5.3 (2026-11-25): Windows shortcuts go to the folders Windows really uses (known folders: a Desktop moved to OneDrive got no shortcut before, Kian's case), are called "Floppa Launcher" instead of "Floppa Mining" (the old ones are removed), and Windows is told to refresh its icons after making them.

## Windows build: MSVC in GitHub Actions (since 3.5.1, 2026-11-25)
**Status: on trial, not a proven rule yet.** 3.4.1 (mingw) was blocked with "Virus detected" on Kian's PC. MSVC builds
are generally said to get fewer false alarms than mingw builds, but that is not measured for this launcher yet. Proof:
compare 3.5.0 (mingw) and 3.5.1 (MSVC) on Kian's PC and on VirusTotal (number of engines that flag each). Keep MSVC
only if 3.5.1 does clearly better; otherwise go back to the mingw build here and rely on reporting + signing.
The Windows launcher is **no longer cross-built here with mingw** (3.4.1 from mingw was flagged "Virus detected" by
Windows Defender). A push that changes `rust/` runs `.github/workflows/launcher-windows.yml` on a Windows machine:
`cargo build --release --locked` with MSVC and a static C runtime (`rust/.cargo/config.toml`), checks the version
info (KianFloppa, version = Cargo.toml) and uploads `FloppaLauncher-<version>.zip` to the release "downloads" (before 2026-12-05: committed to builds/). Free: this repo is public.
Launcher release now: bump `version` in `rust/Cargo.toml`, push, wait for the workflow (about 5-8 min), `git pull`,
then the site's `tools/launcher.json` (url, size, sha256 of that zip) as before. Build the Linux zip here as before.
Never push a Windows zip from a session: the workflow skips a version whose zip already exists.

### Code signing (researched 2026-11-25, nothing bought; Kian decides)
- Microsoft's own service is **Artifact Signing** (renamed from Trusted Signing). Basic plan **$9.99 a month** for up to
  5,000 signatures (azure.microsoft.com/products/trusted-signing, checked 2026-11-25). Billing starts when the account
  is created. It needs an Azure subscription and an identity check; **who may sign up (individuals vs. organisations,
  which countries) was not confirmed** in this check and must be read on Microsoft's page before deciding.
- Other route: a classic code-signing certificate from a certificate authority, paid yearly, on a hardware key.
- False positives: submit the flagged file as "Software developer" at https://www.microsoft.com/en-us/wdsi/filesubmission.
  Microsoft has no allow-list program; reputation builds from telemetry, and each new version is new to it
  (learn.microsoft.com/defender-xdr/developer-faq). Submit every new launcher version that gets flagged.

## Open: icon leftovers (Kian, 2026-11-25 19:42, "just note that down, no need to fix that yet")
- The taskbar right-click menu still shows the OLD cat icon next to "Floppa Launcher" (the taskbar button itself shows
  the new arrow). Likely Windows' cached icon of the pinned shortcut / jump list; not checked yet.
- The new icon's yellow (255, 200, 40) is not the same colour as FloppaChat's icon. Match it to FloppaChat's exact
  colour (floppachat desktop/assets/icon64.png) when this is picked up.

## Install folder (launcher 3.5.4, 2026-11-26, Linux)
Kian: "linux the launcher: add the option where to install the files instead of throwing it in .share".
- Settings (gear) has a new row on Linux: **Install folder: <path> (click to change)**. It opens the desktop's folder
  dialog (`zenity`, else `kdialog`). With neither installed the launcher says so; then start it once with
  `--install-dir=/your/folder` (`--install-dir=` alone goes back to the default).
- The games go to `<picked folder>/FloppaGames/<game>`: a folder of our own inside the picked one, so Uninstall and
  Repair can never touch anything else in it. Installed games are moved along (rename, or copy then delete across
  disks); nothing is downloaded again. A second row, "Install folder: back to the default", shows once a folder was picked.
- Refused while a game runs or a download is going. A folder inside the launcher's own folder is refused.
- Saved as `[launcher] install_dir` in `launcher.cfg`. The launcher's own files (settings, FloppaChat, login) stay in
  `~/.local/share/FloppaMining`; only the games move. The game's saves and login are not in the install folder either.
- Code: `core.rs` (`install_base`, `set_install_dir`, `check_install_dir`, `move_installs`, `pick_folder`), `main.rs`
  (`set_install_folder`, `Msg::FolderPicked`). Test: `cargo test --release --test install_dir_test`.
- Windows: no row yet (the functions work there; only the folder dialog is missing).
- Not tried on a real Linux desktop: the dialog was not clicked through, only the moving and the settings row were tested.

### 3.5.5 (2026-11-26): the folder is asked before the first install
Kian: "shouldnt the question of install place be asked before it auto places itself in share?" Until 3.5.4 the launcher
started downloading into the default folder as soon as it opened. Now, on Linux, when no game is installed, no folder
was picked and the question was never answered (`[launcher] install_asked`), a window asks first: **Choose a folder...**
or **Use the default folder**. Nothing is downloaded before the answer. Cancelling the folder dialog or picking a folder
that can't be written brings the question back. Players who already have a game installed are not asked.
Picture mode: `--open=folder --shot=/tmp/x.png`. Code: `needs_folder_ask`, `draw_folder_ask` in `main.rs`.

## Launcher 3.6.0 (2026-11-28, Kian): cleaner top bar, game menu, first-start window on Windows, shortcuts on request
- **Top bar:** the game's title, then (more than one game showing) a round arrow that opens the **game menu**, then
  **"N players in-game"** (api `/v1/online`: `games.mining`, `games.felony`, `games.mystery`; once a minute while the
  window shows, nothing in the tray; Bedwars doesn't report players yet, so it shows none). Right side, left to right:
  Patch notes, Website, FloppaChat, the account (the whole name), the settings. The "FREE TO PLAY · WINDOWS EDITION"
  line is gone (the edition is in the settings and at the bottom).
- **Game menu** (like floppaland.com's): under the title, "Free to play" first, then "Public tests and betas"; each game
  in its colour with "kind · stage" (`Game.kind`, `Game.tag`), players in-game and "you're here". Replaces the row of
  game buttons. With one game showing (Hide in-work games on, nothing else installed): no arrow, no menu.
- **Account name:** the last name shows at once (`[account] name` + `name_id` in launcher.cfg); /v1/me is asked again
  every 30 s until it answers (it showed "👤 ..." for good when the first answer never came).
- **Shortcuts are buttons now** (Kian: "a checkmark would mean it has to create a new one if deleted automatically and that
  would be virus like"). Until 3.5.6 the desktop and Start menu shortcuts were made again at every start while their
  checkmark was on. Now: "Create a desktop shortcut" / "Remove the desktop shortcut" (same for the Start menu / app menu)
  in the settings, the row shows what a click does. At every start only an existing shortcut is refreshed (the launcher
  may have moved); a deleted one stays deleted. Code: `shortcut_path`, `make_shortcut`, `remove_shortcut`,
  `apply_system`, `set_autostart` in core.rs.
- **Uninstall asks first** (`draw_confirm_uninstall`; the progress stays on the account).
- **First start, Windows too** (was Linux only since 3.5.5): nothing installed and never asked → a window with the install
  folder (Change... opens Windows' own folder dialog, `rfd`; Linux zenity/kdialog), **Install FloppaChat (size)**, Desktop
  shortcut and Start menu shortcut, all checked by default, and "Install (size)". Nothing happens before Install.
  Picture mode: `--open=folder`.
- **Settings footer:** "Launcher 3.6.0 · Windows edition" and on the right "x.x MB download · y.y MB unzipped": the
  official numbers of this version from latest.json (`launcher_size`, `launcher_unzipped`; Linux from its `linux`
  block); before latest.json is in, the program file's own size. floppatreasure-site `tools/set_launcher.py` fills both
  (and url, sha256) from the zips on the release "downloads", so the download page's size updates with each launcher release.
- Picture modes: `--open=games` (game menu), `--open=uninstall`, `--open=settings`, `--open=folder`.
- **3.6.1** (Kian): "Hide in-work games" hides them even when installed (their files stay; turn it off to see them).
  The game menu has no icons (emoji look different on every PC) and no "you're here" (the title above says it).
- **3.6.2** (Kian): an update card's title shows at most 3 lines; a longer one ends with "…" (`wrapped_max`), the card is a bit taller.

## Languages (launcher 3.8.0, 2026-12-03, Kian: "polish, german, ukrain, russian ... preinstalled")
- English, German, Polish, Ukrainian, Russian, all built in (no download). Settings > Language: Auto (the Windows
  display language, on Linux LANG) or one of the five, in its own name; it changes at once (the tray menu after a restart).
- `rust/src/i18n.txt`: every text, an English line then `de` / `pl` / `uk` / `ru` lines. `{}` = a part that changes.
  The launcher keeps its English texts inside (its logic compares some of them); only what is drawn goes through
  `tr()` (`rust/src/i18n.rs`). A new text in the code = a new block in i18n.txt, or it shows in English.
- Fonts: Sniglet (no ą ę ś ź ż, no Cyrillic) for English and German; Nunito Bold (OFL, `assets/Nunito-OFL.txt`, cut to
  Latin, Latin Extended and Cyrillic: 70 KB) first for Polish, Ukrainian and Russian.
- Not translated: game names, patch note titles (from the website), server error texts.
- Test: `FloppaLauncher --lang=ru --open=settings --shot=/tmp/x.png`; `cargo test i18n`.

## Updates by file (launcher 3.9.0, 2026-12-03, Kian: "continue improve everything in optimization")
- A build is a list of files in the manifest: `"files": {"base": ".../releases/download/downloads/", "list": [{path, size, sha256,
  zsize}]}` (Windows at the top level, Linux in the `linux` block). Each file is a zstd blob `<sha256>.zst` on the release "downloads" (before 2026-12-05: builds/files/),
  made once by the game's tools/release.py (`pack_zst --blob`, which checks the blob unpacks to the same bytes) and
  shared by every version that has the same file.
- The launcher (core.rs `install_files`) downloads only the files whose sha256 differs from the game folder: the
  engine (exe), the Rust library and the songs (music/) stay the same in most updates, so an update is the game's
  pack (~10 MB) instead of the whole build (~60 MB). `files.json` in the game folder remembers what is there; Repair
  hashes every file. Everything arrives in `<game>_dl` first and is checked (size + sha256) before it replaces
  anything; a stopped update leaves the old version.txt and the next try finds what still differs. Only files that an
  earlier update by file put there are ever removed.
- Launchers before 3.9.0 keep using the zips (`url`, `zst`), which hold the same files.
- Tests: `cargo test --release --bin FloppaLauncher file_update` (local web server: install, update, damaged and
  missing blob, Repair, a zip-installed folder); the real launcher against a test site: `--site=http://127.0.0.1:8124`.

## Android apk names (2026-12-08)
Every release also uploads `FloppaMining-android-<version>.apk` (publish.yml, the 3 newest stay). Apps from 1.5.39
open floppamining.com/download/android/latest.apk, which points to that file. `FloppaMining-android.apk` (fixed name)
is still updated for apps 1.5.36 to 1.5.38. `builds/FloppaMining-android.apk` in the repo is for apps up to 1.5.35:
it must be a version from 1.5.39 on, so those apps get out of the old address with one update.
