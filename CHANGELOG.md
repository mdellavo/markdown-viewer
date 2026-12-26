# Changelog

Changes by date, generated from the git history by `scripts/changelog.sh`.

## 2026-12-26

- Shorter README: architecture and ideas move to docs/; AGENTS.md commands as CI runs them (c9167cd)
- Date-based CHANGELOG.md generated from git; hand-written notes become RELEASE_NOTES.md (a11544e)
- Pages workflow: Node 24 versions of the Pages actions (cd2deee)
- Update serde_json to 1.0.157 (RUSTSEC-2026-0649, -0650, -0659) (4b530cb)

## 2026-12-02

- Commit pending work in progress (11a51cf)

## 2026-11-30

- Tests: no temporary folder for the tray test on Windows (2f5505b)
- Release 0.20.1 (5f77220)
- --install-tray; a native-windows .rpm; a new native integration wishlist (4296f1f)

## 2026-11-29

- Release 0.20.0 (59c572e)
- Native windows: find, keep on top, sessions, macOS tabs and Dock menu, --tray, PDFs without Chrome, Explorer Open With, Linux native packages (d9d3d17)
- Landing page: light/dark switch (f0f7f1c)
- Release 0.19.0 (f9accd4)
- Open pages in native windows by default where they work (a3a5858)
- Slides example: fade between slides (4ae5cbf)
- Stop the viewer even if its page left before the exit watcher started (78eed6d)
- Notice closed pages within 3 s; native slide report waits for the transition to end (8d44e88)
- Screenshots of native windows on macOS, Windows and Linux in the README and on the landing page (18d01bb)
- Windows menu bars follow the page's theme; better Linux screenshots (54352fa)
- Native-window screenshots on each platform; title bars follow the page's theme (b76949c)
- Release 0.18.1 (0f97ee1)
- Fix pages stuck on Rendering… for paragraphs starting with non-ASCII text (5c6df8e)
- Test slide transitions whatever the machine's reduced-motion setting (33d6822)
- Release 0.18.0 (5b72366)
- GitHub Pages landing page (faa4492)
- Tests: wait longer for slow machines (6356b9e)
- Native windows on macOS, Windows and Linux; new files from the file finder (0b6ced4)
- Slide transitions in presentation mode (e433f32)

## 2026-11-28

- Test: save atomically so the file watcher can't see a half-written file (0632a53)
- Reports use the platform's path separator; piped-stdin test on Unix only (c58d8cb)
- Release 0.17.0 (50c9ded)
- Front matter titles; Unix behaviour (exit codes, pipes, stdin, several files, SIGTERM); live patches, parallel highlighting, faster long pages; rendering architecture docs (85b322c)
- Blame: show the block under the pointer once git answers (6b0d865)
- Release 0.16.0 (1e94ec6)
- Blame on hover, edit links for GitLab/Bitbucket/Codeberg/Gitea, remembered math, lazy and sized images; wishlist update (042fe61)
- Release 0.15.1 (c0a8f1e)
- Steadier, quicker pages: remembered drawings in the first paint, sized images, lazy layout of long pages, shorter save debounce, page fades (288f3fc)

## 2026-11-27

- Release 0.15.0 (7f62a5f)
- Stream pages, fix reopening race, add git footer, open faster (fcc8e8e)
- Fix lints reported by newer clippy (b10909c)
- Release 0.14.0 (d8c8549)
- Add many drawn formats, tags, and faster page loads (93633d3)
- Release 0.13.0 (22dd77a)
- Add maps, STL models, a rendered git diff and more Markdown syntax (31fe22f)
- Release 0.12.0 (1c7d556)
- Add a Recent sidebar tab, removable recent items, and a new Recent page (ff5d207)
- Release 0.11.0 (1657670)
- Fix security and state-file issues; add a file tree and navigation (90fac9f)
- Add a todo list of feature ideas to the README (38e152d)

## 2026-11-26

- Release 0.10.0 (a832500)
- Document the source view (de60d59)
- Add a source view, quick for long files and optionally plain (bcef6e7)
- Release 0.9.0 (b2625b4)
- Document settings, About, web addresses, background viewers and Quickstart (9de7e12)
- Add settings, About and credits, web addresses and background viewers (f4dd1ac)
- Fix the release's Scoop install step; add a Scoop check workflow (b3ed302)
- Release 0.8.0 (96c70d7)
- Make the recent-files test work on Windows (4c56771)
- Show the light screenshot and demo stacked, with captions (bd5def6)
- Add a README demo of live reload beside the screenshot (14d40b7)
- Add Windows support: builds, tests, zips and a Scoop bucket (1fd7914)
- Move the install instructions above the features in the README (f96cac1)
- Release 0.7.1 (101cc89)
- Add a guide to writing custom CSS (7676e21)
- Let custom CSS override the theme's colour variables (88c038f)
- Release 0.7.0 (e585f62)
- Document tables, references, linting, recent files and desktop integration (4e8d93c)
- Ship the desktop entry in the .deb, .rpm, tarball and AUR package (eddb499)
- Add CSV/TSV tables, sortable tables, GitHub references, --lint, recent files and Linux desktop integration (f9c758b)
- Release 0.6.0 (105ef31)
- Document task lists, site export, the AUR and building packages (76d9ff8)
- Add an AUR package and move workflows to Node 24 actions (3ca91a0)
- Add clickable task lists and static site export (7661e24)

## 2026-11-25

- Release 0.5.0 (2464e72)
- Document the 0.5.0 features (6cfbab6)
- Add Zed and VS Code integrations (3820e57)
- Add --goto, link checking, code block extras, git changes and more (4e20bb3)
- Release 0.4.0 (fd7e9a2)
- Generate the same completions and man page on every platform (2ebf6d6)
- Make two browser tests independent of the machine (98313d3)
- Document the 0.4.0 features and refresh the screenshots (5779e0a)
- Build Linux packages, publish to crates.io, update the tap automatically (37bc7aa)
- Add click-to-source, search, presentation, Obsidian notes and more (fbf7e8f)
- Release 0.3.0 (2a019f1)
- Add README screenshots and document the new features (2821caa)
- Add viewer UI, folder mode, PDF export, styles and settings (b4bd074)
- Release 0.2.0 (3dbd5eb)
- Add macOS Finder integration (dbf2d99)
- Homebrew formula: satisfy brew audit --strict (c6c226f)
- Build macOS release binaries on macos-latest (eb6cbe3)
- Don't crash the server when stdout is closed (20f464c)
- Initial release of markdown-viewer 0.1.0 (3ecf644)
