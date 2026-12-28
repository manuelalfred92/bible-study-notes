/**
 * Typdeklaration für scripts/version-sync.mjs (Task 12.1), damit Tests
 * und svelte-check die exportierte Logik typisiert nutzen können.
 */

export interface ExtractedVersions {
  packageJson: string | null;
  cargo: string | null;
  tauriConf: string | null;
  errors: string[];
}

export function extractVersions(texts: {
  pkg: string;
  cargo: string;
  tauriConf: string;
}): ExtractedVersions;

export function findMismatches(v: ExtractedVersions): string[];