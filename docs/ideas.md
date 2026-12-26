# Ideas

> [!NOTE]
> These are ideas, not promises: not all of them will be implemented, and
> any that are may end up working differently. The viewer stays a viewer, so
> editing features are out of scope.

**Navigating a vault or folder**

- [ ] Quick switcher: <kbd>Ctrl</kbd>/<kbd>⌘</kbd>-<kbd>O</kbd> for a fuzzy
  finder over file names, headings and aliases.
- [ ] Command palette (<kbd>⌘</kbd>/<kbd>Ctrl</kbd>-<kbd>K</kbd>): one
  search over files, headings and viewer commands.
- [ ] Hover previews of linked notes and headings, and of footnotes, and
  tooltips showing where a web link goes.
- [ ] Graph view: how notes link, for the whole folder or this note's
  neighbours, and a heatmap of the most linked notes.
- [ ] Unlinked mentions: notes that name this one without linking to it.
- [ ] Bookmarks for notes, headings and searches, as a sidebar tab.
- [ ] A sticky breadcrumb of the headings you're under, while scrolling.
- [ ] Recently changed: the folder's files by modification time, as a
  sidebar tab.
- [ ] A calendar of daily notes (`2026-11-27.md`), and previous/next day
  links on them.
- [ ] Task overview: every open task across the folder, grouped by file,
  with ticking working there too.
- [ ] Task progress ("4 of 9 done") in the toolbar and on each list, and a
  key to hide finished items.
- [ ] A link health tab: broken links, orphan notes and missing anchors in
  the folder, from `--check-links`.
