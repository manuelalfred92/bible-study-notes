# Proposal

## Why

Nach dem Release von v0.1.0 hat der Nutzer die App im echten Betrieb getestet und
elf Rückmeldungen als GitHub-Issues (#1–#11) gesammelt. Diese Änderung bündelt die
daraus folgenden Verbesserungen: mehr Editor-Werkzeuge, eigene Tags, breiterer
EPUB-Import, anpassbares Layout und UI-Feinschliff — damit die App im Alltag
vollständiger, bequemer und weniger frustrierend wird.

## What Changes

- **MWB-Import (#1):** Der Arbeitsheft-Import-Dialog erhält eine Steuerung
  „Alle auswählen / Alle abwählen" zusätzlich zu den Einzel-Checkboxen je Woche.
- **Allgemeine EPUB-Importe (#2):** Beyond the meeting workbook, beliebige vom
  Nutzer bereitgestellte EPUB-Dateien importierbar machen; der Import übernimmt die
  EPUB-Formatierung (wie beim MWB) und erlaubt die Auswahl eines Tags für die
  erzeugten Notizen.
- **Eigene Tags (#3):** Nutzer können eigene Tags anlegen, Notizen damit versehen
  und nach Tag filtern. (Bisher gibt es nur die drei festen Kategorien.)
- **Notiz-Karten Hover (#4):** Die Karten in der Notizliste bekommen einen
  Hover-Zustand im Stil der Buttons.
- **Icon „Bibelstelle einfügen" (#5):** Das Einfügen-Symbol wird durch ein
  einfaches „Plus" ersetzt.
- **Verschiebbares Lese-Overlay (#6):** Das Bibelstellen-Popup bzw. die
  Lese-Seitenleiste lässt sich verschieben (drag), statt nur an fester Position.
- **Lese-Overlay nur in Notizen + Navigations-Fix (#7):** Das Bibelstellen-Overlay
  (Seitenleiste/Popup) erscheint nur im Notizen-Bereich; das Einstellungen-Icon
  führt korrekt zu den Einstellungen bzw. zurück zu den Notizen.
- **Editor-Werkzeuge (#8):** Die Toolbar erhält Undo/Redo, Einzüge
  (verringern/erhöhen), Link einfügen, Textfarbe, Textgröße, Text-Hintergrundfarbe
  und Textausrichtung. (Nummerierte Liste existiert bereits und bleibt.)
- **Daten löschen präziser (#9):** „Alle Daten löschen" fragt vorher, ob auch die
  Bibel-Datenbank gelöscht werden soll; neu ist das Löschen nur der Notizen mit
  einem bestimmten Tag.
- **Resizeable Layout (#10):** Die linke und rechte Seitenleiste werden auf dem
  Desktop per Drag-Griff resizeable; der mittlere Editor nutzt die volle
  verfügbare Breite mit passendem Padding.
- **„Weiterlesen"-Karte Akzentfarbe (#11):** Die Continue-Reading-Karte im
  Bibel-Bereich verwendet die aktuelle Akzentfarbe statt einer fest grünen Fläche.

## Capabilities

> Hinweis: `openspec/specs/` ist noch leer, weil die Änderung `build-linux-notes-app`
> (v0.1.0) nicht archiviert ist. Die betroffenen Fähigkeiten werden daher als
> **ADDED**-Anforderungen auf die bestehenden Capability-Pfade geschrieben, die
> `build-linux-notes-app` einführt. Sie erweitern diese Fähigkeiten, ohne deren
> existente Anforderungen zu wiederholen.

### Modified Capabilities

- `notes`: eigene Tags (#3), Löschen nach Tag (#9), erweiterte Editor-Toolbar (#8),
  Plus-Icon (#5), Hover an Notiz-Karten (#4).
- `content-import`: MWB „alle an/abwählen" (#1), allgemeine EPUB-Importe mit
  Formatierung + Tag (#2).
- `bible-lookup`: verschiebbares Lese-Overlay (#6), Overlay nur im Notizen-Bereich (#7).
- `bible-reader`: „Weiterlesen"-Karte in Akzentfarbe (#11).
- `adaptive-layout`: resizeable Seitenleisten + Vollbreiten-Editor (#10).
- `settings`: Rückfrage „Bibel mitlöschen?" bei „Alle Daten löschen" (#9),
  Navigations-Fix des Einstellungs-Icons (#7).

### New Capabilities

Keine neuen Fähigkeitspfade; alle Änderungen erweitern bestehende Fähigkeiten.

## Impact

- **Datenbank:** Migration für Tags (neue Tabellen für Tags und
  Notiz↔Tag-Zuordnungen); Bestandsdaten bleiben unangetastet.
- **Editor:** neue ProseMirror-Schema-Elemente/Marks für Link, Textfarbe,
  -größe, -Hintergrund, Ausrichtung und Einzüge; bestehende `body_json` bleibt
  lesbar (abwärtskompatibel).
- **Layout:** Drag-Griffe für Seitenleisten; CSS-Änderungen für Vollbreiten-Editor.
- **Keine neuen externen Abhängigkeiten** erwartet; die Akzentfarben-Palette aus
  `appearance` wird für #11 wiederverwendet.
- **Out of scope:** Windows-/macOS-/Android-Packaging (die App baut heute nur für
  Linux; der resizeable Code aus #10 ist plattformunabhängig und gilt für spätere
  Ziele mit). Kein Inhalts-Download, keine jw.org-Integration.