# Building and changing Finish Island

This file is for whoever comes next - a developer, or an AI tool asked to change this app. It
describes the tree as it actually is, not as it should be. If the code and this file disagree, the
code wins; fix the file.

Finish Island is a Windows desktop "island" (the capsule at the top of the screen) built on
**Nova Island**, which is GPL-3.0. The licence and the original copyright notices stay. Nothing
user-visible may say "Nova" except the single credit line in Credits, the internal class names, and
the "IDM Nova" wording that maps to "Download manager".

## What it is built with

- **Rust** (stable, MSVC target `x86_64-pc-windows-msvc`) - all the native work: windows, tray,
  startup, screen capture for the glass, media sessions, WinHTTP, the updater, the accounts client.
  Workspace: `nova-next/`.
- **HTML/CSS/JavaScript** - everything you see. The island itself, the Settings window, the mini
  player, the Radio and Tasks windows. No framework, no bundler: plain files, loaded into WebView2
  from memory.
- **WebView2** - the embedded Chromium. Every window is a WebView2 window; the pages are served from
  a virtual host, `https://nova.island/`, by `nova-web`.
- **NSIS** - the installer (`nova-next/installer/`), built on CI with `makensis`.
- **Cloudflare Workers + Durable Object (SQLite)** - the accounts/plans/themes service. Separate
  from the app, deployed separately. See below.

### Folder layout

```
nova-next/                     the Rust workspace (all native code)
  crates/nova-app/             the app: main window loop, island window, Settings/Radio/Tasks
                               windows, tray, startup, router (every IPC channel), prefs window,
                               files (native dialogs), theme import, game mode (game.rs)
  crates/nova-core/            features (settings), settings store, HTTP (WinHTTP), logging, JSON
  crates/nova-services/        updater, accounts client (accounts.rs), plugins
  crates/nova-sys/             Windows system facts: media sessions (GSMTC), battery, network,
                               Bluetooth, privacy dots, clipboard, screen
  crates/nova-web/             WebView2 host: window creation, the nova.island resource handler,
                               the IPC bridge, the media-folder server (MEDIA_DIR)
  crates/nova-assets/          embeds the pages and fonts, and applies the per-file PATCHES that
                               turn the upstream pages into this build
  crates/nova-render/          Direct2D/DWM helpers used by the mini player and other native bits
  crates/nova-prayer/          prayer-time maths (tested)
  crates/nova-sign/            signing helpers
  installer/                   NSIS script + MSIX bits
index.html, style*.css,
renderer.js, views/, fonts/    the island page
prefs/                         the Settings window (index.html, prefs.js, prefs.css, preload.js)
mini/, site/, promo/           the mini player page, the website, promo material
nova-next/pages/               THIS BUILD'S versions of pages and styles (prefs-4.css,
                               themes-*.js, prefs-sections.js, style-3.css additions). The build
                               script copies these over the upstream files; edit here, not in prefs/
```

**Rule of thumb:** if a file exists under `nova-next/pages/`, that copy is the one that ships. The
upstream file next to it is the base, kept for diffing.

## Building it on a clean Windows machine

Install:

1. **Rust** (stable) with the MSVC toolchain: <https://rustup.rs> then
   `rustup target add x86_64-pc-windows-msvc`.
2. **Visual Studio Build Tools** with "Desktop development with C++" (the linker and Windows SDK).
3. **WebView2 runtime** - present on Windows 11; on Windows 10 install the Evergreen runtime.
4. For the installer only: **NSIS** (`choco install nsis`) and **Python 3** with `pillow`
   (`python -m pip install pillow`).

Then:

```
cd nova-next
cargo build --release -p nova-app          # ~6-10 min cold, ~1-2 min warm
```

The executable lands at `nova-next/target/release/nova-island.exe`. Run it directly; a copy run from
`target/` keeps its own settings in `target/data`, never the installed app's.

Tests that must stay green:

```
cargo test --release -p nova-prayer -p nova-core
```

Installer (on Windows, after the release build):

```
powershell -ExecutionPolicy Bypass -File installer\build.ps1
```

Output: `nova-next/target/dist/Finish-Island-Setup-<version>.exe` (plus `symbols/`).

## Cutting a release

1. Bump the version in **three** places, together: `nova-next/crates/nova-app/Cargo.toml`,
   `nova-next/crates/nova-services/Cargo.toml`, and the `nova-app` / `nova-services` entries in
   `nova-next/Cargo.lock`. The app reads its version from `CARGO_PKG_VERSION`, so a mismatch shows
   the wrong number in the title bar.
2. Commit and push to `main`. CI (`.github/workflows/build.yml`) builds on `windows-latest` and
   uploads two artifacts: `nova-island-exe` and `nova-island-setup`.
3. Publish, in this order, and do not skip a step:
   - create the release as a **draft/prerelease** with `target_commitish` set to the full 40-character
     commit SHA (a short SHA or a branch name is not acceptable);
   - upload `Finish-Island-Setup-<version>.exe`, `latest.yml`, and `notes.md` (Arabic first, then
     English);
   - verify each asset is `uploaded`, re-download the installer and compare its sha512 with the
     local file;
   - PATCH the release to `{draft: false, prerelease: false, make_latest: "true"}`;
   - verify `releases/latest` is the new tag, that the public
     `releases/latest/download/latest.yml` answers 200 and carries the same version, size and
     sha512, and that the tag points at the same commit.
