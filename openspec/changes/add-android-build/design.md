# Design

## Context

See proposal.md — Why. Current state that shapes the approach:

- Tauri 2 with `crate-type = ["staticlib", "cdylib", "rlib"]` is already
  Android-capable; the Rust core (bundled SQLite, `zip`/`roxmltree` EPUB
  parsing) is pure and platform-neutral.
- Plugin platform support (verified from the locked plugin sources):
  `tauri-plugin-dialog` = partial on Android (file picker yes, folder
  picker no — unused here), `tauri-plugin-opener` = partial (URLs only —
  exactly what the external search needs), `tauri-plugin-updater` and
  `tauri-plugin-process` = **none** on Android.
- The Android file picker of `tauri-plugin-dialog` (Kotlin `DialogPlugin`,
  `ACTION_GET_CONTENT`) returns **raw `content://` URI strings**, not
  filesystem paths; its `getPathFromUri` helper is dead code. `std::fs`
  cannot read such URIs.
- The UI already has the compact layout (bottom navigation <600 px,
  44-px touch targets, safe-area insets) — no new layout work needed.
- Toolchain is present: JDK 17 (`/usr/lib/jvm/java-17-temurin-jdk`),
  Android SDK + NDK (`~/Android/Sdk`, platforms 36/37), rustup target
  `aarch64-linux-android`, adb (platform-tools), Tauri CLI 2.13, and the
  Pixel 4a is connected via USB debugging.
- `isTauri()` only distinguishes browser vs. Tauri webview — it is true
  on Android too, so existing import guards stay valid.

## Goals / Non-Goals

**Goals:**

- A signed APK that installs over itself (stable personal key) and runs
  all core features on the Pixel 4a.
- File access on Android via one small bridge used by both import (read)
  and backup export (write), kept out of the desktop code path.
- Deterministic platform detection for the frontend (no user-agent
  sniffing), so tests stay deterministic.

**Non-Goals:**

- No Google Play / AAB distribution, no CI APK builds (local builds for
  personal use; a CI release asset can come later — see Open Questions).
- No iOS/Mac work (separate changes), no back-button navigation
  interception (default Android behavior stays), no folder picker.
- No changes to the desktop update flow, data format, or release pipeline.

## Decisions

### 1. Gradle project via `tauri android init`, committed

`npm run tauri android init` generates `src-tauri/gen/android` (Gradle +
MainActivity + Kotlin plugin directory) using the existing identifier
`de.trstnjmn.biblestudynotes`. The generated project is committed, like
Tauri documents, so builds are reproducible. Environment: `JAVA_HOME`
→ JDK 17, `ANDROID_HOME` → `~/Android/Sdk`; the Tauri CLI drives the
cross-build (it wires the NDK linker for `aarch64-linux-android`).

*Alternative:* manual Gradle setup — rejected, the CLI generator keeps
version updates to Tauri trivial.

### 2. Desktop plugins gated with `#[cfg(desktop)]`

`tauri-build` sets `desktop`/`mobile` cfg flags per target. Plugin
registration in `lib.rs` becomes: opener + dialog + uri-bridge always,
updater + process only under `#[cfg(desktop)]`. This is required, not
cosmetic: both plugins declare Android support "none" and would not be
meaningful (updater) or compilable/usable (process relaunch).

*Alternative:* platform config overlays (`tauri.android.conf.json`) —
rejected, plugin registration lives in code, not config. The
`plugins.updater` block in `tauri.conf.json` stays: an unregistered
plugin's config is inert.

### 3. One local URI-bridge plugin for content URIs

New Tauri Android plugin (`uri_bridge`): a Kotlin class in
`gen/android` registered via `register_android_plugin`, plus a thin Rust
module. Two mobile methods:

- `copyToCache(uri) → path`: `ContentResolver.openInputStream` →
  app-private cache (`cacheDir/imports/<uuid>.epub`), returns the path.
