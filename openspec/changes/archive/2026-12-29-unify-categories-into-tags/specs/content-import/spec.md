# Spec Delta

## Purpose

Passt den Import an das vereinte Kategorie-System an: MWB-Notizen erhalten
automatisch die Kategorie `Arbeitsheft`, das Text-Einfügen bietet keine
Kategorie-Auswahl mehr, und die (künftige) Auswahl beim allgemeinen EPUB-Import
wird auf „Kategorien" umgestellt.

## MODIFIED Requirements

### Requirement: Import MWB EPUB with selectable weekly sections
The app SHALL import a selected meeting workbook EPUB as editable notes. It
SHALL detect weekly sections, ignore images, CSS, and `-extracted.xhtml`
pages, and extract each week's heading and main text. Before creating notes, a
preview SHALL list each week with a checkbox (all selected by default), allow
deselecting weeks and editing note titles, and on confirmation create one note
per selected week transactionally. Every created note SHALL carry the
`Arbeitsheft` category; if that category does not exist (for example because
the user deleted it), the import SHALL create it and assign it.

#### Scenario: Preview weekly sections
- **WHEN** the user selects a workbook EPUB containing multiple weekly sections
- **THEN** the preview lists each detected week heading with a checkbox, and all are selected by default

#### Scenario: Import all previewed weeks
- **WHEN** the user confirms the preview with all sections selected
- **THEN** the app creates one editable note per weekly section, each titled with that week's heading and containing that week's main text

#### Scenario: Imported notes carry the Arbeitsheft category
- **WHEN** a workbook import finishes
- **THEN** every created note carries the category `Arbeitsheft`, and the note list filtered by `Arbeitsheft` shows exactly those notes

#### Scenario: Missing Arbeitsheft category is recreated
- **WHEN** the user deleted the `Arbeitsheft` category before importing a workbook
- **THEN** the import creates the category again and assigns it to the imported notes

#### Scenario: Import only selected weeks
- **WHEN** the user unchecks one weekly section in the preview and confirms
- **THEN** notes are created only for the checked sections and the unchecked week is not imported

#### Scenario: Edit title in preview
- **WHEN** the user changes a section's title in the preview and confirms
- **THEN** the created note uses the edited title and the original week heading remains in the note content where extracted

#### Scenario: Cancel workbook import
- **WHEN** the user cancels the workbook preview
- **THEN** no notes are created and existing notes remain unchanged

#### Scenario: Invalid workbook file is rejected
- **WHEN** the user selects a non-EPUB file, an unreadable file, or an EPUB with no detectable weekly sections
- **THEN** the app shows an error and creates no notes

#### Scenario: Commit failure rolls back
- **WHEN** creating the selected notes fails partway through
- **THEN** the transaction is rolled back and no partial set of workbook notes remains

#### Scenario: Extracted citation pages are excluded
- **WHEN** the workbook EPUB contains `-extracted.xhtml` documents alongside weekly sections
- **THEN** those documents do not produce separate notes in the initial import

### Requirement: Paste plain text as a note
The app SHALL offer a plain-text paste action that creates an editable
rich-text note from the clipboard or pasted text. The paste dialog SHALL NOT
offer a category selection; the created note SHALL start without categories and
categories can be assigned later in the note editor. Paragraph breaks from the
pasted text SHALL be preserved. Pasting SHALL be the fallback for publications
or copied content without an EPUB import. The pasted text SHALL become an
ordinary note whose Bible references are recognized and clickable according to
the current detection settings.

#### Scenario: Paste convention program text
- **WHEN** the user pastes program text and confirms
- **THEN** a note is created containing the pasted text with its paragraph breaks, without a category, and is editable like any other note

#### Scenario: Assign categories after pasting
- **WHEN** the user opens a pasted note and assigns the category `Kongress` in the editor
- **THEN** the note keeps the pasted text and appears when filtering for `Kongress`

#### Scenario: Paste with Bible references
- **WHEN** the pasted text contains `Psalm 37:4`
- **THEN** the note recognizes the reference and shows the local NWT text when activated while the NWT is imported

#### Scenario: Paste from clipboard with empty content
- **WHEN** the clipboard contains no text when the user starts the paste action
- **THEN** the app shows the empty paste field and creates no note until the user enters and confirms text

#### Scenario: Imported or pasted text stays editable
- **WHEN** the user opens a note created by EPUB import or paste and adds formatting and additional text
- **THEN** the note contains both the original content and the additions after saving

### Requirement: General EPUB import with formatting and tag
The app SHALL let users import any user-provided EPUB file (not only the
meeting workbook), converting it to note(s) that preserve the EPUB's rich
formatting (headings, bold/italic/underline, lists, quotes, paragraphs). During
import the user SHALL be able to choose one or more categories (label
`Kategorien`) that are applied to the created notes.

#### Scenario: Import a general EPUB with a category
- **WHEN** the user imports a general EPUB, chooses the category `Bibliothek`, and confirms
- **THEN** the created notes keep the EPUB formatting and carry the category `Bibliothek`

#### Scenario: Formatting preserved
- **WHEN** an imported EPUB contains a bold heading and a bulleted list
- **THEN** the resulting note shows a bold heading and a bulleted list, not plain text