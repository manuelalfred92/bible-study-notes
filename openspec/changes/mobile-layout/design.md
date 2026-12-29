# Design

## Context

Siehe proposal.md — Why. Bestand, auf dem aufgebaut wird:

- `src/lib/layout.svelte.ts` leitet das Layout aus der Breite ab:
  compact < 600 px, medium 600–1023 px, expanded ≥ 1024 px.
- `src/components/AppShell.svelte` verzweigt danach:
  `expanded → SidebarNav`, `medium → TabStrip`, `compact → BottomNav`;
  der Kompakt-Modus steuert Notizliste/Editor über `ui.compactEditorOpen`
  (Editor vollbild, Liste versteckt).
- `src/lib/platform.svelte.ts` liefert `platform_kind()`
  (`"desktop"` | `"android"`) aus dem `add-android-build`-Change (Task 2.2).
- `src/components/BibleArea.svelte`: `.chapter-grid` steht auf
  `repeat(auto-fill, minmax(48px, 1fr))`, gap 7 px; `.ch-btn` auf
  `min-height: 44px` — die `1fr`-Spalten dehnen die Buttons auf breiten
  Screens waagerecht („zu lang"), die Zeilen bleiben lang.
- `src/settings-controls.css`: die Phone-Media-Query bei 699 px lässt nur
  `.segmented` und Slider umfließen; `.mini-select` (u. a. „Eigene Farbe")
  bleibt neben dem Text. Global steht in `src/app.css:116`
  `body { overflow-wrap: anywhere }` — das bricht kurze Werte („31 px")
  zeichenweise um, wenn eine Spalte eng wird.
- `src/lib/panes.svelte.ts` persistiert Spaltenbreiten in localStorage
  (Muster für den neuen Desktop-Toggle-Zustand).

## Goals / Non-Goals

**Goals:**

- Mobil (Android, beide Ausrichtungen): Navigation unten, Notizspalte
  verbirgt sich bei ausgewählter Notiz, Bibel vollbreit — unabhängig davon,
  welche Breite die Breakpoints ergeben.
- Kapitel-Raster kompakt und breitenadaptiv (#27).
- Settings-Zeilen stapeln sich auf dem Phone sauber untereinander, wenn das
  Steuerelement nicht neben den Text passt.
- Desktop-Toggle für die Notizspalte (zusätzlich zur Sidebar-Einklappung).

**Non-Goals:**

- Keine Änderung am Hochformat-Verhalten (Navigation unten ist dort bereits
  korrekt; der Kompakt-Editor-Mechanismus bleibt).
- Kein Umbau der Navigations-Struktur (`NavItems`/`BottomNav`/`SidebarNav`
  bleiben, nur die Auswahl in `AppShell` ändert sich).
- Keine jsdom-tauglichen automatischen Layout-Tests für Media Queries —
  Verifikation erfolgt per Geräte-Checkliste (Bestandspraxis, siehe
  `add-android-build` Task 7.3).

## Decisions

### D1: Mobile-Signal = Plattform, nicht Breite

`isMobile = platform_kind() === "android"` (bereits vorhanden), ergänzt um die
`landscape`-Rune in `layout.svelte.ts` via
`matchMedia("(orientation: landscape)")` mit Change-Listener. Begründung:
Ein schmales Desktop-Fenster darf nicht das Mobil-Verhalten erben
(Szenario „Desktop window is unaffected"), ein Android-Tablet im Querformat
ist für uns ein Mobilgerät. Alternative „nur Breite" → verworfen.

### D2: Navigation immer unten auf Mobilgeräten

In `AppShell.svelte` wird die Bedingung umgedreht: `isMobile → BottomNav`
(beide Ausrichtungen), `SidebarNav`/`TabStrip` nur noch auf Desktop. Die
Immersion-Regeln aus `add-android-build` 7.1 (keine safe-area-Padding-Probleme
in `BottomNav`) gelten unverändert für beide Ausrichtungen.

### D3: Notizspalte im Mobil-Querformat wie im Hochformat

Der bestehende Kompakt-Mechanismus wird verallgemeinert: Auf Android gilt
die Kompakt-Verzweigung (`ui.compactEditorOpen`-Logik) in **beiden**
Ausrichtungen — bei ausgewählter Notiz ist die Liste versteckt und der
Editor vollbreit, ohne Auswahl die Liste vollbreit. Die Zurück-Kette
(`src/lib/androidBack.svelte.ts`) deckt den Kompakt-Editor bereits ab und
bleibt unverändert. Bibel-Nutzung ist damit automatisch vollbreit
(keine Notizspalte, kein Pane-Divider auf Mobilgeräten) — das eigene
Requirement „Bible uses full width on mobile" ist eine Konsequenz aus D3,
keine separate Baustelle.

### D4: Desktop-Toggle für die Notizspalte

Neuer UI-State `notesCollapsed` in `state.svelte.ts`, persistiert via
localStorage nach dem `panes.svelte.ts`-Muster. Toggle-Button im Header der
Notizspalte; bei kollabierter Spalte ein schmaler Rail-Button zum Wieder-
Öffnen. Wirkt nur im `expanded`-Layout (Desktop); `medium`/`compact`
unverändert.

### D5: Kapitel-Raster kompakt und breitenadaptiv (#27)

`.chapter-grid` wechselt von `minmax(48px, 1fr)` auf feste, kompakte
Spalten: `repeat(auto-fill, 40px)` mit `justify-content: center`, gap 6 px;
`.ch-btn` quadratisch 40×40 px, Schrift leicht kleiner. `auto-fill` sorgt
für automatisch mehr Spalten bei mehr Breite (die Buttons bleiben
quadratisch statt zu lang). Touch-Targets: `@media (pointer: coarse)` auf
44×44 px; bei sehr schmalen Screens (< 360 px) Fallback auf 36 px.
Alternative „kleineres Minimum, 1fr behalten" → verworfen, weil die
Dehnung auf breiten Screens bliebe.

### D6: Settings-Zeilen stapeln (CSS-only)

Die ≤699px-Media-Query in `settings-controls.css` bekommt:
`.set-row { flex-wrap: wrap; }` und für die Spalten-Format-Elemente
(`.mini-select`, `.segmented`, Slider-Zeile) `flex: 1 0 100%` — sie rutschen
als volle Zeile unter Titel + Beschreibung. Der Toggle bleibt `flex: none`
und damit einzeilig. Gegen das zeichenweise Umbrechen: `overflow-wrap:
normal` + `white-space: nowrap` für `.slider-value` und Segment-Labels
innerhalb der Zeile (lokal gegen das globale `body { overflow-wrap:
anywhere }`). Keine Markup-Änderung nötig; Desktop bleibt unverändert,
weil alles in der bestehenden Breakpoint-Query bleibt.

## Risks / Trade-offs

- [Orientierungs-Erkennung in der Android-WebView] → `matchMedia` ist in
  WebKitGTK/Chromium WebView verlässlich; Verifikation auf dem Pixel 4a in
  beiden Ausrichtungen; Fallback: Breitenheuristik aus `layout.svelte.ts`.
- [BottomNav auf Android-Tablet im Querformat] → Tablets sind `isMobile`
  und bekommen die untere Leiste; das ist akzeptabel (Immersion greift),
  der Tablet-Check steht ohnehin offen (`add-android-build` 7.3).
- [Feste 40px-Buttons auf 320px-Screens] → Fallback 36 px unter 360 px,
  `auto-fill` verhindert Überlauf.
- [Media Queries sind in jsdom nicht testbar] → keine neuen automatischen
  Layout-Tests; Verifikation per Geräte-Checkliste (Task 7.1), bestehende
  Komponenten-Tests bleiben grün.
- [Settings-Wrap regressiert Desktop] → Änderungen strikt in der
  699px-Query; Desktop-Check manuell.

## Migration Plan

Keine Daten-/Backend-Änderung, kein Migrationsschritt. Rollback per Revert
des Commits.

## Open Questions

- Soll der Desktop-Toggle für die Notizspalte auch im `medium`-Layout
  (600–1023 px) erscheinen? Aktuell nur `expanded`; kann später nachziehen,
  ohne die Specs zu ändern.