- [ ] Open a random note (Obsidian's "random note"), for rediscovering a
  vault.
- [ ] Reopen last session: the files you had open, at the same places and
  scroll positions.
- [ ] Note hierarchies from dotted names (`project.ideas.md`) shown as a
  tree, and placeholder notes for links to notes not written yet (as in
  Dendron and Foam).
- [ ] Search hits highlighted on the page a search result opens.
- [ ] Type to filter the Contents tab, for documents with many headings.
- [ ] Tags: nested tags (`#projects/garden`) as a tree in the Tags tab,
  tag search in the file finder (`#tag`), and the tag chips of a folder
  listing's files.

**Obsidian and plugin syntax**

- [ ] Block references: `^block-id` anchors, `[[Note#^id]]` links and
  `![[Note#^id]]` embeds.
- [ ] `aliases:` for wiki links, and typed display of properties (dates,
  links, lists, checkboxes).
- [ ] Read-only Dataview queries (```` ```dataview ```` tables and lists
  from the vault's front matter), and Obsidian Bases (`.base` files).
- [ ] Tasks plugin queries (```` ```tasks ````) and Obsidian search blocks
  (```` ```query ````), as lists of results.
- [ ] Kanban boards (the Kanban plugin's Markdown files), read-only.
- [ ] JSON Canvas: `.canvas` files as a pannable board.
- [ ] More embeds: `![[file.pdf]]` (with `#page=N`), `![[clip.mp4]]` and
  `![[song.mp3]]` as players, and `![[file.csv]]` and `![[part.stl]]`
  drawn as they are with `![](…)`.
- [ ] Excalidraw drawings (`.excalidraw`, `.excalidraw.md`).
- [ ] Flashcards: review `#card` notes and `Q::A` lines with spaced
  repetition, as in Logseq and Obsidian's plugins (only the review
  schedule is saved, not the notes).
- [ ] Fold nested list items (outliner style, as in Logseq), remembered
  per file.
- [ ] Inline footnotes (`^[a note right here]`) and `==highlights==`
  outside Obsidian mode too.
- [ ] Callout options: `> [!note|wide]` metadata and custom callout types
  from the vault's CSS snippets.

**Rendering**

- [ ] KaTeX macros (`\R`, `\vec` …) from front matter or the settings file.
- [ ] Includes: `<!-- include chapter2.md -->` to assemble long documents,
  with live updates following the included files.
- [ ] Custom processors: pipe the Markdown through a command (Pandoc, a
  preprocessor) before rendering.
- [ ] Image captions from the title (`![alt](a.png "Caption")` as a
  figure).
- [ ] Footnotes as sidenotes in the margin, when the window is wide enough.
- [ ] A ```` ```chart ```` block over a table or CSV file, drawn offline.
- [ ] Chemistry in math: `$\ce{H2O + CO2 -> H2CO3}$`, with KaTeX's mhchem
  extension.
- [ ] Inline AsciiMath in running text (not only blocks), and V3000
  molfiles.
- [ ] 3D models with their colours and materials (glTF, 3MF, OBJ with
  `.mtl`), and molecules as ribbons for proteins.
- [ ] Maps with an offline base map (coastlines and borders bundled at low
  detail), so tracks and points have some context without web tiles.
- [ ] Redraw a page when a file it shows as an image changes (models, maps,
  molecules, calendars), not only when the Markdown is saved.
- [ ] Other Markdown dialects' extras: MkDocs admonitions (`!!! note`),
  content tabs (`=== "Linux"`), and Pandoc attributes on headings and
  images (`{#id .class width=50%}`).
- [ ] Citations: `[@doe2020]` from a `.bib` or CSL JSON file, with a
  bibliography at the end (as in Zettlr and Pandoc).
- [ ] Numbered figures, tables and equations, with cross-references
  (`@fig:map`), as pandoc-crossref does.
- [ ] CriticMarkup review marks (`{++added++}`, `{--removed--}`,
  `{>>comment<<}`), shown like the rendered diff.
- [ ] Page breaks for printing and PDFs (`<!-- pagebreak -->`).
- [ ] Code annotations: `# (1)` markers in code blocks that open a note,
  as in MkDocs Material.
- [ ] Collapsible code blocks (```` ```python fold ````) and tab sets, as in
  Quarto.
- [ ] GitLab's `[[_TOC_]]` table of contents marker.
- [ ] More themes: GitHub's dark dimmed and high-contrast variants, and a
  sepia reading theme.
- [ ] Word-level highlighting in ```` ```diff ```` blocks: which words
  changed between a removed line and the added line after it.

**Other formats**

- [ ] Jupyter notebooks (`.ipynb`): Markdown cells, highlighted code and
  the saved outputs (text, tables, images, charts), without running
  anything.
- [ ] JSON, YAML and TOML files as foldable trees, in the file list like
  CSV tables.
- [ ] Other markup through Pandoc when it's installed: reStructuredText,
  Org and AsciiDoc files.
- [ ] Subtitles: a `clip.vtt` next to `clip.mp4` becomes the video's
  captions.
- [ ] Railroad (syntax) diagrams from EBNF, and bit-field / register
  layouts in WaveDrom's style.
- [ ] Mind maps from an ordinary Markdown list (```` ```markmap ````).
- [ ] Barcodes (Code 128, EAN-13), like the QR code blocks.
- [ ] Points from a CSV with latitude and longitude columns, on a map.
- [ ] Colour palettes (```` ```palette ````, `.gpl`, `.ase`) as named
  swatches, and font files (`.ttf`, `.otf`, `.woff2`) as a type specimen.
- [ ] Terminal recordings (asciinema `.cast`) shown as their last screen,
  or played back.
- [ ] MusicXML sheet music.
- [ ] More diagrams through installed programs, like Graphviz: TikZ (via
  LaTeX), Mscgen, blockdiag/seqdiag, Structurizr and draw.io files.
- [ ] Kroki diagram types through a Kroki server you run yourself (pages
  stay offline otherwise).
- [ ] Calendar times in your own time zone, and a month grid view.
- [ ] PDFs linked like images (`![](paper.pdf)`) shown in an embedded
  viewer.

**Git**

- [ ] A whole-repository diff: every changed Markdown file, each opening
  its rendered diff (`--diff` on a folder).
- [ ] Compare two files (`--diff-file other.md`) or two revisions.
- [ ] The file at any revision (`--rev v1.0`), and a History tab: the
  file's commits, each opening its rendered diff.
- [ ] Choose staged or unstaged changes for `--diff`.
- [ ] Blame in the source view (<kbd>v</kbd>): author and date beside each
  line, as editors show it.
- [ ] Click a commit in blame to see that commit's rendered diff of the
  file.

**Reading**

- [ ] Focus mode: dim everything but the current paragraph or section,
  with a reading ruler.
- [ ] A reading progress bar and a heading minimap.
- [ ] Read aloud with the system's speech, highlighting each sentence.
- [ ] Reading width and font choices in the toolbar, remembered.
- [ ] Readability statistics: reading level, sentence length, longest
  paragraphs and overused words, each linked to its place.
- [ ] The headings as a zoomable mind map.
- [ ] Split view: two documents side by side, or the page and its source
  scrolling together.
- [ ] Speaker notes and a presenter view (timer, next slide) for
  presentation mode.
- [ ] Marp-style slide directives (`<!-- paginate: true -->`, a class or
  background per slide), slide themes, step-by-step reveals, and an
  overview grid of all slides.
- [ ] Keyword highlighting from a word list, and word-frequency and
  repetition reports (as in Marked 2).
- [ ] A word count target, with progress in the toolbar.
- [ ] Fold a section by clicking its heading in the page, remembered per
  file.
- [ ] Mark every block that changed on save, not only the first.
- [ ] Step through a page's images with the arrow keys once one is
  enlarged, as a gallery.
- [ ] A glossary of the page's abbreviations, and reading time for each
  section in the contents.
- [ ] Proofing: highlight doubled words, passive voice and your own list
  of words to watch for.
- [ ] Optionally dim bright images and screenshots in dark themes.
- [ ] Accessibility: a skip link and visible focus for keyboard users, and
  diagrams described by their source (Mermaid's `accTitle`, chart titles)
  for screen readers.
- [ ] The viewer's own text (toolbar, help, settings) translated, following
  the system language.

**Speed**

- [ ] Keep highlighted code and drawings on disk between runs (keyed by
  their text and the version), so a file's first page in a new viewer is
  as quick as a re-render (about 3 ms instead of 90–180 ms).
- [ ] Render the other files in a folder in the background, and fetch a
  linked page when the pointer rests on its link, so moving between
  files is instant.
- [ ] Very large files: render the visible part first, then the rest.
- [ ] Share drawn diagrams between windows and with exports: the page
  sends what Mermaid and the chart libraries drew back to the viewer,
  which keeps it for other pages, `-o` and static sites.
- [ ] Lighter exports: `-o` pages with diagrams drawn ahead of time as SVG
  (through a headless browser), so they don't carry 5 MB of Mermaid.
- [ ] Load the highlighter's grammars for the languages a folder uses in
  the background at startup.
- [ ] An optional resident viewer (a login item or user service) that new
  files open in, so opening one starts no process at all.

**Working with an editor**

- [ ] Preview unsaved edits: the VS Code extension sends the buffer as you
  type.
- [ ] Scroll the editor from the preview (`--goto` in reverse).
- [ ] Neovim, Sublime Text and JetBrains integrations like the VS Code
  extension: open the preview, follow the cursor.

**Exporting**

- [ ] EPUB export, for a file or a folder, and DOCX through Pandoc when
  it's installed.
- [ ] PDF options: paper size, margins, page numbers, header and footer, a
  cover page from the front matter, and bookmarks from the headings.
- [ ] Slides to PDF, one slide per page, and to PowerPoint.
- [ ] A print-all page: a folder joined into one document, in the order
  of a `SUMMARY.md` (as in mdBook) or the file names, to print or save as
  one PDF.
- [ ] Export from the browser page too: a toolbar menu for PDF, HTML or
  rich text (native windows have File > Export).
- [ ] `-o` with local images, video and audio embedded too (today they're
  linked), so the page can be emailed as one attachment.
- [ ] Export to plain GitHub Markdown: wiki links, embeds and includes
  resolved, for publishing an Obsidian note elsewhere.
- [ ] Save a diagram, chart, map, model or math block as SVG or PNG.
- [ ] Copy a selection as Markdown (the source it came from) as well as
  rich text.
- [ ] Copy a link to a heading or a block, from its link icon.
- [ ] Graph, tags and backlinks in `-o` static sites.
- [ ] Search in exported sites, from an index written at export time
  (working from disk too).
- [ ] `-o site/ --watch`: rebuild only the changed pages on save.
- [ ] Versioned sites: a version picker for docs exported from several git
  tags (as Docusaurus does).
- [ ] Site navigation: page order and titles from front matter,
  previous/next links and a `sitemap.xml`.

**Sharing and devices**

- [ ] `--host`: let other devices on your network view the page, protected
  by a token in the address, with a QR code in the terminal for phones.

**Command line**

- [ ] Honour `$BROWSER`, the usual Unix way to choose a browser, below
  `--browser` and the settings file.
- [ ] `--body`: write just the rendered HTML fragment, without the page
  around it or the inlined libraries, for use in pipelines.
- [ ] `--format json` for `--lint` and `--check-links`, for CI and other
  tools, and columns in their `file:line:col:` reports.
- [ ] `-q`, `--quiet`: only errors, without the "Opened …" and
  "Serving …" lines.
- [ ] Print the address instead of starting a browser when there's no
  display (over SSH, or no `DISPLAY` or `WAYLAND_DISPLAY` on Linux).
- [ ] `--no-config`: ignore the settings file, so scripts and CI get the
  same output on every machine.
- [ ] Reload the settings file on SIGHUP, as servers do.
- [ ] Live standard input: keep reading after the first document, each
  NUL-separated one replacing the page (`some-generator | markdown-viewer`).
- [ ] `--size 1200x800` and `--at X,Y` for where a new window opens.

**Native integration**

*The app*

- [ ] One app for every folder: a native viewer that serves windows for
  several folders, so a real macOS app bundle can replace the Finder
  droplet and Finder, Open With, Spotlight and the Dock all show one
  "Markdown Viewer". Launched on its own, it opens the Recent page.
- [ ] Release the app: `Markdown Viewer.app` in each release and a
  Homebrew cask (`brew install --cask`), signed and notarized; on Windows
  an installer that adds Start menu and Open With entries.
- [ ] A `markdown-viewer://` address scheme (`markdown-viewer://open?file=…&line=…`),
  so editors, notes and web pages can open a file at a line.
- [ ] Tabs on Windows and Linux: a tab bar holding several pages in one
  window (macOS has its own tabs).
- [ ] Keep the system's recent documents up to date: the Dock and File >
  Open Recent on macOS, jump lists on the Windows taskbar, and recently
  used files on Linux desktops.

*Previews and search*

- [ ] Quick Look on macOS (space on a `.md` file in Finder, with
  thumbnails), a preview handler and thumbnails in Windows Explorer, and a
  thumbnailer for Linux file managers.
- [ ] A **Preview Markdown** service: select Markdown text in any app and
  see it rendered (the Services menu on macOS, a tray item for the
  clipboard elsewhere).
- [ ] Search your notes from the desktop: a GNOME search provider and a
  KDE KRunner plugin, and Raycast and Alfred extensions listing recent
  files and headings.

*The tray*

- [ ] Recent files, Preview Clipboard and a quick open in the tray menu,
  not only the running viewers.
- [ ] A global shortcut (set in the settings file) that brings the
  newest viewer forward, or previews the clipboard.
- [ ] Drop files on the Dock or tray icon to open them.

*Sharing and exporting*

- [ ] The system's Share menu (macOS) and Share sheet (Windows) for the
  page, as PDF or HTML.
- [ ] Copy a diagram, chart or formula as an image, with the native
  clipboard, from a right-click menu.
- [ ] **Export as PDF** and **Export as HTML** Quick Actions in Finder and
  Explorer's right-click menu, without opening a window.
- [ ] Shortcuts actions on macOS ("Render Markdown", "Export PDF"), and
  PowerToys Run / Command Palette entries on Windows.

*Look and feel*

- [ ] Translucent sidebars where the system has them (macOS vibrancy,
  Windows 11 Mica).
- [ ] A small floating preview window that follows your editor's
  file, kept on top and half transparent when not in use.
- [ ] Desktop notifications when a watched file gets lint or link
  problems, or a background viewer stops with an error.
- [ ] Pinch to zoom and two-finger swipes for back and forward in native
  windows.

**Platform and packaging**

- [ ] A browser per file type or folder in the settings file, and a
  toolbar button to open the page in your everyday browser.
- [ ] The VS Code extension on the Marketplace and Open VSX.
- [ ] A Nix flake, a winget package and a Flatpak.
- [ ] A GitHub Action and a pre-commit hook for `--check-links` and
  `--lint`.
- [ ] An optional update check, off by default.
- [ ] A terminal mode (`--terminal`): read a file in the terminal, with
  paging, links and search (as Glow and Frogmouth do).
- [ ] A browser extension that renders `.md` files opened directly in the
  browser (`file://` and raw GitHub links) the same way.
