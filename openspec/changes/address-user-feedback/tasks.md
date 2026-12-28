# Tasks

## 1. Tag-Grundlage (Datenbank + Befehle)

- [x] 1.1 Additive Migration für `tags` + `note_tags` (eindeutige, normalisierte Namen); verify: Rust-Test legt frische DB an, migriert Bestand, ist idempotent beim Wiederöffnen
- [x] 1.2 Rust-Befehle: Tag anlegen/umbenennen/löschen, Tags einer Notiz setzen, Notizen nach Tag listen/löschen; verify: Tests für Anlegen, Zuordnen, Umbenennen, Löschen mit Kaskade, Mehrfach-Zuordnung, Umlaute
- [x] 1.3 Tags in `.bnotes`-Backup aufnehmen (Export + Import, Merge-Verhalten); verify: Round-Trip-Test behält Tags und Zuordnungen; `npm run check:content` bleibt grün

## 2. Tag-Oberfläche

- [x] 2.1 Tag-Verwaltung in den Notizen (Tag anlegen/umbenennen/löschen) mit deutscher Beschriftung und Bestätigung; verify: UI-Test legt Tag an, benennt um, löscht mit Hinweis auf betroffene Notizen
- [x] 2.2 Tag-Zuweisung an einer Notiz (Auswahl/Mehrfach) + Anzeige an der Notiz-Karte; verify: UI-Test weist Tag zu, Karte zeigt ihn, Zuordnung übersteht Neustart
- [x] 2.3 Tag-Filter in der Notizliste neben dem Kategorie-Filter, inkl. Zähler und Leerzustand; verify: UI-Test filtert nach Tag, zeigt nur passende Notizen, Leerzustand wenn keins (später superseded durch `unify-categories-into-tags`: der Kategorie-Filter entfällt, dieser Filter wird der einzige und heißt in der UI „Kategorien")

## 3. Präzises Löschen (#9)

- [x] 3.1 `reset_all` um Option `include_bible` erweitern; UI-Rückfrage „Auch die Bibel löschen?" vor „Alle Daten löschen"; verify: Rust-Test für beide Varianten, UI-Test für Ja/Nein-Fluss
- [x] 3.2 „Notizen mit Tag löschen"-Aktion mit Bestätigung (Tag + Anzahl); verify: UI-Test löscht nur getaggte Notizen, andere bleiben

## 4. Editor-Werkzeuge (#8, #5)

- [x] 4.1 Schema additiv erweitern: `link`-Mark, Textfarbe, -Hintergrund, -Größe, Ausrichtung, Einzüge; Defaults so dass bestehendes `body_json` unverändert parst; `src/lib/richtext.ts`-Spiegel aktualisieren; verify: Round-Trip-Test (alt + neu), Suche/Snippet stabil
- [x] 4.2 Toolbar-Controls für Undo/Redo, Einzüge, Link, Farbe, Größe, Hintergrund, Ausrichtung mit aktivem Zustand; verify: UI-Test pro Control (anwenden, aktif markiert, persistiert)
- [x] 4.3 „Bibelstelle einfügen"-Icon auf Plus wechseln, deutsches Label behalten; verify: UI-Test zeigt Plus-Icon + Label `Bibelstelle einfügen`

## 5. UI-Feinschliff (#4, #11)

- [x] 5.1 Hover-Zustand für `.note-card` im Stil der Button-Hover (Hell + Dunkel); verify: Style-Assertion + manueller Hover-Check
- [x] 5.2 „Weiterlesen"-Karte in `BibleArea` auf Akzentfarben-Tokens umstellen (Hell + Dunkel, Kontrast); verify: Style-Test pro Farbschema + Dunkelmodus

## 6. Import (#1, #2)

- [x] 6.1 „Alle auswählen / Alle abwählen" im `MwbImportDialog` + mitlaufender Zähler; verify: UI-Test abwählen→einzeln→Zähler `1 von Y`
- [x] 6.2 Generischen EPUB-Import-Pfad neben dem MWB-Pfad (Formatierung erhalten, keine Annahme der Arbeitsheft-Struktur); verify: Rust-Test mit synthetischer EPUB (Überschrift, Liste, fett) liefert strukturiertes `body_json`
- [x] 6.3 Beim generischen Import Tag auswählen und auf erzeugte Notizen anwenden; verify: UI-Test wählt Tag, Notizen tragen ihn

## 7. Lese-Overlay + Navigation (#6, #7)

- [x] 7.1 `ReadingSurface` per Header-Drag verschiebbar mit Viewport-Clamping; verify: UI-Test zieht Popup, bleibt im Viewport
- [x] 7.2 Overlay nur im `Notizen`-Bereich rendern (in `Bibel` entfällt es); verify: UI-Test zeigt Overlay in Notizen, nicht in Bibel
- [x] 7.3 Einstellungs-Icon navigiert zu `Einstellungen` und `Zurück zu den Notizen` funktioniert; verify: UI-Test öffnet und verlässt Einstellungen

## 8. Layout (#10)

- [x] 8.1 Linke + rechte Seitenleiste per Drag-Griff resizeable (Min/Max, persistiert); verify: UI-Test zieht Trenner, Breiten begrenzt + nach Neustart erhalten
- [x] 8.2 Editor auf Desktop über volle verfügbare Breite mit Padding; verify: Browser-Check bei breitem Fenster, Editor wächst

## 9. Absicherung

- [ ] 9.1 Gesamtsuite: `npx vitest run`, `cargo test`, `svelte-check`, `check:content`, `check:version` grün; kein Homoglyph in neuem deutschen Text
- [ ] 9.2 Manuelle Prüfung auf echtem Gerät (Hell/Dunkel, 390/768/1024+, Hover, Drag) und Bestätigung durch Nutzer; GitHub-Issues #1–#11 je nach Erledigung schließen