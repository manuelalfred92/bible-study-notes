# Proposal

## Why

Nach den Issues #14–#25 (29. Dezember 2026) gibt es zwölf konkrete
Verbesserungswünsche aus dem realen Betrieb auf Desktop und Android:
Abstürze und fehlende Treffer bei der Bibel-Suche (#23), fehlende
Import-/Export-Wege (#15, #16, #17, #18), Hinweise bei leerem Import
(#22), Editor- und Leseflächen-Bedienung (#14, #19, #24), die
Mobil-Bedienung (#20, #21) sowie die app-weite Schriftgröße (#25).

## What Changes

- **Bibel-Suche (#23):** gefaltete Suche und Referenz-Erkennung robuster
  machen, Index-Grenzen absichern, Fehler im Frontend ohne Absturz behandeln.
- **Leerer Import (#22):** in Import und Bibel-/Lesebereich feste Hinweise
  mit den jw.org-Links zur NWT und zum Arbeitsheft sowie dem Hinweis,
  die EPUB-Datei herunterzuladen und zu importieren.
- **Mobile Tastatur (#21):** beim Öffnen des Bibelstellen-Popups auf Mobile
  die Soft-Tastatur automatisch schließen.
- **Mobil-Design (#20):** Mobile-first-Durchgang anhand der vorhandenen
  Mockups (Touch-Ziele, Insets, Navigation, Lesefläche, Back-Kette).
- **„Neue Notiz erstellen“ (#19):** die Schaltfläche „In Notiz einfügen“
  wird zu „Neue Notiz erstellen“ und öffnet eine neue Notiz, die den
  markierten Bibeltext als Zitat enthält.
- **Einzelnote-Export (#18):** Export einer einzelnen Notiz als `.txt`,
  `.md`, `.doc`, `.rtf` (iOS/Apple Rich Text) und `.pdf`.
- **MWB- und EPUB-Import (#17):** zuerst automatisch prüfen, ob die
  importierte Datei ein MWB ist; das passende Dialog anzeigen; in beiden
  Fällen die Option „Als eine gesamte Notiz hinzufügen“.
- **Kategorie beim Text-Einfügen (#16):** `PasteNoteDialog` erhält die
  Kategorie-/Tag-Auswahl.
- **RTF-Import (#15):** „Eigene EPUB-Datei“ akzeptiert auch `.rtf`.
- **Resizebares Popup (#14):** das Bibelstellen-Popup lässt sich auf allen
  Desktop-Plattformen in der Größe ändern.
- **Undo/Redo-Tasten (#24):** `Strg/Cmd+Z`, `Strg/Cmd+Shift+Z` und
  `Strg/Cmd+Y` auf Desktop.
- **App-weite Schriftgröße (#25):** der vorhandene Slider in der
  Darstellung steuert die Textgröße der gesamten App-Oberfläche
  (Navigation, Listen, Buttons, Dialoge, Einstellungen) zusätzlich zu
  Notizen und Bibeltext; Tastziele auf Mobile bleiben mindestens 44 px.

## Capabilities

### Modified Capabilities

- `notes`: Undo/Redo per Tastatur (#24), Einzelnote-Export (#18),
  „Neue Notiz erstellen“ aus der Lesefläche (#19).
- `content-import`: Kategorie beim Text-Einfügen (#16), RTF-Import (#15),
  MWB-Erkennung und Gesamtnotiz-Option (#17), Hinweise bei leerem Import (#22).
- `bible-lookup`: Suche ohne Absturz und mit zuverlässigen Treffern (#23),
  Mobile-Tastatur schließen (#21), resizebares Desktop-Popup (#14).
- `bible-reader`: „Neue Notiz erstellen“ mit Bibeltext-Zitat (#19).
- `adaptive-layout`: Mobile-first (#20), Popup-Resize auf Desktop (#14),
  app-weite Schriftgröße (#25).

### New Capabilities

- `note-export`: Export einer einzelnen Notiz in den Formaten txt, md, doc,
  rtf und pdf (offline, ohne Netzwerkzugriff).

## Impact

- **Keine neuen externen Abhängigkeiten:** RTF-/DOC-/PDF-Ausgabe und
  RTF-Eingabe werden im bestehenden Rust-Kern implementiert.
- **Datenbank:** unverändert; Export und Import arbeiten auf bestehenden
  Notiz- und Bibel-Tabellen.
- **Plattformen:** #14 gilt für alle Desktop-Plattformen; #20/#21 betreffen
  Mobile (Android zuerst, iOS-Mockups als Vorlage).
- **Out of scope:** Inhalts-Downloads von jw.org, Synchronisierung,
  kommerzielle Verteilung, Windows-/macOS-Packaging.
