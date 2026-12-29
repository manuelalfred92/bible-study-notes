# Verifikationsaufnahme v0.1.0 (Task-Gruppe 13)

Stand: 28. Dezember 2026, Commit-Stand `777aaff` und nachfolgende Group-13-
Änderungen. Diese Aufnahme dokumentiert die Integrationsverifikation
(Task-Gruppe 13) der OpenSpec-Änderung `build-linux-notes-app`. Alle Prüfungen
liefen lokal; es waren keine realen Publikationsinhalte oder Nutzerdaten
im Spiel.

## 13.1 Test-Suiten und Repo-Reinheit

| Prüfung | Ergebnis |
| --- | --- |
| Frontend (`npx vitest run`) | 25 Dateien, **372 Tests bestanden** |
| Rust (`cargo test` in `src-tauri/`) | **105 Tests bestanden** |
| `git ls-files` nach `.epub`/`.rtf`/`.jwpub`/`Examples/` | leer — sauber |
| `npm run check:content` | bestanden |
| `npm run check:version` | bestanden (0.1.0 in allen drei Dateien) |
| `npx svelte-check --threshold error` | 0 Fehler, 0 Warnungen |

## 13.2 Lokaler AppImage-Build

- **Build:** `npx tauri build --bundles appimage` →
  `src-tauri/target/release/bundle/appimage/Bible Study Notes_0.1.0_amd64.AppImage`
  (100.83 MiB), Release-Profil, Frontend via `beforeBuildCommand` eingebettet.
  Ein harmloser `dead_code`-Warnhinweis in `src-tauri/src/epub.rs`
  (ungelesene Felder von `NwtStaged`) — kein Fehler.
- **Inhalts-Prüfung** (AppImage entpackt, `find`-Scan über den gesamten
  SquashFS-Baum): **kein** `Examples/`, **keine** `*.epub`/`*.rtf`/`*.jwpub`-Dateien,
  **keine** vorgebaute Bibel-Datenbank (`*.db`, `*.sqlite*`, `*.wal`), keine
  Publikationsquelldateien. Enthalten sind nur das App-Binary, Frontend-Ressourcen
  und die WebKitGTK-Laufzeitbibliotheken.
- **Start-Verifikation** (unter `Xvfb :99`, 1280×800, extrahiertes AppRun):
  - Prozess lief durchgehend (> 25 s, von `timeout` mit Exit 124 beendet),
  - Backend initialisiert: SQLite-Datenbank im App-Datenverzeichnis angelegt
    (`~/.local/share/de.trstnjmn.biblestudynotes/bible-study-notes.db`),
  - GTK-Fenster gemappt: Xlib-Enumeration fand das Fenster mit dem Titel
    „Bible Study Notes“,
  - kein Fehler in `stderr` (nur zwei harmlose GTK-Modul-Warnungen über
    optionale GNOME-Zubehör-Module).
- **Einschränkung der Umgebung:** Die visuelle WebKit-Darstellung ließ sich
  unter Xvfb nicht festhalten (kein GPU-/Compositor-Pfad; Screenshots bleiben
  einfarbig). Das ist eine Eigenschaft der Headless-Umgebung, kein Befund an
  der App. Die Sichtprüfung aller Masken bleibt bewusst ein User-Schritt
  (Task 4.5) bzw. lässt sich durch Doppelklick auf dem Desktop nachholen.

## 13.3 End-to-End-Smoke-Test (synthetische Fixtures)

**Fixtures:** Die Rust-Tests erzeugen synthetische EPUB-Zipse im Speicher
(`src-tauri/src/epub.rs`: `build_epub`, `synthetic_full_nwt` — 14 Tests inkl.
Zwei-Phasen-Staging und Commit). Die Frontend-Tests laufen gegen Fake-Adapter
(keine echten Dateien, keine Endpunkte). Es wurde kein realer Publikationsinhalt
verwendet (gesichert durch `npm run check:content`).

**Fluss-Abdeckung** (alle 372 Frontend- und 105 Rust-Tests grün, siehe 13.1):