- `writeFromCache(srcPath, uri)`: streams a cache file to a
  `content://` target (save dialog result).

Rust-side integration keeps the frontend unchanged:

- A `resolve_input_path(app, picked) → PathBuf` helper at the top of the
  EPUB commands (`nwt/mwb/generic_import_preview` + commits) and the
  backup import: `content://…` → bridge copy, anything else → unchanged
  (desktop behavior identical).
- `backup_export` detects a `content://` target and writes through
  `writeFromCache` instead of `std::fs`.
- Cache hygiene: `imports/` is cleaned at app start and after a
  successful commit; originals are never touched.

*Alternatives:* JNI/`jni` crate directly from Rust — rejected (bypasses
the Tauri plugin lifecycle, more fragile); `tauri-plugin-fs` — rejected
(it is app-scoped and cannot read arbitrary content URIs either).

### 4. Frontend platform detection via a Rust command

New command `platform_kind() → "desktop" | "android"` from a
`#[cfg]`-gated constant. `App.svelte` registers `tauriUpdatesAdapter()`
only on `"desktop"`; the update settings section renders only there.
Rust-returned values keep tests deterministic (mock the command in
vitest, as with every other invoke).

*Alternative:* `navigator.userAgent` check — rejected (environment-
dependent, brittle under jsdom).

### 5. Personal signing key outside the repo

`keytool` generates `~/.config/bible-study-notes/android-release.keystore`
(same directory as the Tauri update signing key). The committed Gradle
signing config reads path/passwords from environment variables
(`BIBLE_ANDROID_KEYSTORE`, `BIBLE_ANDROID_KEY_ALIAS`, `BIBLE_ANDROID_KEY_PASSWORD`)
and falls back to debug signing when unset — no secrets in the repo, and
`tauri android build` works unchanged for the developer loop.

*Alternative:* Play/AAB + store updates — rejected for v1 (personal
sideloading; the updater plugin has no Android support anyway).

### 6. Install and test loop

Dev: `npm run tauri android dev` (debug key, hot reload). Release:
`npm run tauri android build` → `adb install -r <apk>`
(`~/Android/Sdk/platform-tools/adb`, device serial `09241JEC229713`,
unlock PIN known to the user only — never committed). Same key for dev-
and release-adjacent installs is NOT required; the *release* key is
stable across releases so updates install over each other.

### 7. Back button: default behavior

Android back exits the app (Tauri default). Notes are autosaved, so no
data is at risk; open dialogs are not tied to back. Intercepting back
would need custom Kotlin in the activity — out of scope for v1, listed
as a known limitation.

## Risks / Trade-offs

- [Bundled `rusqlite` must cross-compile for aarch64] → The `cc`-based
  bundled build uses the NDK clang; verify with a debug build before any
  feature work (first task), not at the end.
- [`content://` URIs from cloud providers may not resolve to readable
  data] → German error message, no import, existing data untouched
  (scenario in the spec); local/Downloads files — the actual use case —
  work through the content resolver.
- [Read permission from `ACTION_GET_CONTENT` is temporary (dies with the
  process)] → Import completes right after picking; the cache copy
  survives restarts until cleanup, and cleanup only removes copies,
  never originals.
- [Gradle/JDK version drift] → JDK 17 is installed and pinned via
  `JAVA_HOME`; Tauri 2 requires 17+.
- [Soft keyboard could cover the editor] → Tauri's activity uses
  `adjustResize`; verify in the device acceptance pass (spec scenario).
- [Back button exits the app] → accepted for v1 (autosave); documented.

## Migration Plan

Additive change: no data-format migration, no desktop behavior change.
Desktop builds and the release pipeline are untouched. Rollback = stop
installing Android APKs; the desktop app is unaffected. The generated
`gen/android` directory can be removed without touching the core.

## Open Questions

- Should the APK later be published as a GitHub release asset (convenient
  phone download)? Deferrable: local `adb install` meets the v1 need and
  the spec/tasks do not depend on it.