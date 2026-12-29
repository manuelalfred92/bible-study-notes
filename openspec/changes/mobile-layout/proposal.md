# Proposal

## Why

Die Mobile-Praxis (insbesondere Android — das nächste Ziel) zeigt
Layout-Probleme: Im Querformat nutzen Notizspalte und Bibel die Breite
nicht sinnvoll und die Navigation wandert nicht unten (#28), das
Kapitel-Raster der Bibel zeigt sehr lange Listen mit zu großen Buttons
(#27), und in den Einstellungen quetschen schmale Screen-Zeilen die
Steuerelemente neben den Text, statt sie untereinander zu stapeln
(„Eigene Farbe", „Breite der Seitenleiste", „Vorschläge ab").

## What Changes

- **Mobiles Querformat:** Die Notizspalte verhält sich wie im
  Hochformat — bei ausgewählter Notiz ausgeblendet, ohne Auswahl
  vollbreit als Notizliste. Die Bibel-Nutzung nutzt auf Mobilgeräten
  die volle Breite.
- **Navigation immer unten:** Auf Mobilgeräten sitzt die primäre
  Navigationsleiste in beiden Ausrichtungen unten (Hochformat ist
  bereits korrekt; im Querformat ist sie es aktuell nicht).
- **Desktop:** Die Notizspalte lässt sich zusätzlich zur vorhandenen
  Sidebar-Einklappung ein- und ausblenden (Toggle).
- **Kapitel-Raster (#27):** Kapitel-Buttons werden kompakter; die
  Spaltenzahl passt sich der Bildschirmbreite an — auf breiten Screens
  mehr Spalten, auf Mobilgeräten bleiben die Targets gut antippbar.
- **Settings-Zeilen am Phone:** Passt ein Steuerelement nicht neben
  Titel + Beschreibung, wird es unterhalb in voller Breite gestapelt
  (≤ 699 px). Kurze Zeilen (Titel + Toggle) bleiben einzeilig.

## Capabilities

### New Capabilities

(Keine — alle Änderungen erweitern vorhandene Capabilities.)

### Modified Capabilities

- `adaptive-layout`: Notizspalten-Regeln im mobilen Querformat, Bibel
  vollbreit auf Mobilgeräten, Navigation unten in beiden
  Ausrichtungen, Desktop-Toggle für die Notizspalte.
- `bible-reader`: Kapitel-Raster wird kompakt und breitenadaptiv (#27).
- `settings`: Zeilen stapeln sich auf schmalen Screens, wenn das
  Steuerelement nicht neben dem Text passt.

## Impact

- **Nur Frontend** (keine DB-/Backend-Änderung): `layout.svelte.ts`
  (plattform-/orientierungsabhängige Regeln), `AppShell`,
  `BottomNav`/`SidebarNav`/`NavItems`, `BibleArea` (Kapitel-Raster),
  Settings-Komponenten + `settings-controls.css`, `platform.svelte.ts`.
- **Issues:** #27, #28. Mockups in `docs/` dienen als Orientierung;
  ein Android-Gerät ist Verifikationsziel.