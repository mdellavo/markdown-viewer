# AGENTS.md

Guidance for coding agents working in this repository.

## What this is

`markdown-viewer` is a Rust CLI that renders a Markdown file to a GitHub-styled
HTML page and opens it in the browser. `--watch` (or giving a folder) serves
it locally and pushes updates to the page when files change. Pages carry a
small viewer UI: toolbar, contents/files sidebar, keyboard shortcuts.

## Layout

- `src/main.rs`: CLI (clap), merging options with the settings file
  (`Settings`), `-o`, `--pdf` and serving. Opening a page without
  `--watch` re-runs the command detached as a background viewer
  (`launch_in_background`: `--watch --exit-when-closed` plus the hidden
  `--background`), relays its first line (the address) and returns; its
  stderr goes to `viewer.log` next to the state file. `--no-open` without
  `--watch` still writes a standalone page to the temp dir.
- `src/config.rs`: the settings file (`Config`, TOML, unknown keys are
  errors) and remembered viewer preferences (`Prefs`: theme and sidebar,
  JSON state file). `MARKDOWN_VIEWER_CONFIG` / `MARKDOWN_VIEWER_STATE`
  override their paths; the tests always set both. Change saved
  preferences only with `Prefs::update` (a lock across threads and
  processes, then an atomic replace): viewers and requests save
  concurrently.
- `src/theme.rs`: page CSS for all themes at once, switched by
  `<html data-mdv-theme>` (it splits GitHub's stylesheet into shared rules
  and per-scheme variables), the print layout, and `--style` CSS. Theme
  selectors are wrapped in `:where()` so `--css` stylesheets can override
  the variables with plain `.markdown-body` rules; keep it that way (a
  browser test checks `examples/custom.css`).
- `docs/custom-css.md`: the guide to `--css`. Update its class and variable
  tables when page markup or styles change.
- `docs/architecture.md`: how the program and the rendering pipeline fit
  together, for people. Update it when that changes.
- `docs/ideas.md`: the feature wishlist. Remove an idea once it's built.
- `RELEASE_NOTES.md`: hand-written notes per release (Keep a Changelog);
  the release workflow uses the tag's section. `CHANGELOG.md`: notable
  changes by date, written by hand.
- `src/github.rs`: post-processing to match GitHub's HTML: alert icons and
  heading link icons.
- `src/docs.rs`: `Docs`, every document being viewed (Markdown files and
  folder listings) as a `watch` channel of rendered HTML. It watches only
  the folders of viewed documents, non-recursively, and lists the folder's
  Markdown files for the sidebar.
- `src/pdf.rs`: `--pdf` via a headless Chromium-based browser with a
  throwaway profile.
- `src/frontmatter.rs`: YAML front matter as a GitHub-style table, and
  `title:` (`file_title`, cached by modification time) for
  `server::page_title`, the file list's `titles`, search hits, Recent and
  folder listings. Keep `server::file_title` (the file name) for anything
  that identifies a viewer, so a title edit doesn't change it.
- `src/codeblocks.rs`: code block extras from the info string (`title`,
  `{ranges}`, `showLineNumbers`); splits highlighted code into
  `.mdv-line` spans, closing and reopening spans across line breaks.
