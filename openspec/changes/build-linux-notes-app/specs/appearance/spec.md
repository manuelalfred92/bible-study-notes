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

### Requirement: No native WebView button chrome
The app SHALL reset native WebView button chrome (`border`, `background`, `padding`, `appearance`) globally so no OS-drawn button surface appears in light or dark design. Root `color-scheme` SHALL follow the selected design mode.

#### Scenario: No native grey button chrome in dark design
- **WHEN** dark design is active on an expanded layout
- **THEN** inactive navigation items, tags, and buttons use themed transparent or `--panel-3` surfaces rather than light grey OS button chrome, and active items show the accent surface with `--on-accent` text

#### Scenario: Native color-scheme follows design mode
- **WHEN** the user switches between `Hell` and `Dunkel`
- **THEN** the root `color-scheme` follows so OS-drawn controls such as scrollbars and remaining native menus match the selected design

### Requirement: One compact control design
Buttons, navigation items, labels, tags, chips, and selectors SHALL share one compact, theme-token-based control language on expanded layouts (about 28–30 CSS pixels height, 8–10 pixels radius, 12–13 pixels font). Active controls SHALL use the accent surface with `--on-accent` foreground; inactive controls SHALL use transparent or `--panel-3` with `--muted` foreground and a hover cue. Component overrides SHALL NOT introduce a second button scale or chrome style.

#### Scenario: One button design across the app
- **WHEN** primary buttons, icon buttons, navigation items, labels, tags, and segmented controls are rendered on desktop
- **THEN** they share the same corner radius, typography scale, border treatment, and hover/active pattern, with only the compact secondary-control height scale differing
- **AND** compact and medium layouts still keep 44 by 44 CSS pixel touch targets

### Requirement: In-app styled dropdown menus
Where a dropdown's open option list is visible, the app SHALL render it as an in-app themed listbox instead of an OS-drawn native `<select>` popup. Trigger and options SHALL use the shared control design and theme tokens (`--panel`, `--line-strong`, `--shadow`, `--accent-soft`, `--accent-dark`) and support pointer, keyboard, and accessible `combobox`/`listbox`/`option` semantics with selection state.

#### Scenario: Category filter dropdown in dark design
- **WHEN** the user opens the category dropdown below the note search in dark design
- **THEN** the menu surface, option rows, hover cue, and selected state use dark theme tokens and no OS-drawn light popup appears

#### Scenario: Category dropdown matches the search field
- **WHEN** the category dropdown below the note search is rendered
- **THEN** its closed trigger has the same width and height as the search field, and its option rows share that height

#### Scenario: Keyboard and dismissal in dropdown
- **WHEN** the dropdown menu is open and the user presses arrow keys, Enter, Escape, or clicks outside
- **THEN** the active option moves, the chosen category is applied, or the menu closes and returns focus to the trigger

### Requirement: Typography settings
The user SHALL be able to configure font size, font family (system, sans-serif, or serif), and line spacing. The settings SHALL apply to note text and Bible text, persist across restarts, and keep body/editor text at least 16 CSS pixels on compact layouts.

#### Scenario: Increase font size
- **WHEN** the user increases the font size in Appearance settings
- **THEN** note and Bible text update immediately and the minimum compact-layout size is not reduced below 16 CSS pixels

#### Scenario: Choose serif font
- **WHEN** the user selects the serif font family
- **THEN** note and Bible body text display in a serif face while headings and controls remain legible