| Fluss aus Task 13.3 | Abdeckung |
| --- | --- |
| First-Run-Aufforderung | `BibleArea`, `ReadingSurface`, `ReferencePicker`: „Import-Aufforderung“ statt Inhalte, Führung in den Import |
| NWT-Vorschau/Import | `ImportArea`: Dateidialog, validierte Vorschau, Ersetzungswarnung, transaktionaler Commit, Rollback, Kompakt-Bestätigung |
| MWB-Vorschau + Subset/Titel | `ImportArea`: Wochen vorausgewählt, nur Auswahl wird importiert, Titelfallback bei leerem editierten Titel |
| Paste-Fallback | `ImportArea`: `sourceKind: "paste"`, Absätze erhalten, Abbrechen verwirft, Zwischenablage vorbefüllen |
| Rich-Text-Notizbearbeitung | `RichTextEditor`, `NoteEditorPane`, `noteEditor`: Formatierung, Strg+S, Autosave, Kategorie |
| Tippfehler annehmen/ignorieren | `RichTextEditor`: „Johaness 3,16“→„Meintest du Johannes 3:16?“, Übernehmen/Ignorieren, Abschalt-Schalter |
| Picker-Flüsse | `ReferencePicker`: mehrdeutig/eindeutig, Direktsprung, Tap-Einzelseite, Ziehen aufwärts/abwärts, Zitat-Override, „Jedes Mal fragen“ |
| Inline-Referenz in Seitenleiste/Popup | `NoteEditorPane` (Klick öffnet Lesefläche, Index) + `ReadingSurface` (Seitenleiste/Popup/Bottom-Sheet, Fokus-Rückkehr) |
| Bibel-Überblick/Suche/langes Kapitel/Einfügen | `BibleArea` (39/27 Bücher, Psalm 119 mit 176 Versen, Suche + Snippet-Highlights, Einfüge-Brücke) + `insertion.test.ts` |
| Externe Suche | `ExternalSearch` (Opt-in aus, Bestätigung, „Immer direkt“, Fehlerpfade) + `external.rs` (8 Rust-Tests: `site:jw.org`-URL, Prozent-Codierung, Umlaute/ß, Allowlist) |
| Farben: klassisch/custom/dark/system | `AppearanceSection`, `AccentPicker`, `colors.test.ts`, `theme.test.ts` (6 Schemata, custom Akzent, System-Modus folgt `applySystemPreference`) |
| Autosave aus: speichern/verwerfen/abbrechen | `NoteEditorPane` + `AppShell`: Hinweis bei ungespeicherten Änderungen, alle drei Pfade |
| Backup Merge/Ersetzen + Markdown-Export | `DataSettings`: Zusammenführen mit Zählung, Rollback, Ersetzen mit Rückfrage, Export in gewähltes Verzeichnis |
| Resizing 390/768/1024/1440 | `AppShell` (compact/medium/expanded) + `layout.test.ts` (Grenzen 599/600, 1023/1024, 1440) |

**Ergebnis:** Jeder in Task 13.3 genannte Fluss hat automatisierte Tests; die
kompletten Suiten sind grün. Der reale App-Start (13.2) bestätigt zusätzlich,
dass die gebündelte App startet und ihre Datenstruktur anlegt.

## 13.4 Update-Verhalten

`src/lib/updates.test.ts` (14 Tests) und `src/components/UpdateSettings.test.ts`
(9 Tests), alle mit Fake-Adaptern — **kein Kontakt zu echten Endpunkten oder
Nutzerdaten**:

- **Offline:** stiller Start-Check bleibt still (kein Fund, kein Blocker);
  manueller Check zeigt „fehlgeschlagen“ als Meldung, ohne Blocker.
- **Gemockte Release-Metadaten:** neuere Version → Fund mit Release-Hinweisen;
  gleiche/ältere Version → „neueste Version“; stiller Start-Check speichert
  Fund ohne UI; Check aus → keine Prüfung.
- **Ungültige Signatur:** wird abgelehnt, Release-Link angeboten, keine
  Installation.
- **Nicht beschreibbare App-Datei:** Meldung mit Release-Link.
- **Real-App-Start (13.2):** die App lief durchgehend ohne Fehler. Der stille
  Start-Check richtet sich nur an den öffentlichen GitHub-Releases-Feed
  (kein Nutzerdaten-Endpunkt) und ist per Design nicht blockierend. Da Task
  13.4 die Ergebnisse „ohne Kontakt zu echten Nutzerdaten-Endpunkten“
  verlangt, ist die Mock-Abdeckung oben der maßgebliche Nachweis; auf
  Observierung im Live-Betrieb wurde verzichtet.

## 13.5 README / Release-Hinweise

