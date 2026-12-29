/**
 * Baut `latest.json` für den automatischen Update-Check der App aus den
 * Artefakten einer GitHub-Release.
 *
 * Läuft in der Release-Pipeline (Job `updater-json`) NACH den Desktop-Builds
 * Linux/Windows/macOS: tauri-action erzeugt pro Job nur eine teil-`latest.json`
 * (nur die eigenen Artefakte), deshalb sammelt dieses Skript die signierten
 * Desktop-Artefakte aus dem Release-Asset-Ordner und setzt die Plattform-Map
 * zusammen. Signaturen stehen in den `.sig`-Dateien neben den Artefakten.
 *
 * Aufruf: `node scripts/updater-json.mjs <asset-Ordner>` (Write: latest.json).
 */
import { readdirSync, readFileSync, writeFileSync } from "node:fs";
import { join } from "node:path";

const tag = process.env.GITHUB_REF_NAME;
if (!tag || !/^v\d+\.\d+\.\d+$/.test(tag)) {
  console.error("GITHUB_REF_NAME fehlt oder ist kein v*.*.*-Tag.");
  process.exit(1);
}
const dir = process.argv[2] ?? "assets";
const version = tag.slice(1);
const base = `https://github.com/trstnjmn/bible-study-notes/releases/download/${tag}/`;

const files = readdirSync(dir);
const platforms = {};
for (const file of files) {
  let platform = null;
  if (file.endsWith(".AppImage")) platform = "linux-x86_64";
  else if (file.endsWith(".nsis.zip")) platform = "windows-x86_64";
  else if (file.endsWith(".app.tar.gz")) {
    platform = file.includes("aarch64") ? "darwin-aarch64" : "darwin-x86_64";
  }
  if (!platform) continue; // Android-APK, iOS-Zip, .sig etc. ignorieren.
  const sigPath = join(dir, `${file}.sig`);
  if (!files.includes(`${file}.sig`)) {
    console.error(`Signatur fehlt für ${file} — Release unsigniert?`);
    process.exit(1);
  }
  platforms[platform] = {
    url: base + file,
    signature: readFileSync(sigPath, "utf8").trim(),
  };
}

if (Object.keys(platforms).length === 0) {
  console.error("Keine Desktop-Artefakte gefunden — latest.json nicht erzeugt.");
  process.exit(1);
}

writeFileSync(
  "latest.json",
  JSON.stringify(
    {
      version,
      notes: "",
      pub_date: new Date().toISOString(),
      platforms,
    },
    null,
    2,
  ),
);
console.log(`latest.json (${version}):`, Object.keys(platforms).join(", "));