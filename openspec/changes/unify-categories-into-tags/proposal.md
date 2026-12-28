# Proposal

## Why

Nach der Tag-Erweiterung (`address-user-feedback`, Blöcke 1–3) gibt es in der App
zwei parallele Ordnungssysteme: die drei festen Kategorien (`Allgemein`,
`Arbeitsheft`, `Kongress`) und die frei wählbaren Tags. Der Nutzer hat Rückmeldung
gegeben, dass das unübersichtlich ist, und die Variante **„Alles zu Tags vereinen"**
gewählt: Die drei Kategorien werden zu normalen Tags, es bleibt genau EIN Filter,
eine Notiz kann mehrere Tags tragen. Bestandsnotizen werden migriert (Kategorie →
Tag), es geht nichts verloren.

Im Anschluss hat der Nutzer entschieden, dass das vereinte System in der App
„**Kategorien**" heißen soll, nicht „Tags". Gewählter Umfang: **nur die
Oberfläche** — Datenbank-Tabellen, Code-Identifikatoren und Test-IDs bleiben
beim bestehenden `tag`-Namen, nur alle sichtbaren Texte sprechen von
„Kategorien".

## What Changes

- **Bezeichnung „Kategorien":** Die App nennt das vereinte System überall
  „Kategorien" (Filter, Verwaltunsdialog, Editor-Zeile, Karten, Bestätigungen).
  Datenbank-Tabellen (`tags`/`note_tags`), Code-Identifikatoren und Test-IDs
  bleiben unverändert bei `tag`.
- **Migration (Schema v4):** Die drei Kategorien `Allgemein`, `Arbeitsheft`,
  `Kongress` werden als Seed-Tags angelegt; jede bestehende Notiz erhält das Tag
  ihrer bisherigen Kategorie. Danach entfällt die `category`-Spalte der Notizen.
- **Ein Filter:** Der Kategorie-Filter in der Notizliste entfällt; der
  verbleibende Filter (Testid `tag-filter`) übernimmt dessen Platz und heißt in
  der UI „Kategorien" — er listet alle Kategorien mit Zählern.
- **MWB-Import:** Wochenheft-Notizen erhalten automatisch die Kategorie
  `Arbeitsheft` (sie wird bei Bedarf neu angelegt, falls der Nutzer sie
  gelöscht hat).
- **Keine Standardkategorie mehr:** Die Einstellung „Standardkategorie für neue
  Notizen" entfällt; neue Notizen starten ohne Tags (Zuordnung über die
  Tag-Zeile im Editor). Beim Einfügen einer Notiz aus Textzwischenablage gibt es
  keine Kategorie-Auswahl mehr.
- **Notiz-Editor:** Kategorie-Pill und Kategorie-Auswahl im Editor entfallen; die
  vorhandene Tag-Zeile bleibt und ist die einzige Zuweisungs-UI.
- **Backup & Export:** `.bnotes`-Exporte führen Tags statt Kategorien; alte
  Backups (mit `category`-Feld) bleiben importierbar — die Kategorie wird beim
  Wiederherstellen als Tag zugeordnet. Markdown-Export schreibt
  `tags: [...]` statt `category: ...` ins Frontmatter.
- **API:** `Category`-Typ, `category`-Felder und `notes_category_counts` entfallen;
  die Notizliste filtert nur noch nach Tag und Suchtext.

## Capabilities

> Hinweis: `openspec/specs/` ist noch leer, weil `build-linux-notes-app` und
> `address-user-feedback` nicht archiviert sind. Die Änderungen werden als Delta
> gegen die Capability-Pfade geschrieben, die diese Änderungen einführen bzw.
> ändern. **Archivierungsreihenfolge:** erst `build-linux-notes-app`, dann
> `address-user-feedback`, dann diese Änderung — sonst würden die REMOVED-/
> MODIFIED-Deltas ins Leere laufen.

### Modified Capabilities

- `notes`: Die Kategorien-Anforderung entfällt; das vereinte System heißt in
  der UI „Kategorien" (Single-Filter, Seed-Kategorien aus Migration, neue
  Migrations-Anforderung).
- `content-import`: MWB-Import weist automatisch die Kategorie `Arbeitsheft` zu;
  Einfügen aus Textablage ohne Kategorie-Auswahl; die künftige Auswahl beim
  allgemeinen EPUB-Import wird auf „Kategorien" umgestellt.
- `data-transfer`: Backup- und Markdown-Export führen Kategorie-Listen;
  Legacy-Backups mit `category`-Feld bleiben importierbar (die Kategorie wird
  beim Import zugeordnet).
- `settings`: „Standardkategorie für neue Notizen" entfällt.
- `bible-reader`: „In Notiz einfügen" ohne offenen Notiz legt eine Notiz ohne
  Kategorie-Zuordnung an.
- `appearance`: Das gestaltete Dropdown wird als einziger Kategorie-Filter
  verwendet (listet alle Kategorien; Verhalten unverändert).
- `adaptive-layout`: Zustandserhalt und Leerzustände beziehen sich auf den
  aktiven Kategorie-Filter (es gibt nur noch diesen einen).

### New Capabilities

Keine neuen Fähigkeitspfade.

## Impact

- **Datenbank:** Migration v4 ist teils destruktiv (Löschen der `category`-Spalte
  nach dem Backfill). Der Abwärts-Migrationspfad (Downgrade auf Schema v3) wird
  nicht unterstützt — wie bisher nur vorwärts.
- **Überschreibt Teilarbeiten:** Die bereits umgesetzte Task 2.3 aus
  `address-user-feedback` („Tag-Filter … neben dem Kategorie-Filter") wird durch
  diesen Wechsel superseded: der Kategorie-Filter entfällt, der Tag-Filter wird
  der einzige Filter und heißt in der UI „Kategorien". Die noch offenen Blöcke
  4–9 von `address-user-feedback` verwenden bei der Implementierung die neue
  Bezeichnung.
- **Keine neuen externen Abhängigkeiten.**
- **Out of scope:** Keine weiteren Tag-Funktionen (Verwaltung/Zuweisung existieren
  bereits), kein Android-Port, keine Inhalts-Downloads.