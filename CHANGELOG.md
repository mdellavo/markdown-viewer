# Changelog

Notable changes by date. Add an entry under the date when you make a notable change. Per-release notes are in RELEASE_NOTES.md.

## 2026-12-28

- Updated tray-icon to 0.29, rfd to 0.18, comrak to 1.5, tokio to 1.55 and other minor dependencies

## 2026-12-26

- Updated serde_json to 1.0.157 to fix RUSTSEC-2026-0649, -0650 and -0659, and moved serde, sha2 and pin-project-lite off yanked versions
- Moved the README's architecture section to `docs/architecture.md` and its feature ideas to `docs/ideas.md`, and updated AGENTS.md to list the commands CI runs
- Renamed the hand-written per-release notes to `RELEASE_NOTES.md`; the release workflow now takes GitHub release notes from it
- Fixed the Windows release build check in CI, which failed because the runner has no `unzip`
- Fixed flaky browser tests: they now save files as editors do, so the viewer can't pick up a half-written file
- Added Dependabot for GitHub Actions, Cargo and the VS Code extension, and moved the Pages workflow to Node 24 versions of the Pages actions

## 2026-12-02

- Added `--debug`, which prints the configuration in effect and then requests, page and window events and file changes
- Added `-q`/`--quiet`, which prints nothing while the exit status still reports success or failure
- Changed `--goto` with native windows to open the file in its own window, and to scroll a window already showing it without bringing it to the front

## 2026-11-30

- Added `--install-tray` and `--uninstall-tray` to start the tray at login on macOS, Windows and Linux, with only one tray running at a time
- Added an `.rpm` of `markdown-viewer-native` for Fedora and RHEL, installed and run on Fedora in CI
- Added a native integration list to the README's ideas
- Fixed the tray test on Windows

## 2026-11-29

- Added native windows on macOS, Windows and Linux, using the system's web engine, with menus, file drops and reopening where they were
- Made native windows the default where they work; `--app` or `open = "app"` keeps the browser
- Added find, keep on top, session restore, macOS window tabs and a Dock menu, the `--tray` icon, PDF export without Chrome, Explorer Open With and Linux native packages
- Added slide transitions in presentation mode (fade by default; `slide`, `zoom` or `none` from front matter)
- Added a GitHub Pages landing page with a light/dark switch, and native-window screenshots for each platform
- Fixed pages stuck on "Rendering…" for paragraphs starting with non-ASCII text, and viewers that could take 20 s or never stop after their window closed

## 2026-11-28

- Added front matter titles and Unix behaviour: exit codes, pipes, standard input, several files and SIGTERM
- Added live patches, parallel highlighting and faster long pages, plus rendering architecture docs
- Added blame on hover and edit links for GitLab, Bitbucket, Codeberg and Gitea
- Made pages steadier and quicker: remembered drawings and math in the first paint, sized and lazy images, lazy layout of long pages, a shorter save debounce and page fades
- Fixed reports to use the platform's path separator

## 2026-11-27

- Added streamed pages that show the theme at once, a "Last updated … / Edit on GitHub" footer, and faster opening; fixed a race when reopening a file
- Added diagrams drawn at render time (Svgbob, Pikchr, WaveDrom, QR codes, chess, and Graphviz/PlantUML/D2 when installed) and Vega-Lite, ABC music and SMILES molecules
- Added maps and 3D models (GeoJSON, TopoJSON, STL, GPX, KML, glTF and more), molecules, calendars, AsciiMath, media players, tags and `--diff REV`
- Added definition lists, superscript, subscript and abbreviations
- Added a Recent sidebar tab and a Recent page, a folder tree in the Files sidebar, and back, forward and reload buttons
- Fixed security and state-file issues: `<base>` is forbidden, folder files are served sandboxed, and preferences are saved under a lock

## 2026-11-26

- Added Windows support: builds, tests, x64 and ARM64 zips, a Scoop bucket and PowerShell completions
- Added a settings dialog, About and credits, web addresses, background viewers and a source view
- Added clickable task lists, static site export (`-o DIR`), CSV/TSV tables, sortable tables and GitHub references
- Added `--lint`, recent files and Linux desktop integration
- Added an AUR package, a custom CSS guide with overridable theme colours, and a README demo of live reload
- Fixed the release's Scoop install step

## 2026-11-25

- Released the first version: a Rust CLI that renders Markdown with GitHub styling, Mermaid and KaTeX, with live reload in `--watch` mode
- Added the viewer UI (toolbar, contents sidebar, shortcuts), folder mode, PDF export, page styles and a settings file
- Added click-to-source, search, presentation mode, Obsidian notes, standard input and clipboard previews, completions and a man page
- Added `--goto`, link checking, code block extras, git changes, and Zed and VS Code integrations
- Added macOS Finder integration, Linux packages, crates.io publishing and automatic Homebrew tap updates
- Fixed a server crash when stdout was closed
