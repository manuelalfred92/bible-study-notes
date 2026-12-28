# Bible Study Notes

Persönliche, offline-first Notizen-App für das Bibelstudium (Linux, AppImage).

> **Wichtiger Hinweis (Nicht-Zugehörigkeit):** Diese App ist **nicht** mit
> Watch Tower Bible and Tract Society / Jehovas Zeugen verbunden und wird von
> ihnen weder geprüft noch gebilligt. Keine offiziellen Logos oder Markenzeichen
> werden als App-Identität verwendet.

## Download (Linux)

**[⬇️ Neueste Version herunterladen (GitHub-Release)](https://github.com/trstnjmn/bible-study-notes/releases/latest)**

Unter *Assets* die Datei `Bible.Study.Notes_<Version>_amd64.AppImage`
herunterladen, dann ausführbar machen — im Terminal:

```bash
chmod +x "Bible.Study.Notes_<Version>_amd64.AppImage"
./"Bible.Study.Notes_<Version>_amd64.AppImage"
```

Alternativ per Rechtsklick → *Eigenschaften* → *Berechtigungen* →
„Ausführen als Programm zulassen" und per Doppelklick starten.

## Was ist das?

Eine selbst genutzte Notizen-App für Bibelstudium (Linux, AppImage):

- **Notizen** mit Rich-Text-Editor (fett, kursiv, Überschriften, Listen, Zitate)
- **Bibelstellen-Erkennung** auf Deutsch mit geführtem Auswahldialog
  (Bücher → Kapitel → Verse) und Tippfehler-Vorschlägen
- **Lokale Bibel-Datenbank**, die erst durch Import einer selbst
  bereitgestellten `nwt_X.epub` auf dem Gerät entsteht — es ist **keine** Bibel
  gebündelt und es wird **nichts** von jw.org geladen
- **Import** von Arbeitsheft-EPUBs (wöchentliche Abschnitte als Notizen) und
  Text-Einfügen als Fallback für RTF/JWPUB
- **Backups** als `.bnotes` (ZIP) und Markdown-Export
- **Automatische Updates** signiert über GitHub Releases (nur Update-Check,
  kein Inhalts-Download)

## Datenschutz und Nutzungsgrenzen

- **Nur lokal:** Notizen, Einstellungen und die Bibel-Datenbank liegen
  ausschließlich im App-Datenverzeichnis auf diesem Gerät. Keine Telemetrie,
  kein Konto, keine Synchronisierung.
- **Keine Inhalts-Downloads:** Die App lädt keine Publikationsinhalte. Der
  einzige Netzwerkzugriff ist der optionale Update-Check gegen GitHub Releases.
- **Externe Suche (Opt-in, standardmäßig aus):** Über die Auswahl-Werkzeugleiste
  kann eine Google-Suche `site:jw.org <markierter Text>` **im Systembrowser**
  geöffnet werden. Die App lädt dabei niemals Inhalte von Google oder jw.org
  selbst (kein Webview, kein Fetch) und speichert keine Suchhistorie. Die
  Bedienung erfordert eine explizite Bestätigung (standardmäßig), die man auf
  „Immer direkt öffnen" umstellen kann.
- **Nutzungsbedingungen können sich ändern:** Die Bedingungen für
  Publikationen auf jw.org können sich jederzeit ändern. Diese App ändert
  nichts daran, dass für die Verwendung von Publikationsinhalten die
  jeweiligen Bedingungen der Herausgeber gelten. Bitte selbst prüfen.
- **Persönliche, nicht-kommerzielle Nutzung:** Diese App ist für den
  persönlichen Gebrauch durch eine Person gedacht. Keine kommerzielle
  Weitergabe von Publikationsinhalten, kein Weiterverkauf, keine
  Veröffentlichung importierter Inhalte.

## Linux-Voraussetzungen

### Nur zum Ausführen (AppImage)

Das AppImage enthält die App selbst; die WebKitGTK-Laufzeitbibliotheken
werden von den meisten verbreiteten Distributionen mitgebracht.
Mindestanforderung: glibc ≥ 2.31 und WebKitGTK 4.1-Laufzeitbibliotheken.

### Zum Bauen (Entwickler*innen)

Benötigt werden unter Fedora/RHEL:

```bash
sudo dnf install webkit2gtk4.1-devel libsoup3-devel javascriptcoregtk4.1-devel librsvg2-devel
```

Plus `node` ≥ 20 und `rustc/cargo` (aktuell getestet mit Rust 1.100, Node 22).

Ohne `sudo` kann ein lokales Sysroot eingerichtet werden:

```bash
scripts/setup-linux-deps.sh
```

Das Skript entpackt die RPM-Entwicklungspakete nach
`~/.local/share/bible-study-notes/toolchain/sysroot` und schreibt
`src-tauri/.cargo/config.toml` (nicht committet) mit dem passenden
`PKG_CONFIG_PATH`. Prüfen:

```bash
pkg-config --modversion webkit2gtk-4.1
```

## Entwicklung

```bash
npm install          # Frontend-Abhängigkeiten
npm run dev          # Vite-Dev-Server (nur Frontend, ohne Backend)
npm run build        # Frontend-Build nach dist/
npm run check        # Svelte-/TypeScript-Prüfung
npm run check:content  # Content-Reinheitsprüfung (siehe unten)
npm run check:version  # Versions-Synchron-Prüfung (package.json/Cargo.toml/tauri.conf.json)
cargo test           # Rust-Tests (im Verzeichnis src-tauri)
cargo check          # Rust-Syntaxprüfung (im Verzeichnis src-tauri)
npm run tauri dev    # Komplette App im Dev-Modus (WebKit erforderlich)
npm run tauri build  # AppImage unter src-tauri/target/release/bundle/appimage/
```

## Content-Reinheitsprüfung

Das Skript `scripts/check-content.mjs` stellt sicher, dass keine
Publikationsdateien (`.epub`, `.rtf`, `.jwpub`), kein `Examples/`-Inhalt und
keine generierte Bibel-Datenbank ins Repository oder ins Bundle gelangen.
Es läuft vor jedem Release (GitHub Actions) und kann lokal ausgeführt werden:

```bash
npm run check:content
```

Der Test-Workflow erzeugt synthetic Fixtureen nur im Speicher; es werden keine
realen Publikationsinhalte committed.

## Releases und automatische Updates

Releases laufen automatisiert über GitHub Actions: ein Tag der Form
`v*.*.*` baut das signierte AppImage und veröffentlicht die GitHub-Release
mit den Update-Artefakten (`latest.json` + Signatur). Die App prüft Updates
beim Start (abschaltbar) und manuell in *Einstellungen → Updates*;
Installation nur nach Bestätigung. Details zu Signierschlüsseln, Tagging,
Erstinstallation und der Einschränkung bei Schlüsselverlust stehen in
[`docs/RELEASE.md`](docs/RELEASE.md).

## Lizenz

siehe `LICENSE`-Datei (persönliche Nutzung, siehe Nutzungsgrenzen oben).
