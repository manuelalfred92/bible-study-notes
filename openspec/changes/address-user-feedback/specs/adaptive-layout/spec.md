# Spec Delta

## Purpose

Macht die Seitenleisten auf dem Desktop per Drag resizeable und lässt den Editor
die volle verfügbare Breite nutzen.

## ADDED Requirements

### Requirement: Resizable side panes on desktop
On expanded (desktop) layouts the left pane (navigation/note list) and the right
pane (reading sidebar) SHALL be resizable by dragging a divider between the panes.
Each pane SHALL respect a minimum and maximum width, and the chosen widths SHALL
persist across restarts.

#### Scenario: Drag the left divider
- **WHEN** the user drags the divider between the note list and the editor
- **THEN** both panes resize live, stop at the configured minimum/maximum, and keep the new width after restart

### Requirement: Editor uses full available width
On desktop layouts the editor pane SHALL expand to use all width not taken by the
side panes, with comfortable padding, instead of a fixed narrow column.

#### Scenario: Editor fills space
- **WHEN** the window is widened on desktop
- **THEN** the editor pane grows to fill the available width with padding preserved