4. `latest.yml` must contain `version`, one `files[]` entry with `url`, `sha512` and `size`, then
   `path`, `sha512`, `releaseDate`. The in-app updater refuses anything that does not match the
   published manifest, so a wrong hash is a silent "no update".

Nothing goes to `releases/latest` unless it is meant to be the build every user gets.

## The accounts service

A Cloudflare Worker with one Durable Object that holds SQLite. It owns accounts, plans, activation
codes and the paid themes' CSS. The app is a client; every entitlement decision is made by the
service on each request, never by the app.

- **Source:** `worker.mjs` (deployed separately from this repo, kept with the operator).
- **Address:** `https://finish-island-accounts.finish-island.workers.dev` (the app's
  `nova-services/src/accounts.rs`; a user can override it in Settings › المظاهر › متقدم).
- **Endpoints:** `/api/signup`, `/api/login`, `/api/logout`, `/api/me`, `/api/recover`,
  `/api/reset`, `/api/password`, `/api/plans`, `/api/redeem`, `/api/themes`, `/api/theme-css`,
  and the owner-only `/api/admin/code`, `/api/admin/codes`, `/api/admin/plan`, `/api/admin/users`,
  `/api/admin/grant`, `/api/admin/user-days`, `/api/admin/days`, `/api/admin/revoke`,
  `/api/admin/delete`. Two more need the deploy secret instead of a session: `/api/owner-code`
  (mint a code) and `/api/owner-report` (read-only list of users and codes).
- **Deploy:** `wrangler`-style deploy through the Cloudflare API with the token kept outside the
  repo. The secret is a Cloudflare API token with Workers deploy rights; it lives in the operator's
  vault (`/home/sandbox/.vault/cloudflare-api-token-workers-deploy-48de52/password` on the build
  machine), **never in the repo and never in a message**. The worker also has a `BOOTSTRAP` secret
  used to create the first owner account and to mint codes.
- A worker's new version lags the upload by roughly a minute; wait before testing.

## Settings the app stores, and the theme format

Settings are one JSON file: `%APPDATA%\dynamic-nova\features.json` (a copy run from `target/` uses
`target/data/features.json`). Keys, defaults and order live in `nova-core/src/features.rs`; the app
and the pages both read the same list. Add a setting by adding its default there and reading it with
`feat("name")` in a page or `features.get()["name"]` in Rust - a key with no behaviour is a bug.

A theme is a CSS file with one block:

```css
[data-theme="mytheme"]{
  --th-bg:#101418; --th-deco:radial-gradient(...); --th-line:rgba(...,.5); --th-line-w:1px;
  --th-text:#eef2f7; --th-soft:rgba(...,.7); --th-hi:#7fd4c1; --th-accent:127,212,193;
  --th-r:22px; --th-r-lg:28px; --th-prev:#0d1117;
}
```

`--th-accent` is an `r,g,b` triple (used inside `rgba()`), the rest are normal CSS values. Imported
themes are stored in the `userTheme` / `userThemeCss` settings. Paid themes are served by the
accounts service (`/api/theme-css?id=`) and only to an account whose plan is live.

**Paid themes also need their palette in the app** (`nova-next/pages/prefs/prefs-4.css`,
`#themes-page .th-stage[data-theme="…"]`), because a preview is drawn before the theme is unlocked
and the CSS has not been fetched yet. Without it the card renders as an empty black capsule.

## Gotchas - things that have already gone wrong

- **A document-wide `MutationObserver` plus an animation caused a hang** (3.3.35). The glint was
  rewritten to hover-only CSS, and the observer was removed. Do not reintroduce an observer over the
  whole page to react to layout.
- **Paid previews need a local palette** (see above), or they show as black bars.
- **WinHTTP does not use the browser's proxy.** The app used WinHTTP's static proxy only, so on a
  machine with a system proxy or a VPN in TUN mode a browser reached the service while the app said
  "network unavailable". It now opens with `WINHTTP_ACCESS_TYPE_AUTOMATIC_PROXY` and falls back to
  the static proxy, then to direct. The updater goes through the same path, so a transport bug shows
  up as both "no update" and "cannot reach the service".
- **`nova-assets/build.rs` patches are exact-match and applied in order.** A patch whose anchor text
  no longer matches fails the build (`bad: [...]`). If the fork already edits a page, edit the page
  in `nova-next/pages/` instead of adding a patch, and never change markup a patch matches on.
- **Window sizes are real.** The island is 548x232 CSS pixels (320 tall window); the expanded player
  grows to 308 while its tab is open. Screenshots must be taken at those sizes.
- **Rendering a page is not a Windows test.** The build scripts here render pages in headless
  Chromium; anything that depends on Windows (tray, media sessions, WinHTTP, the updater, game
  detection) can only be verified on a real Windows machine.

## What must never be done

- Never claim something was tested on Windows when it was only rendered in a browser.
- Never put a made-up number in the UI: no fake queue counters, no invented sizes, prices or dates.
  If the app cannot know a value, it does not show one.