- **README** enthält alle geforderten Angaben: Nicht-Zugehörigkeitshinweis,
  Datenschutz (nur lokal, keine Telemetrie, keine Inhalts-Downloads), externe
  Suche (Opt-in, standardmäßig aus, nur Systembrowser), Hinweis auf mögliche
  Änderungen der Nutzungsbedingungen, persönliche nicht-kommerzielle Nutzung.
- **Kommandos geprüft** (alle vorhanden und passend): `npm run dev/build/check/
  check:content/check:version`, `cargo test/check`, `npm run tauri dev/build`,
  `scripts/setup-linux-deps.sh`, `pkg-config`-Probe.
- **Settings-Werte geprüft:** `externalSearchEnabled: false` (standardmäßig
  aus), `autoUpdateCheck: true` (standardmäßig an), Suchbegriff
  `site:jw.org` schreibgeschützt — deckungsgleich mit README und
  Einstellungen-UI.
- **Git-Review:** `git status`/`git diff` vor Tag `v0.1.0` und bei dieser
  Aufnahme — keine getrackten `Examples/`-Dateien, keine generierten Artefakte
  (AppImage liegt unter `target/`, ist gitignored).

## Nachtrag: Visuelle Nachprüfung der Darstellung unter Xvfb

Nach der obigen Aufnahme gelang die **fensterspezifische Bildfestellung**
(`import -window <id>`) plus **XTEST-Eingaben** (Maus/Tastatur via
`FakeInput`). Damit ließ sich die laufende App endlich echt pixelig prüfen —
die bereits in 13.2 beschriebene Einschränkung (einfarbige Root-Fenster-
Screenshots) war eine Fehlinterpretation: Das Root-Fenster bleibt leer, das
App-Fenster selbst enthält aber korrekte Pixels.

**Methode:** Extrahiertes AppRun unter `Xvfb :99` (1440×1100), Fenster an
(0,0) verankert (sonst versetzen Root- und Fensterkoordinaten bei
Zentrierung), Klicks/Tasten via XTEST, Capture pro Fenster; Hell/Dunkel
vorgesetzt per `themeMode` in der Settings-DB. Nur synthetische Testnotiz,
keine Publikationsinhalte, kein Netzwerk, keine echten Nutzerdaten.

**Geprüfte Darstellung** (Screenshot-Sichtung, beide Modi):

| Ansicht / Layout | Hell | Dunkel |
| --- | --- | --- |
| Notizen-Liste, expanded 1280 (Sidebar-Navi, 3 Spalten) | ✓ | ✓ |
| Notizen-Liste, medium 768 (Tab-Strip, 2 Spalten) | ✓ | — |
| Notizen-Liste, kompakt 390 (Bottom-Bar, 1 Spalte) | ✓ | — |
| Editor 1280 (Toolbar, Titel, Kategorie, Statuszeile) | ✓ (leer) | ✓ (leer) |
| Editor kompakt 390 (Toolbar + Bottom-Bar, Zurück-Pfeil) | — | ✓ |
| Einstellungen 1280 (Gruppen, Hell/Dunkel/System, 6 Schemata, Typografie) | ✓ | ✓ |

**Damit visuell bestätigt:** 3.1 (Breakpoints 390/768/1280 rendern),
3.2 (Bottom-Bar / Tab-Strip / Sidebar-Navi je Layout), 3.3 (1/2/3-Spalten),
4.5 teilweise (Kernansichten in Hell **und** Dunkel, drei Breiten). Der
Fokus-Ring (3.4) ist als grüne Umrandung auf fokussierten Bedienelementen
sichtlich.

**Headless nicht erreichbar — verbleibende User-Schritte:** Lesepopup/-
seitenleiste (benötigt importierte Bibel-DB), Akzent-Farbwähler,
Selection-Toolbar (erfordert Textauswahl), Suchergebnisse (erfordert Notizen),
Dialoge; sowie echtes Touch-, Keyboard- und Softkeyboard-Verhalten (3.4/3.6).

## Bewusst offene User-Schritte

- **3.4 / 3.6 / 4.5:** Die Kern-Darstellung ist nun headless pixelgeprüft
  (Nachtrag oben). Verbleiben: echte Touch-/Keyboard-/Softkeyboard-Checks und
  die nicht headless erreichbaren Masken (Lesefläche, Farbwähler,
  Selection-Toolbar, Suche, Dialoge) auf echtem Gerät bzw. Browser — bewusst
  nicht abgehakt.