- `src/toc.rs`: `[TOC]` / `<!-- TOC [maxN] -->` markers.
- `src/gitdiff.rs`: lines changed since `HEAD`, via `git diff -U0`.
- `src/blame.rs`: `git blame --porcelain` per line for `/__mdv/blame`
  (<kbd>B</kbd> in ui.js shows a block's newest commit in `.mdv-blame`).
  Commit links and the footer's edit link come from
  `references::detect_forge` (GitHub, GitLab, Bitbucket, Gitea/Forgejo);
  GitHub references in the text stay GitHub-only (`detect`).
- `src/tables.rs`: CSV and TSV files as HTML tables (`docs::is_viewable`
  is Markdown or these; `markdown_files` stays Markdown-only for search,
  links and wiki links, `document_files` adds them for the file list and
  sites).
- `src/geo.rs` and `src/stl.rs`: ```` ```geojson ````/```` ```topojson ````
  maps (and GPX, KML, WKT via `src/geoformats.rs`, which turns them into
  GeoJSON) and ```` ```stl ```` models (and OBJ, PLY, OFF, binary STL),
  drawn as SVG at render time (fence renderers listed in `DRAWINGS` in
  render.rs), so they need no script and stay offline. Each is one top-level `<figure>` for live updates. STL figures
  carry rounded vertices in `data-mdv-mesh` and ui.js turns them by
  redrawing with the same projection and shading as `stl::faces`; the page
  draws from those same rounded vertices, so the two match exactly (a
  browser test checks). Keep the maths in step.
- `src/embeds.rs`: video and audio linked as images become players
  (`media`, any page); model, map, molecule and calendar files linked as
  images (`![](part.stl)`) are drawn in place of a paragraph holding only
  the image.
  Needs the document's folder: render with `Renderer::render_in` (or
  `render_doc`, which takes it from the link context); `render_body` has
  no folder and leaves them as images.
- `src/modelformats.rs`: glTF/GLB and 3MF (with a small zip reader) to
  triangles for stl.rs. `src/molecules.rs`: molfile/XYZ/PDB; flat molfiles
  as 2D structures, the rest as balls and sticks that ui.js turns
  (`drawMolecule`, same maths as `scene`; a browser test checks they
  match). `src/calendar.rs`: iCalendar agendas. `src/asciimath.rs`:
  AsciiMath to TeX, emitted as a display-math `<pre>` for math-init.js.
- `src/diagrams.rs`: ```` ```bob ```` (svgbob), ```` ```pikchr ````,
  ```` ```qr ```` and the program-drawn ```` ```dot ````/```` ```plantuml ````/
  ```` ```d2 ```` blocks (run with a time limit in a temp folder, results
  cached by content, SVG cleaned by `clean_svg`; tests point
  `MARKDOWN_VIEWER_DIAGRAM_PATH` at stand-in programs). Also the shared
  `figure`/`invalid` markup (`<figure class="mdv-diagram mdv-KIND">`).
  `src/wavedrom.rs` (timing diagrams, drawn here) and `src/chess.rs` (FEN,
  and PGN played out with a small SAN move checker) use them.
- `src/libraries.rs` and `assets/libraries-init.js`: ```` ```vega-lite ````,
  ```` ```abc ```` and ```` ```smiles ```` blocks, drawn in the page by
  bundled libraries (`assets/libs/*.js.gz`), loaded like Mermaid: inlined in
  standalone pages, `/__mdv/lib/ID.js` when served, `_mdv/ID.js` in sites.
  Vega's bundle includes vega-interpreter, so expressions run without
  `eval` under the page's CSP.
- `src/diffview.rs`: `--diff REV`. The old text comes from `git show
  REV:./name`; both versions are rendered without source positions and
  split into top-level blocks, which are compared (LCS). Changed text
  blocks are compared token by token, keeping only the new version's tags
  (removed tags are dropped, their text kept in `<del class="mdv-del">`), so
  the markup stays balanced; other blocks are shown whole in
  `.mdv-diff-del`/`.mdv-diff-ins`. Served, it's a virtual document that
  `follow_diff` in main.rs recomputes when the file changes.
- `src/abbr.rs`: `*[ABBR]: meaning` definitions, blanked before rendering
  (keeping line numbers) and wrapped in `<abbr>` afterwards, outside code.
- `src/tags.rs`: `#tags` (Obsidian mode, as chips in rendered HTML) and
  front matter `tags:` (chips in frontmatter.rs's table, always), and the
  folder's tag index for `/__mdv/tags` (the Tags tab in ui.js; chips carry
  `data-mdv-tag`, lowercased).
- Served pages stream (`doc_page` in server.rs): `Renderer::page_start`
  (the head and a "Rendering…" note) is sent at once, then
  `page_finish` (the article, footer and scripts, sharing the nonce) once
  `Docs::subscribe` has rendered it, off the async workers. Never block
  before sending the start: `Docs::is_known` only tries the lock.
- `src/pagemeta.rs`: the page footer (last git change, author, "Edit on
  GitHub"), put after the article by `wrap_page` from
  `PageOptions::page_meta` (`with_meta_for`; served pages cache it 30 s).
  It's outside `.markdown-body`, so live updates don't touch it.
- `src/references.rs`: GitHub references (`#123`, `@user`, commits),
  linked in rendered HTML outside links, code and math. The repository
  comes from the git remote (`RenderOptions::github`).
- `src/lint.rs`: `--lint` rules (`RULES`), run on HTML rendered with source
  positions; shares `check()` in main.rs with `--check-links`.
- `src/desktop.rs`: `--install-desktop` (freedesktop entry and icon in
  `$XDG_DATA_HOME`). `packaging/linux/markdown-viewer.desktop` is the
  packaged copy; a test keeps it equal to `desktop::entry`.
- `src/recent.rs`: recently opened files (`Prefs::recent`, recorded on
  launch) and the Recent page, a virtual document served from the home
  folder: Markdown with one raw HTML block of rows (`.mdv-recent-item`),
  re-rendered every 2 s by `follow_recent` in main.rs. `recent::shown`
  feeds both it and `/__mdv/recent` (the sidebar's Recent tab). Pages can
  only remove items (`POST /__mdv/recent/remove`) or open one that is in
  the list (`POST /__mdv/recent/open` runs markdown-viewer for it), both
  with the `X-MDV` header.
- Sortable tables live in `ui.js`; like callout folds, `live.js` asks it to
  restore the file's row order before an update (`mdvSort.save`) and
  re-sorts after, so source positions stay right.
- `src/remote.rs`: web addresses: GitHub/GitLab page and repository
  addresses to raw files (`Remote::new`), fetching with `curl`, and
  `absolutize` (relative links against the page, images against the raw
  file). In main.rs a `Source::Url` is a virtual document served from an
  empty temp folder (`web_root`), re-fetched every 10 s (`follow_url`).
- `src/source.rs`: the source view (`v`): Markdown highlighted with
  syntect's `hl-` classes (the theme's code colours) and split into
  `.mdv-line` spans with `codeblocks::split_lines`; served at
  `/__mdv/source-html?doc=` for Markdown files inside the root, and for
  the virtual page at `/` (stdin, clipboard, web address) from the text
  `Docs::set_source` keeps (`doc_source` in server.rs, also used for
  copying). Pages get `data-source` when either applies. The page asks
  for `?plain=1` first (instant) and then the highlighted version
  (`source::render`, cached by content; the `source_highlighting` setting
  turns it off). Lines come in `.mdv-chunk`s of 200 with
  `content-visibility: auto`, so only visible ones are laid out; keep line
  numbers on `data-line`, not CSS counters, which chunks would cut off. ui.js
  shows it in a second `.markdown-body` (`.mdv-source-view`) after the
  article, switched by `<html data-mdv-view="source">`.
- `src/newfile.rs`: new files from the Files sidebar (`POST /__mdv/new`,
  with `X-MDV`): `plan` checks the name (inside the root, even through
  symlinked folders; no `..` or hidden parts; Markdown only, `.md` added),
  `create` never replaces a file (`create_new`). ui.js offers the
  "New file" row (`newFilePath`) after the filter's matches and carries a
  note to the new page in `sessionStorage` (`mdv-toast`). Enter creates
  only after the + button (`naming`); otherwise it opens a match, so a
  quick Enter after a search never makes a file.
- `src/tasks.rs`: ticking task boxes (`POST /__mdv/task`): changes the
  `[ ]` at the item's source position, only if it is still a task item in
  the state the page showed.
- `src/site.rs`: `-o DIR` for a folder. Pages are standalone pages with
  `PageOptions::site_root` set: libraries load from `_mdv/` at the site
  root, and `ui.js` gets a Files sidebar from `_mdv/files.js`. Links are
  rewritten (`.md` → `.html`, folders → `index.html`) and linked files
  copied. Pages must keep working from `file://` (a browser test checks).
- `src/links.rs`: `--check-links` (local files, anchors, wiki links;
  web links through `curl` with `--online`) and the `/__mdv/check` endpoint.
- `src/obsidian.rs`: resolving `[[wiki links]]` and `![[embeds]]` (by name
  anywhere in the vault, closest first). Obsidian mode turns on inside a
  vault; the served root then becomes the vault so linked notes open.
- `src/platform.rs`: everything OS-specific: `Canonical::canonical()`
  (use it instead of `canonicalize()`: Windows' `\\?\` paths break
  comparisons and URLs), `file_url`, `home()` (`HOME`, else
  `USERPROFILE`), `detach` for launched programs, `find_program` (finds
  `.cmd` editors on Windows; Rust's std quotes their arguments safely), and
  Windows browser lookup (registry and install folders).
- `src/editor.rs`: opening a file at a line in the user's editor
  (click-to-source). Commands run without a shell.
- `src/instances.rs`: registry of running viewers (next to the state file),
  so a second launch for the same target reuses the first
  (`/__mdv/whoami`, then `POST /__mdv/claim`: a viewer in its grace period
  after its window closed stays up 15 s for the new page, or answers 409 if
  it's already stopping; see `Lifecycle` in server.rs), and `browser::focus`
  brings its window forward. A registration is only removed by the process
  that wrote it.
  `--goto` finds a viewer serving the file or a folder containing it and
  posts to `/__mdv/goto`; the server broadcasts a `goto` event to pages.
- `editors/`: Zed tasks and key binding, and a dependency-free VS Code
  extension (tested with a stand-in `vscode` module:
  `node editors/vscode/test/extension.test.js`, also run in CI).
- `src/native.rs`: native mode (`Mode::Native`), the default open mode
  when nothing chooses one and `native_unavailable` (main.rs) finds no
  reason against it (quietly the browser's app window otherwise). Built where
  `cfg(mdv_native)` is set (build.rs: macOS and Windows always, Linux with
  the `native` feature, which needs WebKitGTK; wry, tao, muda and rfd are
  per-target dependencies in Cargo.toml). tao's event loop owns the main
  thread, so `serve` in main.rs runs `run_server` on a scoped thread and
  gives it a `WindowOpener` (`NativeApp::windows`). Windows are keyed by
  the file they opened on; places (content position, as `with_position`
  sets it) go in `Prefs::windows` (pages can't change them). Later
  launches, Open…, Open Recent and dropped files use `POST /__mdv/window`
  (404 in browser mode): `instances::find_native` finds a native viewer
  whose root holds the file (`Entry::native_root`); files outside it start
  another viewer. Menus mostly call the page's shortcuts (`window.mdvKey`
  in ui.js, so keep `runKey` the one place a shortcut's action lives);
  pages talk back with `window.ipc.postMessage` ("close"). Export runs the
  binary with `-o`/`--pdf`. The server stopping ends the app
  (`Windows::finished`); quitting calls `request_stop` first. Windows'
  menu shortcuts go through a message hook (`TranslateAcceleratorW`).
  `MARKDOWN_VIEWER_NATIVE_TEST` makes windows invisible (on macOS: on
  screen but transparent, since WebKit suspends pages it thinks are
  hidden) and pages post a report (`mdv-native-report` on stderr), which
  `native_windows_show_pages_in_the_system_web_engine` checks in the real
  engine (CI: macOS, Windows, and Linux under Xvfb); a deck with a
  `transition:` is also presented and moved on a slide, reporting its
  animations (`slides`). Check menus, dialogs
  and dropping by hand (`--native --watch`).
  Also here: Keep on Top (`WindowPlace::on_top`); sessions (windows open on
  quit, per root, in `Prefs::sessions`, reopened after the first window);
  macOS tabs (`tabbing_identifier`, `native_tabs` adds new windows with
  `addTabbedWindow:`); the Dock menu (`applicationDockMenu:` added to tao's
  delegate class, answered with muda's NSMenu); window icons
  (`assets/icon-64.png`). Find in the page is ui.js's (`window.mdvFind`,
  the CSS Custom Highlight API), since the engines don't expose theirs.
  `print_pdf` is `--pdf` without Chrome (pdf.rs serves the page from
  127.0.0.1, as WebKit won't load `file://` in a hidden window): its own
  `run_return` loop and a window created once the loop runs; macOS
  captures page-sized slices with `createPDF` (WebKit's print operation
  never finishes) and joins them with PDFKit, Windows uses WebView2's
  `PrintToPdf`, Linux WebKitGTK's print operation. Time limits keep a
  stuck page from hanging it; `MARKDOWN_VIEWER_PDF_ENGINE=native` forces it.
- `src/tray.rs`: `--tray`, a tray-icon menu of the running viewers
  (`instances::running`, rechecked every 3 s off the event loop): Show
  (`send_window`, else the browser) and Stop (`POST /__mdv/stop` with
  `X-MDV`, which calls `request_stop`).
- `src/autostart.rs`: `--install-tray`/`--uninstall-tray`, starting
  `--tray` at login (LaunchAgent loaded with `launchctl`, the `Run` key, an
  XDG autostart entry), with `platform::stable_exe` (Homebrew's stable
  link, not the Cellar). `MARKDOWN_VIEWER_AUTOSTART` puts the entry in a
  test place and starts nothing. The tray holds `tray.lock` (next to the
  state file) so only one runs, and on Windows drops the console it was
  started with unless a terminal shares it.
- `src/debug.rs`: `--debug` / `MARKDOWN_VIEWER_DEBUG` (`init` sets the
  variable so programs we start log too). `mdv_debug!(AREA, …)` formats
  only when it's on; lines go to stderr as `[mdv +SECS] AREA message`.
  main.rs prints the configuration (`debug_configuration`, then `Settings`
  with `{:#?}`: keep its fields `Debug`, and big ones short, like
  `CssText`). server.rs logs every request (`log_request`) and pages
  joining and leaving (`ClientGuard`); pages rendered while it's on carry
  `data-debug` on live.js, which posts events to `POST /__mdv/log` (with
  `X-MDV`). Log new events where they happen, with an existing area.
- `-q` (`platform::silence`, first thing in `main`): stdout (unless
  `-o -`) and stderr go to the null device (`dup2`, `SetStdHandle`), so
  libraries and child programs are silent too. Not in background viewers,
  whose stdout is the launcher's pipe.
- `--goto` tries `send_window` first (native viewers: the file's own
  window, `NativeApp` scrolls an open one with an `mdv:goto` event and
  leaves focus alone), then `send_goto` (browser pages).
- `src/explorer.rs` (Windows): `--install-explorer`, a ProgID and an
  Applications entry under `HKCU\Software\Classes` and `OpenWithProgids`
  for each extension. `MARKDOWN_VIEWER_REGISTRY_ROOT` moves it (tests).
- `src/browser.rs`: opens the page as an app window (`--app=` for Chromium),
  a new window (`--new-window` for Chromium/Firefox, AppleScript for Safari)
  or a tab, falling back in that order. Finds the default browser via
  LaunchServices (macOS) or `xdg-settings` (Linux). Chrome ignores
  `--window-size` when already running, so window size isn't configurable.
- `src/render.rs`: `Renderer` (comrak with GFM and math options, syntect
  highlighting via CSS classes), the ```` ```mermaid ```` fence plugin, and
  the page template (`PageOptions`), including the CSP. `RenderOptions`:
  `sourcepos` (served pages only: `data-sourcepos` drives click-to-source,
  reading positions and `#mdv-line-N` links), `obsidian`, `front_matter`.
- `src/server.rs`: axum server: pages for any Markdown file or folder under
  the root (folders redirect to a trailing slash, then show their README or
  a listing), `/__mdv/events?doc=` live-update stream per document
  (Server-Sent Events), `POST /__mdv/prefs` (needs an `X-MDV` header),
  `/__mdv/files`, `/__mdv/{mermaid,katex}.js`, `/__mdv/katex.css`, and
  static files. Static files are served with `Content-Security-Policy:
  sandbox` (except PDFs) so a folder's HTML or SVG can't call the
  endpoints, and pages forbid `<base>` (`base-uri 'none'`) because the
  library loaders resolve relative addresses; keep both.
- Settings dialog (`/__mdv/settings`): `config::update_file` edits one key
  with `toml_edit` (keeping comments) and writes only if the file still
  parses and `ServeOptions::reconfigure` (built in main.rs: the new file
  merged with the run's command-line options, as at startup) succeeds.
  The result goes into `Live` (page template, custom CSS, editor) and, if
  the render options changed, `Docs::set_renderer`, which re-renders open
  pages. Page-level changes answer `reload: true`. New settings need a
  field in `Config`, `Settings`, `overridden_settings` and the dialog's
  `SETTINGS` list in ui.js.
- Shutdown: on Ctrl-C, `main.rs` calls `ServerHandle::announce_shutdown`,
  the event stream sends a `close` event, and `live.js` closes the window if
  the page was rendered with `close_on_exit` (only for windows we opened),
  otherwise it shows a banner. The server waits 300 ms for this before
  exiting. Never kill the browser process: it may hold the user's other
  windows.
- `src/finder.rs` (macOS only): `--install-finder` builds
  `~/Applications/Markdown Viewer.app` with `osacompile` (an AppleScript
  droplet that runs `markdown-viewer --watch --exit-when-closed <file>` in
  the background), then swaps in our icon, sets Markdown document types with
  `plutil`, re-signs ad hoc and registers it with `lsregister`. It also
  writes a Quick Action workflow to `~/Library/Services` that calls
  `open -a "Markdown Viewer"`. The app's icon source is
  `assets/macos/AppIcon.svg`; `AppIcon.icns` is generated from it (render at
  1024px, then `sips` and `iconutil`).
- Stopping when the window closes (`exit_policy` in main.rs): the server
  counts connected pages (`ServerHandle::abandoned`) and exits 5 s after
  the last one leaves. On by default when we opened the page; off with
  `--no-open`, `--keep-running` or `exit_when_closed = false`.
  `--exit-when-closed` forces it (even with `--no-open`) and also gives up
  after 60 s if no page ever connects.
- `assets/`: GitHub CSS, `ui.js` and `ui.css` (the viewer UI), `live.js`,
  `mermaid-init.js`, `mermaid.min.js.gz`, `math-init.js`, `katex/` (KaTeX
  JS, CSS and woff2 fonts) and `octicons/` (GitHub icons, MIT), embedded with
  `include_str!`/`include_bytes!`. Everything ships inside the binary; there
  are no runtime files.
- `build.rs`: inlines KaTeX's woff2 fonts into its CSS as `data:` URIs, so one
  stylesheet works both inlined and served. Also sets `MDV_*` build
  details (git commit and date, target, profile, rustc; the commit comes
  from `.cargo_vcs_info.json` in crates.io builds).
- `src/about.rs`: `--version` (long form) and the help's About section:
  `build_json()` goes into every UI page (`data-about`; nothing local), and
  `/__mdv/about` adds local details for served pages only. `docs_command`
  drops the long version so the man page doesn't change per commit.
- `assets/credits.json`: the direct Rust dependencies (and a total count)
  for the help's Credits, generated from `cargo metadata` by the
  `generated_files` test. After changing dependencies:
  `UPDATE_GENERATED=1 cargo test --test cli generated_files`.
- Page scripts cooperate through a few globals and events:
  - `window.mdvEnhancers`: `render(root)` functions (Mermaid, math, copy
    buttons). `live.js` runs them all on new content before swapping it in.
    Follow the same pattern for any new client-side rendering.
  - `window.mdvRetheme`: functions to redraw for a new theme (Mermaid).
  - `mdv:updated`: dispatched by `live.js` after an update, with
    `detail.changed`, the first changed block. `ui.js` rebuilds the contents
    and word count, refreshes git marks, and scrolls to the change.
  - `mdv:goto`: `live.js` received a `--goto` for this page.
- Live updates are block patches, computed on the server
  (`src/livepatch.rs`): each rendered version (`Rendered`) has a
  fingerprint `id` and a `Patch` from the version before (blocks matched
  from both ends; the blocks after the change may all have moved by the
  same number of lines, `shift`). Pages carry the version they show
  (`data-version` on live.js) and send it when connecting (`?have=`, or
  `Last-Event-ID` on reconnect): the server sends nothing if it's current,
  a `patch` event if the page has the version the patch starts from, else
  the whole page (`update`). live.js applies patches in order; one that
  doesn't fit (other version, block count differs) makes it reconnect
  without a version and take the whole page. This needs page blocks to map
  1:1 to the server's top-level elements, so enhancers must replace a
  top-level element with exactly one element.
- Speed: render.rs parses with comrak, highlights the uncached code blocks
  on several threads into `RenderCache` (`CachedHighlighter::prepare`),
  then writes the HTML, which finds them done. ui.js builds the word count,
  contents and copy buttons just after the first paint. Init scripts
  start after the first paint (`afterPaint`), draw
  remembered and on-screen blocks first, and keep drawings in
  `localStorage` (`mdv-draw:` keys, by content, version and theme).
  render.rs caches highlighted code and drawings by content
  (`RenderCache`), main.rs renders the first page while the browser opens
  (and starts serving, or the background viewer, before any standalone
  render: only `-o`, `--pdf` and `--no-open` need that), docs.rs skips
  re-rendering a file whose text and renderer are unchanged (`inputs`),
  and served pages link `/__mdv/page.css`, `/__mdv/ui.css` and
  `/__mdv/ui.js` (versioned, kept by the browser) instead of inlining them.
  live.js prepares content in `<template>`s so media isn't fetched twice.
  The init scripts put remembered drawings in synchronously
  (`drawRemembered`, before the first paint); math-init.js keeps one
  `mdv-math:` entry per page (its formulas only), and pages with math link
  katex.css before the article so remembered math is styled at once. Don't preload the libraries:
  a preload made the first Mermaid drawing about 50 ms slower, and holds
  the page's load event. `embeds::sizes` gives local images their
  `width`/`height` from the file header, and on served pages (`sourcepos`)
  `loading="lazy"` (not in exports or PDFs, which print every image).
  ui.js marks pages of 150+ blocks `data-mdv-long`, and ui.css gives
  their blocks (not paragraphs, which cost more than they save in their
  thousands, nor headings, whose link icons would be clipped)
  `content-visibility: auto`; measure big prose and code pages in Chrome
  before widening it. docs.rs debounces
  file events by only 20 ms.
- `window.mdvInitial`: promises for the page's own first render;
  `live.js` waits for them before comparing, and never jumps on the first
  sync after connecting.
- Callout folding is reader state: `ui.js` records the rendered fold in
  `data-mdv-fold-orig`, and `live.js` ignores and then restores it around
  updates.
- Library checks must test for the library's functions (e.g.
  `typeof window.mermaid.initialize`), never just `window.mermaid`: an
  element with that id also appears as a global.
- `ui.js` loads before the enhancer scripts, so a remembered theme is set
  before diagrams are drawn. Its elements live outside `.markdown-body` (live
  updates replace that) and carry the `mdv-ui` class (hidden when printing).
- `tests/cli.rs`: end-to-end tests against the built binary, including an
  insta snapshot of `tests/fixtures/gfm.md` and a check that every feature in
  `examples/example.md` still renders.
- `examples/`: try-it-yourself files, each with a render test in
  `tests/cli.rs`:
  - `example.md`: the feature tour (GFM, alerts, raw HTML, math, all
    Mermaid diagram types, code block extras, `[TOC]`, GitHub references).
    It links to the others.
  - `slides.md`: a deck for presentation mode.
  - `vault/`: an Obsidian vault (`.obsidian/app.json` marks it) with wiki
    links, embeds, callouts, highlights and comments.
  - `cities.csv` (tables), `other.md` (linked pages), `custom.css`
    (`--css`).
- `docs/screenshot.md` and `docs/screenshots.sh`: the README screenshots.
  Run `cargo build && docs/screenshots.sh` after visible UI changes and
  check the images before committing them.
- `docs/platform-shot.sh` and `docs/platform-shot.ps1`: native-window
  screenshots (`docs/platform-<os>-{light,dark}.png`), run on CI by the
  manual `platform-shots.yml` workflow. They start the viewer with
  `MARKDOWN_VIEWER_NATIVE_TEST=shot` (visible windows, in front) and an
  isolated state file that sets the theme and the window's place, wait for
  the page's `mdv-native-report`, and capture the window by the handle in
  `mdv-native-window` (macOS, Windows) or its title (Linux). The title bar
  takes the page's theme (ui.js posts `theme:NAME`), so no system setting
  changes. `docs/compare-shots.py` (standard library only) puts how much
  each shot changed from the committed one in the workflow's summary.
- `docs/demo.sh`: the README demo GIFs (`docs/demo-{light,dark}.gif`), an
  editor and the viewer side by side. `tests/demo.rs` (an ignored test)
  records the frames: it types `docs/demo/typed.md` into a copy of
  `docs/demo/notes.md` on the stage `docs/demo/desktop.html`, saving at
  each `<!-- save -->`; ffmpeg makes the GIFs. Needs Chrome and ffmpeg.
- `site/`: the GitHub Pages landing page (plain HTML and CSS, no build).
  `.github/workflows/pages.yml` copies in the README's screenshots and
  GIFs from `docs/` and deploys it on pushes to `main`. Keep its features
  and install instructions in step with the README.
- `packaging/package.sh`: packages a release build (tarball with
  completions and man page; `.deb` and `.rpm` on Linux), used by both the
  release workflow and CI. `package.sh TARGET native` packages the Linux
  build with `--features native` (built into `target/native`) as
  `markdown-viewer-native` (cargo-deb and cargo-generate-rpm variants).
  Releases have 32 files.
- `packaging/homebrew/formula.sh`: generates the Homebrew formula for a release.
- `packaging/package.ps1`: the Windows counterpart of `package.sh` (a zip).
- `packaging/scoop/manifest.sh`: generates the Scoop manifest for
  `mdellavo/scoop-bucket`.
- `packaging/aur/pkgbuild.sh`: generates the AUR package
  (`markdown-viewer-bin`: PKGBUILD and .SRCINFO) from a release's
  archives; `packaging/aur/test.sh` builds and installs it in an
  `archlinux` container (CI does this for the latest release).
- `.github/workflows/`: `ci.yml` (fmt, clippy, tests on macOS, Linux and
  Windows, release builds, the AUR package) and `release.yml` (binaries,
  GitHub release, Homebrew tap, crates.io, AUR, Scoop). Steps run in bash,
  Git Bash on Windows.
- Windows: check locally with
  `cargo clippy --target x86_64-pc-windows-msvc --all-targets -- -D warnings`;
  behaviour is only tested in CI. Test helpers `fake_editor` and `file_url`
  (tests/common) keep tests cross-platform.

## Command-line conventions

- Exit status: 0 success, `EXIT_PROBLEMS` (1) when `--lint` or
  `--check-links` found something, `EXIT_ERROR` (2) for errors. A broken
  pipe on stdout exits quietly (141 on Unix); keep errors that wrap an
  `io::Error` with `?`/`context` so `is_broken_pipe` can find it.
- stdout is for results (pages, reports, addresses); messages and
  summaries go to stderr.
- Reports print paths as given on the command line (`check` in main.rs),
  never relative to the file's own folder.
- Piped standard input with no FILE is the document (`stdin_has_data`:
  a FIFO or a non-empty file; never a terminal or `/dev/null`). The
  `mdv()` test helper gives the binary `/dev/null` so tests don't depend
  on how cargo was started; pipe it in explicitly to test reading it.
- `stop_requested` (Ctrl-C, or SIGTERM on Unix) shuts the server down in
  order: pages are told, then registrations are dropped.

## Commands

```sh
cargo build
cargo fmt --check                # CI runs it; `cargo fmt` to fix
cargo clippy --all-targets --locked -- -D warnings
cargo test --locked              # unit, end-to-end and browser tests
node editors/vscode/test/extension.test.js   # VS Code extension
cargo insta review               # after an intended rendering change
cargo run -- --watch tests/fixtures/gfm.md
```

These are what CI runs (`.github/workflows/ci.yml`), on macOS, Linux and
Windows. Linux native windows are checked separately with
`--features native` under `xvfb-run`. Tests that open native windows need
a desktop session; outside one they may time out.

## Rules

- Keep it offline: no CDN links or network fetches in generated pages.
- The only scripts in pages are `ui.js` (not in `-o`/`--pdf` exports),
  `live.js` (watch mode), Mermaid, KaTeX and the libraries in libraries.rs
  (each an init script plus the library, only on pages that need them). Any script must carry the per-page
  CSP nonce. Standalone pages inline the libraries; served pages fetch them
  from `/__mdv/`.
- Watch folders, not files, because editors often save by renaming a temp
  file over the original. Keep it that way.
- `server::resolve` must never serve a path outside the root; extend its
  test when touching it. The file list must not follow symlinked folders.
- End-to-end and browser tests must use the `mdv()` helper (tests/common),
  so they never read or write the user's settings and preferences.
- Browser tests (`tests/browser.rs`) cover the viewer UI; add one for any new
  interaction. They skip without Chrome, except in CI
  (`MARKDOWN_VIEWER_BROWSER_TESTS=required`).
- After changing options or dependencies, regenerate completions, the man
  page and the credits:
  `UPDATE_GENERATED=1 cargo test --test cli generated_files`.
- If `cargo build` stops picking up source changes ("Fresh" after edits),
  run `cargo clean -p markdown-viewer-rs`.
- Run fmt, clippy and tests before finishing a change.
- Keep `README.md` up to date in the same change: every user-visible
  feature, option or behaviour change must be reflected in its **Features**
  list and, where relevant, Usage, the options table, Building or Security.
  Remove anything that's no longer true.
- Add user-visible changes to `RELEASE_NOTES.md` under `[Unreleased]`.
- For a notable change, add a bullet to `CHANGELOG.md` under today's date
  (`## YYYY-MM-DD`, UTC, newest first; add the heading if it's missing): a
  plain past-tense sentence ("Added…", "Fixed…"), with no trailing period.
- Never commit secrets: release credentials (deploy keys, the crates.io
  and AUR keys) live only in GitHub Actions secrets.
- Show every new rendering feature or file type in `examples/`, and
  extend that example's render test: add it to `example.md`, or to the
  example it belongs with (`slides.md` for presentation, `vault/` for
  Obsidian). If none fits, add a new example, link it from `example.md`
  and the README, and give it a test. Change or remove examples when a
  feature changes.

## Updating Mermaid

```sh
v=X.Y.Z
curl -sSL https://registry.npmjs.org/mermaid/-/mermaid-$v.tgz | tar xz -C /tmp
gzip -9 -n -c /tmp/package/dist/mermaid.min.js > assets/mermaid.min.js.gz
cp /tmp/package/LICENSE assets/LICENSE-mermaid
echo $v > assets/MERMAID_VERSION
cargo test   # includes a check that the bundle is safe to inline
```

Check the tarball against the `integrity` hash from
`https://registry.npmjs.org/mermaid/$v` before using it.

## Updating Vega-Lite, abcjs and SmilesDrawer

```sh
# Check each tarball against `integrity` from https://registry.npmjs.org/NAME/VERSION.
for p in vega@X vega-lite@Y vega-interpreter@Z abcjs@A smiles-drawer@B; do
  curl -sSL https://registry.npmjs.org/${p%@*}/-/${p%@*}-${p#*@}.tgz | (mkdir -p /tmp/${p%@*} && tar xz -C /tmp/${p%@*})
done
# vega-interpreter is an ES module; wrap it to use the vega global.
{ echo '(function () {'
  sed -e "s/^import { \(.*\) } from 'vega-util';/const { \1 } = vega;/" \
      -e "s/^export { expression as expressionInterpreter };/window.vegaInterpreter = { expressionInterpreter: expression };/" \
      /tmp/vega-interpreter/package/build/vega-interpreter.js
  echo '})();'; } > /tmp/interp.js
cat /tmp/vega/package/build/vega.min.js <(printf '\n;\n') /tmp/vega-lite/package/build/vega-lite.min.js \
    <(printf '\n;\n') /tmp/interp.js | gzip -9 -n > assets/libs/vega.js.gz
gzip -9 -n -c /tmp/abcjs/package/dist/abcjs-basic-min.js > assets/libs/abcjs.js.gz
gzip -9 -n -c /tmp/smiles-drawer/package/dist/smiles-drawer.min.js > assets/libs/smiles-drawer.js.gz
# Copy each LICENSE to assets/libs/LICENSE-NAME, set `version` in src/libraries.rs.
cargo test   # checks the bundles are safe to inline
cargo test --test browser library_diagrams
```

## Updating KaTeX

```sh
v=X.Y.Z
curl -sSL https://registry.npmjs.org/katex/-/katex-$v.tgz | tar xz -C /tmp
cp /tmp/package/dist/katex.min.js /tmp/package/dist/katex.min.css assets/katex/
rm assets/katex/fonts/*.woff2 && cp /tmp/package/dist/fonts/*.woff2 assets/katex/fonts/
cp /tmp/package/LICENSE assets/LICENSE-katex
echo $v > assets/katex/VERSION
cargo test   # build.rs fails if a font isn't inlined; tests check inline safety
```

Check the tarball against the `integrity` hash from
`https://registry.npmjs.org/katex/$v` before using it.

## Releasing

1. Move `[Unreleased]` entries in `RELEASE_NOTES.md` to a new version section.
2. Bump `version` in `Cargo.toml`, run `cargo build` to update `Cargo.lock`.
3. Refresh the README images: `cargo build && docs/screenshots.sh &&
   docs/demo.sh`, and look at them before committing.
4. Commit, then `git tag vX.Y.Z && git push --tags`.

The release workflow fails if the tag doesn't match `Cargo.toml`. It then:

- builds binaries, `.deb` and `.rpm` packages (`packaging/package.sh`) and
  publishes the GitHub release;
- updates the Homebrew tap using the `HOMEBREW_TAP_DEPLOY_KEY` secret (the
  private half of a deploy key with write access to `mdellavo/homebrew-tap`
  only);
- publishes the crate to crates.io as `markdown-viewer-rs` if the
  `CARGO_REGISTRY_TOKEN` secret is set;
- installs the release with Scoop on a Windows runner, then updates
  `bucket/markdown-viewer.json` in `mdellavo/scoop-bucket` if the
  `SCOOP_BUCKET_DEPLOY_KEY` secret is set (a deploy key with write access
  to that repository only);
- tests the AUR package on Arch and pushes it to
  `aur.archlinux.org/markdown-viewer-bin.git` if the `AUR_SSH_PRIVATE_KEY`
  secret is set (a key on the maintaining AUR account). The optional
  `AUR_MAINTAINER` repository variable adds a Maintainer line.

Each step warns and skips if its secret is missing. To update the tap by
hand:

```sh
gh release download vX.Y.Z --pattern '*.sha256' --dir /tmp/dist
packaging/homebrew/formula.sh X.Y.Z /tmp/dist > ../homebrew-tap/Formula/markdown-viewer.rb
# commit and push in homebrew-tap, then check:
brew update && brew upgrade markdown-viewer && brew audit --strict markdown-viewer
```
