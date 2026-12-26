# Release notes

Notable changes in each release, written by hand. The GitHub release for a
tag uses its section. For every commit by date, see
[CHANGELOG.md](CHANGELOG.md) (generated from git).
The format follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project uses [Semantic Versioning](https://semver.org/).

## [Unreleased]

### Added

- `--debug` (or `MARKDOWN_VIEWER_DEBUG=1`) prints the configuration in
  effect (settings file, remembered preferences, command line, environment)
  and then what happens: server requests with their status and time, pages
  connecting and leaving, what pages report (opened, loaded, hidden,
  closed, live updates, script errors), native windows and menu commands,
  browsers started, file changes and re-renders, and shutdown.
- `-q`/`--quiet` prints nothing: no addresses, messages, warnings or errors,
  nor the web engine's own output (the exit status still says whether it
  worked). `-o -` still writes the page.

### Changed

- `--goto` with native windows opens the file in its own window when the
  running viewer was started for its folder, instead of moving that
  viewer's window to it, and scrolls a window already showing the file to
  the line without bringing it in front of your editor.

## [0.20.1] - 2026-11-30

### Added

- `--install-tray` starts the tray (`--tray`) at login, and now: a
  LaunchAgent on macOS, the `Run` key on Windows, an autostart entry on
  Linux. `--uninstall-tray` removes it. Only one tray runs at a time.
- Linux: an `.rpm` of `markdown-viewer-native` (Fedora, RHEL), beside the
  `.deb`.

## [0.20.0] - 2026-11-29

### Added

- Native windows:
  - **Edit > Find** (⌘F) finds text in the page, with Find Next and
    Previous (⌘G, ⇧⌘G); the folder search is now Search Files… (⌥⌘F).
  - **Window > Keep on Top**, remembered per file.
  - Quitting with windows open reopens them next time, at the pages they
    showed.
  - macOS: windows can be tabs (Window > Merge All Windows, or
    `native_tabs = true` to open them that way), and the Dock icon's menu
    lists your recent files.
  - Window icons on Windows and Linux.
- `--pdf` without Chrome: builds with native windows print through the
  system's web engine when no Chromium-based browser is installed.
- `--tray`: a menu bar or tray icon listing the running viewers, to bring
  one forward or stop it.
- Windows: `--install-explorer` adds Markdown Viewer to Explorer's Open
  With for Markdown, CSV and TSV files (`--uninstall-explorer` removes it).
- Linux: `markdown-viewer-native` packages (`.deb` and archives) with native
  windows, needing WebKitGTK.

### Changed

- Building needs Rust 1.92 or newer.

## [0.19.0] - 2026-11-29

### Changed