- **GitHub-Secrets setzen + Release-Run erneut ausführen** (`docs/RELEASE.md`).

## Nachtrag 2026-12-28: Import-Checks gegen echte Dateien

Zwei Import-Fehler wurden an den echten Referenzdateien
(`Examples/`, lokal und gitignored — gemäß Content-Regeln nicht im Repo
verlinkt) festgestellt und behoben; verifiziert mit einem temporären,
nicht eingecheckten `#[ignore]`-Test, die Logik selbst ist durch
synthetische Fixture-Tests abgedeckt:

- **Arbeitsheft (MWB):** Echtes Kapitel-EPUB markiert Wochen durch
  Datums-Range-Überschriften („4.-10. Januar“, „29. März–4. April“), nicht
  durch „Woche N“. `detect_week` erkennt jetzt zusätzlich Range-Überschriften
  (Text beginnt mit Ziffer + deutscher Monatsname); Range-Wochen bekommen
  fortlaufende IDs und den Titel aus `<title>` (gemischte Schreibweise,
  nicht Versalien). Einleitungs- und Sonderseiten (z. B. Gedächtnismahl-
  programm) werden nicht als Wochen gewertet. Ergebnis: beide echten Dateien
  (Januar–Februar und März–Mai) je 8 Wochen, monatsübergreifende Ranges
  korrekt, `-extracted`-Seiten ignoriert.
- **NWT:** Die echte Combined-Volume-Datei trägt Buch-/Kapitel-Titel in
  Editions-Schreibweisen, die vom Katalog abwichen („Ruth“, „1./2. Chronika“,
  „Esther“, „Epheser“). Fünf Aliase ergänzt (`ruth`, `chronika`-Varianten,
  `esther`, `epheser`). Ergebnis: 66 Bücher, 1189 Kapitel, 31078 Verse —
  vollständige Validierung und Zwischenablage bestanden.

Tests: `cargo test` 107 bestanden (darunter neue Range-/Alias-Tests),
Frontend unverändert (372), `npm run check:content` bestanden.

## Nachtrag 2026-12-29: Mobiles Editor-Layout auf echtem Gerät

Der Kompakt-Editor auf Phones nutzte nur rund die halbe Pane-Höhe: die
Sticky-Werkzeugleiste klemmte am Boden des Inhalts statt am Pane-Boden,
darunter blieb Totspace (Nutzer-Screenshot, Dez 2026). Ursache:
`.editor-root` wurde in der Flex-Spalte `.editor-inner` nicht gestreckt,
`position: sticky; bottom: 0` klebte daher an der Inhaltshöhe. Fix per
CSS: `.editor-root.toolbar-bottom` und dessen `.editor-mount` wachsen in
den freien Pane-Rest; das Desktop-Layout (`toolbarPlacement="top"`) ist
unberührt.

Zudem schrumpfte die App beim Öffnen der Softtastatur nicht: ab
targetSdk 35 erzwingt Edge-to-Edge, dass `adjustResize` das Fenster nicht
mehr verkleinert; die Tastatur kommt nur als IME-Inset an und verdeckte
den Editor-Unterbau. `MainActivity` setzt den unteren Margin der WebView
(das Content-View der Activity, wry: `setContentView(webView)`) auf die
Tastaturhöhe, mit Animations-Callback, damit die App der Tastatur-
Animation folgt statt zu springen. Padding geht nicht (die WebView
ignoriert Padding für Web-Inhalt, dokumentiert in der Klassenkommentar-
Historie). Der Web-Inhalt läuft um: Viewport schrumpft, Werkzeugleiste
und Bottom-Nav bleiben über der Tastatur.

Geräte-Verifikation auf einem Xiaomi 2405CRPFDG („dizi", Android 16 /
API 36), release-signierter APK (per `adb install -r` über v0.3.0
installiert, Daten erhalten): Editor öffnet in voller Pane-Höhe mit
Toolbar unten am Pane; Tastatur schrumpft die App, Eingabezeile und
Toolbar komplett sichtbar; nach dem Zuschlagen der Tastatur volle Höhe
zurück. Suite 590/590, `svelte-check` 0 Fehler, Kotlin-Compile
(`compileUniversalDebugKotlin`) sauber. Die Test-Notiz wurde auf dem
Gerät danach wieder gelöscht.