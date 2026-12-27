# Spec Delta

## Purpose

Let users read and edit comfortably in light or dark design, choose classic color schemes, create their own accent color, and tune typography consistently across every view.

## ADDED Requirements

### Requirement: Light, dark, and system design modes
The app SHALL offer `Hell`, `Dunkel`, and `System` as design modes. `System` SHALL follow the operating system's light/dark preference and update live when the system preference changes. The chosen mode SHALL persist across restarts and apply to every screen, pane, sheet, dialog, menu, and toolbar.

#### Scenario: Switch to dark design
- **WHEN** the user selects `Dunkel` in Settings
- **THEN** the entire app switches to the dark color tokens immediately without restarting or losing the open note

#### Scenario: Follow system change
- **WHEN** the design mode is `System` and the operating system switches from light to dark while the app is open
- **THEN** the app updates to the dark design automatically

#### Scenario: Persist design mode
- **WHEN** the user selects `Dunkel`, closes the app, and reopens it
- **THEN** the app starts in dark design

### Requirement: Classic color schemes
The app SHALL provide at least six selectable classic color schemes: `Klassisch Grün`, `Klassisch Blau`, `Klassisch Rot`, `Klassisch Gold`, `Klassisch Violett`, and `Klassisch Anthrazit`. Each scheme SHALL define a coordinated accent and derived surface colors for both light and dark design. The default SHALL be `Klassisch Grün`.

#### Scenario: Choose a classic scheme
- **WHEN** the user selects `Klassisch Blau` in the color scheme sheet
- **THEN** buttons, links, active states, selection highlights, and quote accents change to the blue scheme immediately and remain blue after restart

#### Scenario: Preview light and dark
- **WHEN** the user opens the color scheme sheet
- **THEN** each scheme and the preview show how the selection looks in light and dark design before confirming

#### Scenario: Scheme remains valid in dark design
- **WHEN** `Klassisch Gold` is selected and the design mode is dark
- **THEN** the app uses the dark variant of the gold scheme with readable foreground, accent, and link colors

### Requirement: Custom accent color
The app SHALL let users define their own accent color using a color area/hue control, a classic palette of quick colors, and a hexadecimal input. The picker SHALL show a live preview for light and dark design. Invalid hex values SHALL be rejected with inline feedback, and cancelling the picker SHALL leave the previously active scheme unchanged.

#### Scenario: Apply a custom color
- **WHEN** the user enters `#2F7D86` and confirms `Farbe übernehmen`
- **THEN** the app stores the custom color, derives coordinated light and dark accent surfaces, and applies them immediately

#### Scenario: Reject invalid hex value
- **WHEN** the user enters `#12ZZ` in the hex field and attempts to confirm
- **THEN** the app keeps the picker open, shows a validation message, and does not change the active colors

#### Scenario: Cancel custom color
- **WHEN** the user picks a different color and selects `Abbrechen`
- **THEN** the previously active classic or custom scheme remains unchanged

### Requirement: Derived custom palette maintains contrast
For every classic or custom accent, the app SHALL derive hover/dark accent, soft background, link, and selected-state colors for both light and dark design. Normal text SHALL meet at least WCAG AA contrast of 4.5:1 against its background, and graphical controls and large text SHALL meet at least 3:1.

#### Scenario: Contrast check for all schemes
- **WHEN** the automated appearance check evaluates every classic scheme and a sample of custom colors in light and dark modes
- **THEN** all normal text and control combinations meet the required contrast ratios

#### Scenario: Custom color in dark mode
- **WHEN** a dark custom accent is chosen and the app is in dark design
- **THEN** links and active controls automatically receive a lighter derived tone so they remain readable

### Requirement: Appearance applies across all components
Theme tokens SHALL cover all app surfaces, including desktop panes, tablet layouts, phone screens, bottom sheets, popups, reading sidebar, Bible view, settings, selection toolbar, context hints, toast/error states, scrollbars where styled, and editor quote blocks. Components SHALL NOT use unthemed hard-coded surface or text colors.

#### Scenario: Reading surface matches theme
- **WHEN** the app is in dark design and the user opens a Bible reference in the reading sidebar or popup
- **THEN** the sidebar or sheet, verse text, reference links, and action buttons use the dark theme tokens

#### Scenario: Settings follow selected scheme
- **WHEN** the user changes the classic color scheme while Settings is open
- **THEN** active controls, toggles, sliders, and previews in Settings reflect the new scheme immediately

### Requirement: Typography settings
The user SHALL be able to configure font size, font family (system, sans-serif, or serif), and line spacing. The settings SHALL apply to note text and Bible text, persist across restarts, and keep body/editor text at least 16 CSS pixels on compact layouts.

#### Scenario: Increase font size
- **WHEN** the user increases the font size in Appearance settings
- **THEN** note and Bible text update immediately and the minimum compact-layout size is not reduced below 16 CSS pixels

#### Scenario: Choose serif font
- **WHEN** the user selects the serif font family
- **THEN** note and Bible body text display in a serif face while headings and controls remain legible
