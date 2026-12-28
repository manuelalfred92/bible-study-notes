# Releases und automatische Updates

Diese Datei beschreibt, wie Releases erzeugt, signiert und veröffentlicht
werden und wie die automatische Update-Prüfung der App funktioniert.
Die Pipeline selbst liegt unter `.github/workflows/release.yml`.

> **Nicht-Zugehörigkeit:** Bible Study Notes ist ein unabhängiges,
> persönlich genutztes Werkzeug ohne Verbindung zu einem Verlag oder einer
> Organisation. Release-Texte halten sich bewusst neutral.

## Überblick

- Ein Tag der Form `v*.*.*` (z. B. `v0.2.0`) löst die Release-Pipeline aus.
- Der Workflow prüft in dieser Reihenfolge: Frontend-Tests,
  Inhalts-Reinheits-Prüfung, Versions-Synchronität, Übereinstimmung von Tag
  und App-Version, Rust-Tests. Schlügt eine Prüfung fehl, wird **nicht**
  gebaut und **nichts** veröffentlicht.
- Danach baut `tauri-action` das Linux-x64-AppImage. **Wichtig:** Die
  Update-Artefakte werden nur erzeugt, wenn **beides** gesetzt ist —
  `bundle.createUpdaterArtifacts: true` in `src-tauri/tauri.conf.json`
  **und** die privaten Signier-Schlüssel als Umgebungsvariablen. Fehlt
  die Einstellung, gebaut nur ein unsigniertes AppImage ohne `latest.json`
  und `.sig` (der Update-Check findet dann nichts). Mit beiden wird der
  Build signieren; `includeUpdaterJson` lädt zusätzlich `latest.json` hoch.
- Veröffentlicht wird als GitHub-Release mit allen Artefakten: AppImage,
  Signaturdatei und `latest.json`.

## Update-Endpunkt der App

Die App prüft Update-Checks ausschließlich gegen

```text
https://github.com/trstnjmn/bible-study-notes/releases/latest/download/latest.json
```

eingetragen in `src-tauri/tauri.conf.json` (`plugins.updater.endpoints`).
Der Public-Key für die Signatur-Verifikation ist ebenfalls dort eingebettet
(`plugins.updater.pubkey`).

## Signierschlüssel erzeugen und lagern

Das Schlüsselpaar wird **einmalig** erzeugt und lebt außerhalb des Repos:

```bash
# Einmalige Erzeugung (schon erfolgt); schreibt privaten + öffentlichen Schlüssel.
npx tauri signer generate -w ~/.config/bible-study-notes/tauri-signing.key
```

- **Privater Schlüssel + Passwort:** nur lokal unter
  `~/.config/bible-study-notes/tauri-signing.key` bzw.
  `tauri-signing-password.txt` (Rechte `600`) und als GitHub-Actions-Secrets.
  Niemals committen, niemals teilen.
- **Öffentlicher Schlüssel:** wird als Base64-Text in
  `src-tauri/tauri.conf.json` eingebettet (`plugins.updater.pubkey`). Der
  Wert muss exakt dem Inhalt von `tauri-signing.key.pub` entsprechen.

Die Secrets in GitHub hinterlegen (einmalig; ein Token mit Secret-Recht
oder die Weboberfläche unter *Settings → Secrets and variables → Actions*):

```bash
gh secret set TAURI_SIGNING_PRIVATE_KEY < ~/.config/bible-study-notes/tauri-signing.key
gh secret set TAURI_SIGNING_PRIVATE_KEY_PASSWORD --body "$(cat ~/.config/bible-study-notes/tauri-signing-password.txt)"
```

Wichtig: Das Passwort ohne abschließendes Zeilenende setzen
(`--body "$(cat …)"` entfernt das Zeilenende, das `echo` anhängt); das
Tauri-CLI liest beim Signieren eine Zeile ohne Zeilenende.

## Version angleichen und Release taggen

1. Version in **allen drei** Dateien gleichzeitig angleichen:
   `package.json`, `src-tauri/Cargo.toml` (`[package] version`),
   `src-tauri/tauri.conf.json` (`version`).
2. Prüfen (muss beide Richtungen abdecken — gleiche Werte bestehen,
   ein Abweichungslauf schlägt fehl):

   ```bash
   npm run check:version
   ```

3. Committen, Tag setzen und pushen:

   ```bash
   git add -A && git commit -m "Release v0.2.0"
   git tag v0.2.0
   git push origin main --tags
   ```

4. Die Pipeline vergleicht den Tag automatisch mit der App-Version
   (`package.json`); bei Abweichung bricht der Job ab, bevor gebaut wird.

## Erstinstallation (manuelles AppImage)

1. AppImage von der Release-Seite laden
   (https://github.com/trstnjmn/bible-study-notes/releases/latest).
2. Ausführbar machen und starten:

   ```bash
   chmod +x Bible-Study-Notes-*.AppImage
   ./Bible-Study-Notes-*.AppImage
   ```

3. Die Bibel-Datenbank entsteht **auf dem Gerät** erst durch den Import
   einer selbst bereitgestellten EPUB-Datei (siehe README). Es ist keine
   Bibel gebündelt; es werden keine Inhalte von jw.org geladen.

Ab der zweiten Installation übernimmt der Update-Check: Einstellungen →
Updates → „Prüfen“ (manuell) bzw. die automatische Prüfung beim Start
(einstellbar, standardmäßig an). Installation nur nach ausdrücklicher
Bestätigung; danach startet die App neu. Notizen, Einstellungen und die
Bibel-Datenbank bleiben bei jeder Installation unangetastet.

## Fehlerfälle in der App

- **Ungültige Signatur:** Das Update wird abgelehnt, die App meldet den
  Fehler und bietet die Release-Seite an. Es wird nichts installiert.
- **Nicht beschreibbare App-Datei** (z. B. AppImage auf schreibgeschütztem
  Medium): Meldung mit Link zur Release-Seite — dort manuell laden und
  ersetzen.
- **Offline/Netzwerkfehler:** Die manuelle Prüfung meldet den Fehlschlag
  als Meldung; die App bleibt voll nutzbar. Der stille Start-Check bleibt
  bei Fehlern komplett silent.

## Einschränkung: Verlust des privaten Schlüssels

Geht der private Schlüssel oder das Passwort verloren, lassen sich **keine
signierten Updates** mehr erzeugen. Bestehende Installationen laufen weiter
(ihr eingebetteter Public-Key bleibt gültig), können aber keine Updates
mehr empfangen. Ein neu erzeugtes Schlüsselpaar würde eine **manuelle
Neuinstallation** aller Geräte erzwungen, weil die App nur den einmal
eingebetteten Public-Key akzeptiert. Datenverlust gibt es dabei nicht:
Notizen und die Bibel-Datenbank liegen lokal im App-Datenverzeichnis.

## Checkliste vor jedem Release

Befehle, die der Workflow `release.yml` in derselben Reihenfolge fährt:

```bash
npm ci
npx vitest run          # Frontend-Tests
npm run check:content   # Inhalts-Reinheit
npm run check:version   # Versions-Synchronität (package/Cargo/tauri.conf)
# Tag-Passung zur App-Version wird im Workflow automatisch geprüft
(cd src-tauri && cargo test)
```

Danach: Tag setzen und pushen (Abschnitt „Version angleichen und
Release taggen“).