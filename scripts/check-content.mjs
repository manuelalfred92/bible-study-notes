#!/usr/bin/env node
/**
 * Content-Reinheitsprüfung (OpenSpec tasks 1.4, 10.9, 13.1).
 *
 * 1) Arbeitsbaum-Scan: keine Datei mit Endung .epub/.rtf/.jwpub und keine
 *    generierte Bibel-SQLite-Datei darf im Projekt liegen — ausgenommen
 *    `Examples/` (lokaler, ignorierter Referenzordner), `node_modules/` und
 *    Build-Verzeichnisse. Ein hineingelegter Fake `test.epub` muss
 *    therefore den Check zum Scheitern bringen.
 * 2) Getrackte-Dateien-Scan (Inhalt): Verweise auf `Examples/` oder
 *    Publikations-Endungen sind nur in bekannten Doku-/Spec-Pfaden erlaubt.
 *
 * Exit-Code 0 = sauber, 1 = verbotene Inhalte gefunden.
 */
import { execFileSync } from "node:child_process";
import { readdirSync, statSync, readFileSync } from "node:fs";
import { join, relative } from "node:path";

const ROOT = new URL("..", import.meta.url).pathname.replace(/\/$/, "");

const FORBIDDEN_EXT = /\.(epub|rtf|jwpub)$/i;
const FORBIDDEN_DB_RE = /(^|\/)(bible(-study-notes)?\.db(-wal|-shm)?|bible[^/]*\.sqlite\d?)$/i;

// Verzeichnisse, die der Arbeitsbaum-Scan überspringt (lokal/ignoriert/Build).
const SKIP_DIRS = new Set([
  ".git",
  "node_modules",
  "target",
  "gen",
  "Examples",
  "docs",
]);

// Pfade, deren INHALT Publikations-Endungen nennen darf (Doku/Specs/Guards).
const CONTENT_ALLOW_PREFIXES = [
  "README.md",
  "docs/",
  "openspec/",
  "scripts/check-content.mjs",
  ".gitignore",
  "src-tauri/tauri.conf.json",
];

const violations = [];

function walk(dir, cb) {
  let entries;
  try {
    entries = readdirSync(dir, { withFileTypes: true });
  } catch {
    return;
  }
  for (const entry of entries) {
    if (entry.isDirectory()) {
      if (SKIP_DIRS.has(entry.name)) continue;
      walk(join(dir, entry.name), cb);
    } else if (entry.isFile()) {
      cb(join(dir, entry.name));
    }
  }
}

// --- 1) Arbeitsbaum-Scan (Pfade) -------------------------------------------
walk(ROOT, (file) => {
  const rel = relative(ROOT, file);
  if (FORBIDDEN_EXT.test(rel)) {
    violations.push(`Publikations-Datei im Projekt: ${rel}`);
  }
  if (FORBIDDEN_DB_RE.test(rel)) {
    violations.push(`Generierte Bibel-Datenbank im Projekt: ${rel}`);
  }
});

// --- 2) Getrackte Dateien (Inhalt) ------------------------------------------
let tracked = [];
try {
  tracked = execFileSync("git", ["ls-files"], { cwd: ROOT, encoding: "utf8" })
    .split("\n")
    .filter(Boolean);
} catch {
  // Kein Git-Kontext: nur Pfad-Scan.
}

const TEXTY = new Set([
  "ts", "tsx", "js", "mjs", "cjs", "json", "md", "rs", "toml", "css",
  "html", "svelte", "yaml", "yml", "sh", "txt", "conf",
]);

for (const rel of tracked) {
  // Pfad selbst verbieten (auch bei getrackten Dateien).
  if (/(^|\/)Examples\//.test(rel) || FORBIDDEN_EXT.test(rel) || FORBIDDEN_DB_RE.test(rel)) {
    violations.push(`Verbotener Pfad getrackt: ${rel}`);
    continue;
  }
  const allowed = CONTENT_ALLOW_PREFIXES.some((p) => rel.startsWith(p));
  if (allowed) continue; // Doku darf Formate nennen.
  const ext = rel.split(".").pop()?.toLowerCase();
  if (!TEXTY.has(ext)) continue;
  let text;
  try {
    text = readFileSync(join(ROOT, rel), "utf8");
  } catch {
    continue;
  }
  if (/(^|[\s"'`(=])Examples\//.test(text)) {
    violations.push(`Verweis auf Examples/ in ${rel}`);
  }
  if (/\.(epub|rtf|jwpub)\b/i.test(text)) {
    violations.push(`Verweis auf Publikations-Endung in ${rel}`);
  }
}

if (violations.length > 0) {
  console.error("Content-Prüfung FEHLGESCHLAGEN:");
  for (const v of violations) console.error("  - " + v);
  process.exit(1);
}
console.log("Content-Prüfung bestanden: keine verbotenen Inhalte gefunden.");