- Pages open in native windows by default on macOS and Windows (and Linux
  builds with the `native` feature, when there's a display). Elsewhere, and
  on Windows without WebView2, they open in the browser's app window as
  before. `open = "app"` (or **Open as** in the settings dialog) keeps the
  browser.
- Native windows' title bars follow the page's light or dark theme, and
  on Windows so does the menu bar.

### Fixed

- The viewer stops within about 8 seconds of its last page closing, as
  intended, instead of up to 20: it noticed closed pages only every 15
  seconds.
- A viewer whose page loaded and closed while the browser was still being
  opened kept running until stopped by hand.

## [0.18.1] - 2026-11-29

### Fixed

- Pages with a paragraph starting with certain non-ASCII text (such as
  "Settings… (⌘,)", in markdown-viewer's own README) stayed on
  "Rendering…": the table-of-contents check failed on them, and the viewer
  then couldn't show that file again until restarted. A file that can't be
  rendered now shows an error on the page instead.

## [0.18.0] - 2026-11-29

### Added

- Native windows (`--native`, or `open = "native"`): pages in the
  viewer's own windows instead of a browser, using the system's web engine
  through wry: WebKit on macOS, WebView2 on Windows, and WebKitGTK on Linux
  for builds with the `native` feature. Windows reopen at their size and
  place, a file already open is brought forward, other files in the same
  folder open in the same app, and web links open in your browser.
  - Menus: File (Open…, Open Folder…, Open Recent, Export HTML and PDF,
    Print), Edit (with Find), View (theme, source, sidebar, zoom, present),
    Go (back, forward, reload), Window and Help (shortcuts, About).
  - Drop files or folders on a window to open them.
  - The app has its own icon in the Dock.
  - Without WebView2 on Windows, it says so and uses the browser.

- New files from the Files sidebar: type a name in the filter and click
  **New file**, or press its new **+** button, type the name and press
  Enter. The Markdown file is made beside the current page (or from the
  served folder's top, for `/name`), opened in your editor, and shown.

- Slide transitions in presentation mode: slides fade into each other, or
  slide or zoom with `transition: slide` / `zoom` in the front matter
  (`none` for none). Reduced motion turns them off, and the
  `--mdv-slide-duration` variable (250ms) sets their length for `--css`.

## [0.17.0] - 2026-11-28

### Added

- `--lint` and `--check-links` take any number of files and folders
  (`markdown-viewer --lint $(git ls-files '*.md')`), and `-` for standard
  input.
- On macOS and Linux, text piped in with no FILE is the document
  (`cat notes.md | markdown-viewer`), as with `-`.
- A front matter `title:` names the page: it's the window title, and it
  replaces the file name in the Files sidebar (filtering matches it too),
  search results, Recent, folder listings and static sites' file list.

### Changed

- Live updates send only what changed: the blocks an edit touched, and how
  far the rest moved, instead of the whole page on every save (under 1 KB
  instead of 1.5 MB for an edit in a 5,000-paragraph file, and shown about
  40% sooner). A page that's already up to date isn't sent the page again
  when it connects.
- The first render of a code-heavy file is about twice as fast: code
  blocks are highlighted on several threads at once.
- The word count, contents list and copy buttons are built just after the
  page first appears, not before.
- Long pages made mostly of paragraphs load much faster again (a
  5,000-paragraph page: 0.7 s instead of 2.8 s): paragraphs are no longer
  skipped while off screen, which cost more than it saved. Code, tables,
  lists and diagrams still are, and load faster than before.
- Exit status 2 for errors (1 stays "problems found" for `--lint` and
  `--check-links`), so scripts can tell the two apart.
- `--lint` and `--check-links` show paths as you gave them (relative to
  where you ran it, not to the file's folder) and print their summary to
  stderr, leaving stdout to the problems.
- Writing to a pipe whose reader stopped (`-o - | head`) ends quietly
  instead of reporting "Broken pipe".
- On Unix, the viewer stops cleanly on SIGTERM (`kill`) as on Ctrl-C:
  pages are told, and it's taken out of the list of running viewers.

## [0.16.0] - 2026-11-28

### Added

- Blame (<kbd>B</kbd>): rest the pointer on a paragraph to see who last
  changed it, when, and the commit, from `git blame`.
- The page footer's edit link works for GitLab, Bitbucket, Codeberg and
  Gitea repositories too ("Edit on GitLab" …), not only GitHub.

### Changed

- Math the browser has typeset before is shown in the first paint, so
  lines no longer shift as formulas are typeset.
- Images further down a served page load as you near them, and AVIF, HEIC
  and SVG images (with an absolute size) keep their space while loading,
  like PNG, GIF, JPEG and WebP.

## [0.15.1] - 2026-11-27

### Changed

- Faster and steadier pages: diagrams and charts the browser remembers are
  shown before the page first appears instead of just after.
- Local images in PNG, GIF, JPEG and WebP get their size from the file, so
  the page doesn't move down as each one loads.
- Long pages (150 blocks or more) skip laying out and drawing what's off
  screen until you scroll near it.
- Saves show up sooner: about 40 ms from save to page instead of 70.
- Moving between pages in the viewer fades (Chromium browsers; not with
  reduced motion), and the reading position is restored again once
  diagrams have drawn.

## [0.15.0] - 2026-11-27

### Added

- A file committed to git says at the foot of its page when it last
  changed and by whom, with an "Edit on GitHub" link when its remote is on
  GitHub. `last_updated = false` in the settings file turns it off.

### Changed

- Pages no longer open blank while they render: served pages are sent in
  two parts, so the window shows the page's colours at once, with a
  "Rendering…" note if it takes more than a moment, and fills in when the
  page is ready.
- Opening a file is faster: the browser starts before anything is
  rendered (the README's window now comes up in about 50 ms instead of
  250 ms), and a page whose file was saved without changes isn't rendered
  again.

### Fixed

- Opening a file again just after closing its window could say "Already
  open" and then show "This site can't be reached": the old viewer stopped
  before the new page arrived. A new launch now claims the running viewer,
  which stays up for the page (or, if it's already stopping, the launch
  starts a new one).

## [0.14.0] - 2026-11-27

### Changed

- Faster pages: text shows before diagram, math and chart libraries load;
  diagrams on screen are drawn first and are remembered by the browser, so
  reloads and returning to a page show them at once; the first page is
  rendered while the browser opens; unchanged code blocks and drawings
  aren't redone on each save; live updates follow saves sooner; and served
  pages share their styles and viewer script, which the browser keeps.

### Added

- Tags: front matter `tags:` and, in Obsidian notes, `#tags` in the text
  are shown as chips, and a Tags sidebar tab (<kbd>#</kbd>) lists every tag
  in the folder with the files using it.
- More drawings from code blocks, made when the page is built (offline, in
  exports and PDFs): ```` ```bob ```` (Svgbob ASCII art), ```` ```pikchr ````,
  ```` ```wavedrom ```` timing diagrams, ```` ```qr ```` codes, and
  ```` ```fen ````/```` ```pgn ```` chess boards. Click a diagram to enlarge
  it.
- ```` ```dot ````, ```` ```plantuml ```` and ```` ```d2 ```` diagrams, drawn
  by Graphviz, PlantUML or D2 when installed.
- Vega-Lite charts (```` ```vega-lite ````), sheet music in ABC notation
  (```` ```abc ````) and molecules from SMILES (```` ```smiles ````), with the
  libraries bundled and loaded only on pages that use them.
- GPX, KML and WKT maps, OBJ, PLY and OFF models, and model and map files
  shown as images (`![part](part.stl)`, binary STL too).
- glTF (`.gltf`, `.glb`, ```` ```gltf ````) and 3MF models.
- Molecules: molfiles as structure diagrams; 3D molfiles, XYZ and PDB as
  balls and sticks that turn when dragged.
- Calendars: ```` ```ics ```` blocks and `.ics` files as a list of events.
- AsciiMath in ```` ```asciimath ```` blocks.
- Video and audio linked like images become players.
- Colour swatches after colours in inline code (`` `#0969da` ``), as on
  GitHub.

## [0.13.0] - 2026-11-27

### Added

- GeoJSON and TopoJSON maps (```` ```geojson ````, ```` ```topojson ````)
  and STL 3D models (```` ```stl ````), drawn from the code blocks GitHub
  draws. Maps show points, lines and areas over a latitude and longitude
  grid (no web map tiles), with properties on hover and GitHub's style
  properties; click to enlarge. Models are shaded, and turn when dragged.
  Both are drawn when the page is built, so exports and PDFs have them.
- A rendered diff: `--diff REV` shows a file with what changed since a git
  revision marked, added text in green and removed text struck through in
  red, with a word count summary. It follows the file as you save, and
  works with `-o` and `--pdf`.
- Definition lists, `^superscript^`, `~subscript~` and abbreviations
  (`*[HTML]: HyperText Markup Language`).

### Changed

- A single-tilde `~text~` is now subscript. On GitHub it strikes through;
  `~~text~~` still does.

## [0.12.0] - 2026-11-27

### Added

- A **Recent** tab in the sidebar (<kbd>h</kbd>) lists the files and
  folders you opened lately on every served page. Files outside the
  folder being viewed open in a viewer of their own.
- Remove an item from the recent list with its × button, on the Recent
  page or in the sidebar.

### Changed

- Sidebar tabs are icons, with the selected tab's name beside its icon,
  so all four fit (names show on hover).
- The Recent page is a list of rows grouped by when you opened them, with
  icons for files, folders and tables, and it updates itself when the list
  changes.

## [0.11.0] - 2026-11-26

### Added

- Back, forward and reload buttons at the start of the toolbar (app
  windows have no browser controls), with <kbd>[</kbd>, <kbd>]</kbd> and
  <kbd>r</kbd> as shortcuts.
- Links to web pages, and to local files the viewer doesn't show as pages
  (images, PDFs and so on), open in a new browser window. Links between
  documents and within the page stay in the viewer's window.

### Changed

- The Files sidebar is a folder tree, like an editor's file explorer:
  folders open and close with a click and stay as you left them while you
  move between pages, the current file's folders start open, and a folder
  holding just one folder shows as one row (`.github / workflows`).
  Filtering shows the matches with their folders open.

### Fixed

- Saved preferences, reading positions and the Recent list could be lost
  when two viewers or two requests saved at once. Saves now hold a lock and
  replace the file in one step; the settings file is also replaced in one
  step.
- Folder listings and exported sites linked wrongly to names containing
  `#`, `?` or `%`.
- Compare to git (`D`) marked every line as new outside a repository when
  git spoke a language other than English.
- A folder export with both `index.md` and `README.md` lost `index.md`'s
  page; `index.md` is now the folder's page, and README gets its own.
- `--pdf` deleted an existing PDF before knowing the new one would be
  written; a failed run now leaves it alone.
- Changing the `obsidian` setting in the settings dialog half-applied it
  to the running viewer. It now applies from the next run, as the dialog
  says.

### Security

- A `<base>` tag in a document could make served pages load Mermaid or
  KaTeX from another site, which could then change settings and run the
  editor command. Pages now refuse `<base>` and load the libraries from
  the viewer's own address.
- HTML and SVG files in a served folder ran their scripts on the viewer's
  address, where they could reach its endpoints. Files from the folder are
  now served sandboxed (PDFs excepted, which run no page scripts).
- A request for `//host` on a folder named `host` redirected to that
  site; folder redirects now stay on the viewer.

## [0.10.0] - 2026-11-26

### Added

- View a page's Markdown source (`v`, or the code button in the toolbar):
  syntax highlighted with line numbers, updated as the file changes.
  Switching keeps your place, and double-clicking a line opens the
  editor there. It works for web addresses, standard input and the
  clipboard too, and copying those pages now includes their Markdown. It
  opens at once with the plain source, then highlights it (with a busy
  indicator); `source_highlighting = false` (also in the settings dialog)
  turns highlighting off.

## [0.9.0] - 2026-11-26

### Added

- Web addresses: `markdown-viewer https://…/file.md`, including GitHub and
  GitLab file pages and repository addresses (which show the README).
  Relative links and images point back at the web, and open pages
  re-fetch every 10 seconds. Fetched with `curl`.
- Hide the toolbar's word count and reading time with <kbd>w</kbd> (or by
  clicking it); the choice is remembered. `word_count = false` (also in the
  settings dialog) hides it by default.

- A settings dialog (<kbd>,</kbd> or the gear in the toolbar) that changes
  the settings file and applies the change at once: rendering options
  update the page, the style and custom CSS reload it, and launch options
  are used next time. Changes keep the file's comments and are only saved
  if valid.

- An About section in the help (`?`): version and release notes, commit,
  build target, compiler, bundled Mermaid and KaTeX, links to the
  changelog, issues and license, and (when serving) the settings and state
  files, editor and served folder, with a button to copy it all.
- `markdown-viewer --version` shows the commit and build details (`-V`
  stays short).
- Credits in the help: the projects included in every page (Mermaid,
  KaTeX, GitHub's Markdown CSS, Octicons) and the Rust crates
  markdown-viewer is built with, with versions, licenses and links.
- `examples/slides.md`: an example deck for presentation mode.
- `examples/vault`: an example Obsidian vault with wiki links, embeds,
  callouts, highlights and comments.

### Changed

- Opening a page without `--watch` now serves it from a viewer in the
  background, so the settings dialog, live reload and everything else a
  served page has work there too. The command returns at once, and the
  viewer stops when the window closes. `--no-open` (without `--watch`)
  still writes a standalone file, and `--port` now works without `--watch`.
- Watch mode stops by itself once the window (or tab) it opened is closed:
  the server shuts down and the command exits after 5 seconds without a
  page. `--keep-running` or `exit_when_closed = false` keeps serving until
  Ctrl-C; `--no-open` never stops by itself.
- The `[TOC]` table of contents is a card with a "Contents" title and
  quieter, nested links. It folds: the whole list, or any section with
  sections under it. Folds are kept across live updates and opened for
  printing.

### Fixed

- Diagrams in presentation mode (s) were shrunk to a 16-pixel square by the
  rule for toolbar icons; they now show, sized to fill the slide. Math
  symbols drawn as SVG (such as square roots) were affected too.

## [0.8.0] - 2026-11-26

### Added

- Windows support: release zips for x64 and ARM64, a Scoop bucket
  (`scoop bucket add mdellavo https://github.com/mdellavo/scoop-bucket`),
  and `cargo binstall` downloads. On Windows the default browser comes from
  the registry, `--browser` finds Chrome, Edge, Brave, Vivaldi or Firefox in
  their install folders, `--pdf` uses Chrome or Edge, editors installed as
  `.cmd` files (VS Code, Cursor) work for click-to-source, `--clipboard`
  uses PowerShell, and settings live in `%APPDATA%\markdown-viewer`.
- PowerShell completions (`completions/_markdown-viewer.ps1`).

### Changed

- Line endings are LF on every platform (`.gitattributes`).

## [0.7.1] - 2026-11-26

### Added

- [Writing custom CSS](docs/custom-css.md), a guide to `--css`, and an
  example theme, `examples/custom.css`.

### Fixed

- Custom CSS can override the theme's colour variables (for example
  `.markdown-body { --fgColor-accent: … }`); before, the built-in theme
  rules won.

## [0.7.0] - 2026-11-26

### Added

- CSV and TSV files are shown as tables.
- Click a table's column header to sort by it.
- GitHub references (`#123`, `GH-123`, `owner/repo#123`, `@user`, commit
  hashes) link to the repository found from the git remote, or set with
  `github_repo`; `github_references = false` turns them off.
- `--lint` reports writing problems (skipped heading levels, several
  top-level headings, duplicate headings, images without alt text, empty
  links, code fences without a language); `lint_ignore` skips rules.
- Linux desktop integration: `--install-desktop` adds a "Markdown Viewer"
  application for Open With; the `.deb`, `.rpm` and AUR packages include it.
- Recent files: `--recent`, or no arguments in your home folder, lists the
  files and folders you opened lately (`recent = false` turns it off).

### Changed

- Running `markdown-viewer` with no arguments in your home folder shows the
  Recent page instead of browsing the whole home folder.

## [0.6.0] - 2026-11-25

### Added

- Tick task list boxes in the viewer to update the file.
- `-o DIR` for a folder writes a static site: linked pages, folder
  indexes, the images they use, and the viewer UI with a Files sidebar.
- An Arch Linux package, `markdown-viewer-bin` in the AUR, updated by the
  release workflow.

### Changed

- The workflows use the Node.js 24 versions of the GitHub actions
  (`checkout` v7, `upload-artifact` v7, `download-artifact` v8).

## [0.5.0] - 2026-11-25

### Added

- Text size keys (`+`, `-`, `0`), remembered between runs.
- `--goto FILE:LINE` scrolls a running viewer to a line (or opens one
  there); `--if-running` only scrolls. Zed tasks and a VS Code extension in
  `editors/` use it to show the cursor's line and follow the cursor.
- Code block extras in the info string: `title="…"`, highlighted lines
  (`{3-5}`), `showLineNumbers`; `--line-numbers` numbers every block; a wrap
  button on each block.
- Copy the page (`c`): rich text, with the Markdown as plain text.
- `--check-links` (and `--online` for web links), plus `l` in the viewer.
- Obsidian: `![[Note]]` and `![[Note#Heading]]` embed notes inline; a
  Backlinks tab (`b`) lists the files linking to the page.
- Show what changed since the last git commit (`D`).
- `[TOC]` and `<!-- TOC -->` markers insert a table of contents.

### Changed

- Live updates replace only the blocks that changed, so large files stay
  fast; source positions below an edit are updated in place.
- In an Obsidian vault, the whole vault is watched, and pages update when a
  note they embed or that links to them changes.

## [0.4.0] - 2026-11-25

### Added

- Click to jump to source: double-click a paragraph (or press `e`) to open
  the file in your editor at that line. `--editor` / `editor` setting, with
  Zed, VS Code, Cursor, Sublime Text and others detected automatically.
- Reading positions are remembered per file.
- YAML front matter is shown as a table, like GitHub (`--front-matter hide`
  to hide it, as before).
- Search the text of every file in the Files sidebar (`/`), with results
  linking to the matching line.
- Image and diagram zoom: click to enlarge, scroll to zoom, drag to pan.
- Presentation mode (`s`): full-screen slides split at `---` or headings.
- `--number-headings`.
- Opening a file that's already being viewed brings its window to the front
  instead of starting another viewer.
- Preview standard input (`markdown-viewer -`) and the clipboard
  (`--clipboard`, following it live with `--watch`).
- Obsidian notes, automatically inside a vault: wiki links, embeds,
  callouts (including folded ones), highlights and comments.
- Shell completions (bash, zsh, fish) and a man page, installed by Homebrew
  and the Linux packages.
- Debian and RPM packages for x86_64 and ARM64 on each release.
- Published to crates.io as `markdown-viewer-rs`, with `cargo binstall`
  support.
- Releases update the Homebrew tap automatically.

### Changed

- Every pull request now also builds the release binaries and packages.
- Browser tests of the viewer UI run in CI.

### Fixed

- Pages with many diagrams no longer jump away from the top while loading.
- Diagrams and math failed to load on served pages that had a heading named
  "Mermaid" or "KaTeX".
- Alert icons were missing on served pages.

## [0.3.0] - 2026-11-25

### Added

- Viewer toolbar and keyboard shortcuts (press `?`): switch theme with `t`
  (auto, light, dark) without reloading. Diagrams redraw to match.
- Keyboard navigation: `j`/`k`, `d`/`u`, `g`/`G`, and `n`/`p` for headings.
- Contents sidebar (`o`) that follows your place as you scroll.
- Folder mode: `markdown-viewer folder/` (or no argument) shows the folder's
  README or a file listing, and every Markdown file opened from it is live.
  A file list with a filter (`f`) in the sidebar.
- Live updates scroll to the first change and briefly highlight it.
- GitHub details: alert icons, the heading link icon, a copy button on code
  blocks, and `#gh-dark-mode-only` / `#gh-light-mode-only` images.
- Word count and reading time in the toolbar.
- `--pdf PATH` writes a PDF through a Chromium-based browser, and a print
  layout for printing from the browser.
- `--style github|wide|book|compact` and `--css PATH`.
- A settings file, `~/.config/markdown-viewer/config.toml`, for default
  options.
- The theme and sidebar you choose in the viewer are remembered between runs.
- README screenshots, in light and dark.

### Changed

- `--port` and `--exit-when-closed` no longer require `--watch` when serving
  a folder.

## [0.2.0] - 2026-11-25

### Added

- macOS Finder integration: `--install-finder` adds a "Markdown Viewer" app
  (Open With, double-click, drag and drop) and an "Open in Markdown Viewer"
  Quick Action for the current user; `--uninstall-finder` removes them.
- `--exit-when-closed`: in watch mode, exit once the page has been closed for
  5 seconds. Used by the Finder integration.
- The Homebrew formula explains how to turn on the Finder integration.

## [0.1.0] - 2026-11-25

### Added

- Render a Markdown file to a self-contained HTML page with GitHub styling
  (light, dark, or following the OS setting via `--theme`).
- GitHub Flavored Markdown: tables, task lists, strikethrough, autolinks,
  footnotes, alerts (`> [!NOTE]`), emoji shortcodes, heading anchors, and
  hidden YAML front matter.
- Syntax highlighting for fenced code blocks, done at render time (no JS).
- `--watch`: local server on 127.0.0.1 that live-reloads the page when the
  file changes, keeping the scroll position.
- Images and linked files next to the Markdown file are served in watch mode;
  linked `.md` files render as pages.
- `-o PATH` (or `-o -` for stdout) to write the HTML instead of opening it.
- `--browser`, `--port` and `--no-open` options.
- Content-Security-Policy that blocks scripts embedded in Markdown, and a Host
  header check against DNS rebinding.
- Release workflow publishing macOS and Linux binaries and a Homebrew formula.
- Mermaid diagrams in ```` ```mermaid ```` code blocks, drawn with a bundled
  copy of mermaid.js (12.3.0, works offline) in light or dark to match the
  page. Diagrams update in place in watch mode without flicker; a diagram
  with errors stays visible as source with the error on hover.
- Pages open as a minimal app window (no tabs or address bar) in Chrome,
  Edge, Brave, Chromium and Vivaldi, and in a new window in Firefox, Opera
  and Safari. Other browsers fall back to a new tab. Choose with `--app`
  (default), `--window` or `--tab`.
- `examples/example.md`, a tour of every supported feature.
- Math, typeset with a bundled copy of KaTeX (0.19.1, works offline):
  `$…$`, `$$…$$`, `` $`…`$ `` and ```` ```math ```` blocks, as on GitHub.
  Invalid TeX is shown in red; dollar amounts are left alone.
- README with a Features section listing everything supported.
- Stopping `--watch` with Ctrl-C closes the window markdown-viewer opened.
  Tabs, and pages opened by hand, stay open with a "stopped" banner.

[Unreleased]: https://github.com/mdellavo/markdown-viewer/compare/v0.20.1...HEAD
[0.20.1]: https://github.com/mdellavo/markdown-viewer/compare/v0.20.0...v0.20.1
[0.20.0]: https://github.com/mdellavo/markdown-viewer/compare/v0.19.0...v0.20.0
[0.19.0]: https://github.com/mdellavo/markdown-viewer/compare/v0.18.1...v0.19.0
[0.18.1]: https://github.com/mdellavo/markdown-viewer/compare/v0.18.0...v0.18.1
[0.18.0]: https://github.com/mdellavo/markdown-viewer/compare/v0.17.0...v0.18.0
[0.17.0]: https://github.com/mdellavo/markdown-viewer/compare/v0.16.0...v0.17.0
[0.16.0]: https://github.com/mdellavo/markdown-viewer/compare/v0.15.1...v0.16.0
[0.15.1]: https://github.com/mdellavo/markdown-viewer/compare/v0.15.0...v0.15.1
[0.15.0]: https://github.com/mdellavo/markdown-viewer/compare/v0.14.0...v0.15.0
[0.14.0]: https://github.com/mdellavo/markdown-viewer/compare/v0.13.0...v0.14.0
[0.13.0]: https://github.com/mdellavo/markdown-viewer/compare/v0.12.0...v0.13.0
[0.12.0]: https://github.com/mdellavo/markdown-viewer/compare/v0.11.0...v0.12.0
[0.11.0]: https://github.com/mdellavo/markdown-viewer/compare/v0.10.0...v0.11.0
[0.10.0]: https://github.com/mdellavo/markdown-viewer/compare/v0.9.0...v0.10.0
[0.9.0]: https://github.com/mdellavo/markdown-viewer/compare/v0.8.0...v0.9.0
[0.8.0]: https://github.com/mdellavo/markdown-viewer/compare/v0.7.1...v0.8.0
[0.7.1]: https://github.com/mdellavo/markdown-viewer/compare/v0.7.0...v0.7.1
[0.7.0]: https://github.com/mdellavo/markdown-viewer/compare/v0.6.0...v0.7.0
[0.6.0]: https://github.com/mdellavo/markdown-viewer/compare/v0.5.0...v0.6.0
[0.5.0]: https://github.com/mdellavo/markdown-viewer/compare/v0.4.0...v0.5.0
[0.4.0]: https://github.com/mdellavo/markdown-viewer/compare/v0.3.0...v0.4.0
[0.3.0]: https://github.com/mdellavo/markdown-viewer/compare/v0.2.0...v0.3.0
[0.2.0]: https://github.com/mdellavo/markdown-viewer/compare/v0.1.0...v0.2.0
[0.1.0]: https://github.com/mdellavo/markdown-viewer/releases/tag/v0.1.0
