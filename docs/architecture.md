# Architecture

How markdown-viewer is put together. For the user guide, see the
[README](../README.md).

markdown-viewer is a single Rust binary. Everything a page needs is compiled
into it: GitHub's stylesheet, the viewer's scripts, Mermaid, KaTeX and its
fonts, Vega-Lite, abcjs, SmilesDrawer, and the icons. It never fetches anything from the internet unless
you ask it to (web addresses, `--check-links --online`); only images and
media that a document itself links to are loaded from the web.

```mermaid
flowchart LR
    cli["Command line<br/>and settings file"] --> sources
    sources["Sources<br/>file · folder · stdin<br/>clipboard · web address"] --> renderer
    renderer["Renderer<br/>Markdown → HTML"] --> page["Page template"]
    page --> standalone["Standalone HTML<br/>-o, --pdf"]
    page --> site["Static site<br/>folder -o DIR"]
    page --> server["Local server<br/>live updates"]
    server <--> browser["Browser window<br/>viewer UI"]
    watcher["File watcher"] --> server
```

**Rendering.** Markdown becomes an HTML fragment in Rust: comrak parses
it, code is highlighted, most diagrams are drawn as SVG, and a series of
small passes adds GitHub's markup and the extras. See
[Rendering](#rendering) below.

**The page.** One template produces every page. It carries all the themes
at once (switched by an attribute on `<html>`), the print layout, any custom
CSS, and a strict Content Security Policy: only the page's own scripts, each
with a nonce, can run. On top sits the viewer UI (`ui.js`): toolbar, contents
and files sidebar, settings, help, source view, presentation mode and
keyboard shortcuts.

**Outputs.** The same rendered page goes to one of four places:

- a self-contained HTML file, with the libraries inlined (`-o`);
- a PDF, printed by a headless Chrome-family browser, or the system's web
  engine without one (`--pdf`);
- a static site, one page per file with links rewritten (`-o` for a
  folder);
- a local web server, which is how pages are normally viewed.

**Live viewing.** The server ([axum](https://github.com/tokio-rs/axum))
listens only on `127.0.0.1`. It watches the folders of the documents being
viewed and re-renders a file when it changes. Pages stay connected through
Server-Sent Events. An update sends the page's blocks, and `live.js` swaps
in only the ones that changed, so scroll position, folds and sorting
survive and long files stay fast. The same connection lets the server know
when the window has closed.

**Lifetime.** Opening a file without `--watch` starts the server as a
background process and returns at once. The server stops a few seconds after
its last window closes. `--watch` runs it in the foreground instead, until
its window closes or you press Ctrl-C (`--keep-running` waits for Ctrl-C
only). A small registry of running viewers, kept next to the state file,
lets a second launch for the same file bring the existing window forward,
and lets `--goto` from an editor find it.

**Talking back.** A few actions go from the page to the server: ticking a
task box, opening the editor at a line, creating a new file, saving preferences and settings,
and checking links. Those that change anything need a header only the
viewer's own scripts send, so other web pages can't trigger them. The
server never serves files outside its root: the document's folder (or its
Obsidian vault), the folder you gave it, or your home folder for the Recent
page.

**Settings and state.** The settings file (TOML) holds your defaults, and
the settings dialog edits it in place, keeping your comments. Viewer
preferences (theme, sidebar, text size, git marks, word count, reading
positions, recent files)
live in a separate JSON state file.

**Platforms.** OS-specific code is kept in a few modules: finding and opening
the browser (as an app window where it can), opening editors, file paths and
detaching background processes, for macOS, Linux and Windows. The Finder
app and the Linux desktop entry are thin launchers for the same command.

## Rendering

Every page, whichever way it's viewed or exported, goes through the same
`Renderer` (`src/render.rs`). It turns Markdown into the HTML fragment that
fills `<article class="markdown-body">`; the page template then wraps it.

```mermaid
flowchart TD
    md["Markdown"] --> abbr["Abbreviation definitions<br/>taken out"]
    abbr --> comrak["comrak<br/>GitHub Flavored Markdown"]
    comrak -- "code fences" --> fences{"Info string"}
    fences --> hl["syntect<br/>highlighted code"]
    fences --> svg["Drawn as SVG in Rust<br/>maps · models · molecules<br/>Svgbob · Pikchr · WaveDrom · chess · QR"]
    fences --> prog["Drawn by a local program<br/>Graphviz · PlantUML · D2"]
    fences --> lib["Left for the browser<br/>Mermaid · Vega-Lite · ABC · SMILES"]
    hl & svg & prog & lib --> passes["Passes over the HTML"]
    comrak --> passes
    passes --> fragment["HTML fragment"]
    fragment --> template["Page template"]
```

**Parsing.** [comrak](https://github.com/kivikakk/comrak) parses GitHub
Flavored Markdown (tables, task lists, strikethrough, autolinks, footnotes,
alerts) plus math, definition lists, superscript and subscript. Raw HTML
is kept, as on GitHub; the page's Content Security Policy, not the
renderer, stops its scripts. Served pages are rendered with source positions
(`data-sourcepos` on each block), which click-to-source, reading positions,
`--goto` and live updates rely on. Exports leave them out.

**Code fences.** comrak hands each fenced block to a handler chosen by its
info string:

- ordinary code is highlighted by [syntect](https://github.com/trishume/syntect)
  with CSS classes rather than inline colours, so every theme can colour it;
- maps, 3D models, molecules, calendars, Svgbob, Pikchr, WaveDrom, chess
  and QR codes are drawn as SVG right there, so they need no script and
  appear in exports and PDFs;
- Graphviz, PlantUML and D2 blocks run that program when it's installed,
  with a time limit, and the SVG it writes is cleaned before use;
- Mermaid, Vega-Lite, ABC and SMILES blocks stay as marked-up source, for
  the page to draw with its bundled libraries.

A block that can't be drawn shows its source and the reason.

**Passes.** After parsing, a chain of small passes, each a function from
HTML to HTML, brings the markup closer to GitHub's and adds the extras, in
this order:

1. GitHub's markup: alert icons and heading anchors.
2. Code block extras: titles, highlighted lines and line numbers (each line
   becomes its own span).
3. Video and audio linked like images become players; model, map,
   molecule and calendar files linked like images are drawn; local images
   get their size from the file.
4. The table of contents, where `[TOC]` asks for it.
5. Obsidian wiki links, embeds and callouts (in a vault).
6. GitHub references (`#123`, `@user`, commits), when the repository is
   known.
7. Obsidian `#tags` as chips.
8. Abbreviations wrapped in `<abbr>`.
9. The front matter table, put first.

Passes that add links or chips (references, tags, abbreviations) leave
code, existing links and math alone.

**In the browser.** Mermaid, KaTeX (math), Vega-Lite, abcjs and
SmilesDrawer run in the page, and only on pages that use them. Their init
scripts start after the page's text has been drawn, so it shows first, and
they draw what's on screen before the rest. The browser keeps what they
drew, by content and theme, and puts it straight back on the next visit,
before the page first shows. Mermaid diagrams, math and charts therefore
appear at once after the first time.

**Caching.** Rendering is cheap: re-rendering a changed file typically
takes a few milliseconds. Each save parses the whole file again, but
highlighted code and drawings are cached by their content, so only the
blocks an edit touched are highlighted or drawn again. Code blocks that do
need highlighting (all of them, the first time) are highlighted on several
threads at once. A file saved without changes isn't rendered again. When serving, the first page is rendered while the
browser opens.

**Delivery and updates.** A served page streams: the head and a
"Rendering…" note are sent at once, and the article follows when it's
ready. Stylesheets and the viewer's script are shared files the browser
keeps, and long pages lay out only what's near the screen. Each version
of a page has a fingerprint, which the page sends back when it connects
for live updates, so a page that's up to date isn't sent again. When the
file changes, the server compares the new render with the last, block by
block, and sends only the blocks that changed and how many lines the rest
moved. `live.js` has the browser libraries draw anything new before
swapping it in (so nothing flickers), replaces only those blocks, and
moves the line numbers of the ones below.

**Other inputs.** CSV and TSV files skip Markdown and become tables. A
folder without a README gets a generated listing, rendered like any
Markdown. `--diff` renders the old and new versions and compares them block
by block, and word by word inside changed text. The source view highlights
the Markdown itself with the same highlighter.
