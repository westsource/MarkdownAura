**English** · [简体中文](README.zh-CN.md)

# MarkdownAura

**A Markdown reader for Windows, Linux and macOS — read-only by default, editable on request.**

![MarkdownAura: a document open in the preview view, with the explorer, the outline and the status bar](assets/readme-preview.png)

- Three views — preview / split / source — one click apart, with a draggable split
- Diagrams render **locally**: mermaid, graphviz (dot), d2 and PlantUML all ship inside the app — drawing a diagram needs no network, and no telemetry is collected
- Code fences are highlighted (57 languages), every code block carries its language and a copy button, footnotes collect into one section at the end, and math typesets through KaTeX — off by default, one switch away
- Close it and open it again: tabs, scroll positions, folder, window size and every setting come back

---

## Why use it

**It is a reader first, and an editor when you ask.**
The source view opens read-only — no caret, no undo, no save, and no unsaved-changes nagging — and stays that way until you enter the editor with `ctrl E`, or by clicking the `read-only` pill, which then reads `editing`. The mode belongs to one tab and is never restored, so a session always comes back read-only. Saving (`ctrl S`) writes the file back in its own encoding and with its own line endings, and refuses rather than damages anything it cannot round-trip faithfully. The sidebar and the outline fold away on demand (`ctrl B`, `ctrl alt O`), and `F11` takes the whole chrome away, so the vertical space goes to the text.

**All four diagram engines ship inside the app, so drawing a diagram needs no network. The one thing the app does fetch by itself is the update manifest at launch** — a version number and a download URL, and nothing about you (the About sheet says the same).
`mermaid`, `dot` / `graphviz`, `d2` and `plantuml` / `puml` render locally: there is no remote service to call and no engine to install first. When an engine fails, the error lands inside the diagram card with the source line number — it never blanks the page.

**The rendering details are the ones a reader expects.**
Fenced code is highlighted per language (Prism, 57 grammars; a language it does not have stays plain text instead of growing a warning), and every block — fenced or indented, named or bare — carries a caption row with the language and a `copy this code` button. Footnotes become one numbered section at the end with a `↩` back to every citation, and math typesets through KaTeX — `$…$`, `$$…$$` and, in plain text, `\(…\)` (when the content carries a TeX command, a superscript or a braced subscript, so escaped parentheses such as `\(note\)` stay text), chemistry included. Math is the one switch here: it is off by default because turning it on takes `$` away from ordinary text, and a document that talks about prices should keep talking about prices. Chinese and Japanese write emphasis the way they are read — `中文**"加粗"**中文` is bold, where CommonMark refuses it because its rules treat an ideograph exactly like a Latin letter; marktext, Typora and the VS Code preview widen the same shape, and nothing else changes.

**Big files and odd encodings do not get in the way.**
A single file is read up to 8 MiB, and anything past that is marked "truncated" rather than quietly dropped. UTF-8, UTF-8 BOM, UTF-16LE and UTF-16BE are detected and reported in the status bar; a file whose line endings are mixed is refused on save rather than silently normalised.

**Every tab remembers its own state.**
View mode, scroll position, the find query and the hit you were on are kept per tab, so switching back does not re-render.

**Session restore means "it came back", not "it started over".**
The next launch restores the tabs (preview tab included), the folder you had open, window geometry, theme, font size, zoom, reading width and both panel widths. A file that is temporarily missing is struck through, not dropped.

**Chinese text gets real weight.**
Headings and bold use 600 rather than 500: `Microsoft YaHei UI` has only Regular and Bold, so a request for 500 is matched down to Regular and a Chinese heading looks un-bolded.

**One size base for everything.**
Body text, headings, code, tables and the source pane are all relative to "font-size setting × zoom", so changing either moves the whole document together — a heading can never end up smaller than the body it introduces, and the source pane never disagrees with the preview.

**The reading column is a preset, with a rung for a wide screen.**
`narrow` 60ch / `comfortable` 100ch / `wide` 140ch / `full` — one column that every block shares (headings, tables, code and the source pane alike), cycled with `ctrl shift M`, and reported by the status-bar chip as the preset, the pixels it resolved to and its share of the pane. The three measured rungs are in `ch`, the only unit that keeps a line readable whatever the window size. Measured at 3440×1440 with both panels open and the prose at 15px: 60ch = 485px (16% of the content area), 100ch = 809px (27%), 140ch = 1132px (38%), `full` = 100%. `wide` exists because the step from 27% straight to 100% was the one that left an ultrawide looking unused.

**Installing needs no network.**
The installer carries the WebView2 loader. It only fetches the WebView2 Runtime on a machine that does not have it (Windows 11 and Windows 10 with Edge already do).

---

## Features

| Area | What it does |
|---|---|
| Explorer | open a folder; drag its width (180–640px); an **md only** switch (on by default); filter by file name, revealed from the foot row on demand; directories always listed; ignored directories are dot-prefixed names plus `node_modules`, `target`, `dist`; the foot shows `watching N files` |
| Open with | the Windows installer, the Linux deb and the macOS `.app` register the app as a **handler** for Markdown files, so a file manager's *open with* passes the path in; making it the *default* is the reader's choice and no process may make it — Windows protects that setting, so the app offers the *Open with* dialog once after an install, Linux does it from the settings sheet (`xdg-mime`), and macOS reveals the document in Finder for Get Info → *Open with* → *Change All…*; an AppImage has no desktop file until it is integrated with the desktop, and says so instead of failing silently; a second launch (or a Finder open on macOS) hands it to the window that is already open instead of opening another |
| Tabs | a single click in the tree opens a *preview tab* (italic), a double click pins it; `⋯` lists every tab; `ctrl W` or a middle click closes one; a right click offers close / close others / close to the right / close all, copy path, and reveal in explorer |
| Views | preview / split / source; the splitter drags; the split panes scroll in sync, and the position is kept per tab |
| Live reload | the files on screen are the files on disk: a change from another program re-reads the document — the tab you are looking at re-renders, a background tab keeps an amber dot until you switch to it, and a tab whose file is gone is struck through while its last render stays readable |
| Markdown | CommonMark, plus tables, task lists and strikethrough from GFM — not its autolink extension, so a bare `www.…` or an unmarked email stays text while `<https://…>` links; YAML frontmatter is stripped from the body and shown as a row of pills above it; footnotes collect into one section at the end, each with an `↩` back to the citation; fenced code is **highlighted** with Prism (57 languages, and a fence naming a language nothing ships stays plain text, quietly) under a caption row that names the language and copies the block; **math** renders through KaTeX (`$…$`, `$$…$$` and plain-text `\(…\)`, chemistry included) and is a setting, off by default; an image that fails to load keeps its `alt` in a dashed box and says why |
| Editing | `ctrl E` (or the `read-only` pill) puts a caret in the source pane of that tab — the caret's own line tinted, its number brought forward — per tab and never restored; in split view the preview follows what you type; `ctrl S` saves — back in the file's own encoding and line endings, atomically, with its permissions — and the status bar's `unsaved` mark is also the save button; a file that changed on disk, is read-only, has mixed line endings, or is not valid UTF-8 is refused rather than damaged, and a change that arrives while you are typing replaces the buffer with a toast rather than silently; CodeMirror 6 loads on demand |
| Reading trail | every document and folder you open is remembered — 100 entries, 90 days — with the heading you stopped under. Three entry points, all of them already on screen: the mark in the title bar (its menu starts with the three most recent that are not already open, then `all N — open the list`, then settings / help / about), `⋯` (under the tab list), and `ctrl shift P` (the same rows as a flat menu of eight). The sheet groups by last touch, filters, shows `read to §<heading>`, strikes through a path that is gone, and carries **clear history**. A document opens back where you left it — exact at the heading, by the same fraction of the document when that heading is gone |
| Links | a link in a rendered document goes where it points: `http` / `https` / `mailto` opens the browser, another Markdown file becomes a tab of this window, any other local file opens the file manager on its folder with the file selected, and `#id` scrolls the document you are already reading — the footnote refs and their `↩` back-refs work, a hand-written heading slug does not (ids are assigned per render). A relative destination resolves against the folder of the document that carries it, `file:///…` is read as the path it names, and a destination that is not on disk says so instead of opening a failing tab |
| Diagrams | mermaid / dot / d2 / plantuml cards with an engine badge, the first source line as a title and the source line number; the card appears where the fence is and fills in when the engine answers, and one that fails keeps its place, its badge and its anchors — the outline, the viewer's target and split-view sync still find it — losing only its `zoom` button; `zoom` opens the viewer (wheel to zoom, drag to pan, copy SVG, copy source, `esc` to close) |
| Find | `ctrl F`, match case, a hit counter, next / previous |
| Outline | headings (levels 1–4) and diagrams, click to jump, draggable width |
| Reading | body size 12–22px; four reading widths (narrow 60ch / comfortable 100ch / wide 140ch / full) — one column for the prose and the source pane alike; light / dark / follow the system; UI language follows the system (Chinese / English); reduce motion |
| Status bar | the path, the word count, the encoding (with a warn mark when the read was lossy), a `truncated` mark past 8 MiB, what each diagram engine is doing (off / loading / ready / failed — no dot can mean "not installed", all four ship), `rendered in N ms`, the zoom, and the reading-width chip |
| Immersive | `F11` hides every piece of chrome; `esc` or `F11` leaves |
| Help | `F1` — the keyboard map plus a diagram-syntax card for each engine |
| About | version, author, licence, the four diagram engines plus the editor, each with its licence and (where the UI shows one) its size, the data folder (openable from there), the log folder (openable from there — the files in it are the report), a link to the project, and a **check for updates** row. That row also runs by itself at launch: it fetches one small manifest (a version and a download URL) and, when something is newer, the status bar grows a chip that opens this sheet — nothing about you is sent either way |
| Settings (an overlay, not a second window) | theme / language / font size / reading width / math / reduce motion / default app / render-cache size and clear / log level and log directory — every row changes something |
| Data | `%APPDATA%\MarkdownAura\session.json` on Windows, `~/Library/Application Support/MarkdownAura/session.json` on macOS, `~/.config/MarkdownAura/session.json` on Linux, written atomically (a crash cannot lose the previous session); the reading trail keeps its own file beside it (`reading-trail.json`) because session writes are debounced and an append-only list has no business inside them; the render cache is measured in SVG bytes and clears in one click; runtime logs are a 1 MB rolling file in `%LOCALAPPDATA%\MarkdownAura\logs` (`~/Library/Logs/MarkdownAura` on macOS, `$XDG_STATE_HOME/MarkdownAura/logs` on Linux) — `app.log` plus three rotations, 4 MB in total — and every panic leaves a self-contained report in `crash/`; the directory is configurable |

Raw HTML: only a short fixed list of tags is allowed through (`details`, `summary`, `kbd`, `sub`, `sup`, `br`, `hr`) and everything else is dropped — what a document contains cannot touch the app's own interface.

---

## Diagram engines

| Engine | Fence label | Licence | Shipped size |
|---|---|---|---|
| mermaid | `mermaid` | MIT | 29 KB entry + chunks on demand (5.18 MB on disk; only the diagram types you use are loaded) |
| graphviz | `dot`, `graphviz` | Apache-2.0 | ~0.8 MB (wasm inlined in the JS) |
| d2 | `d2` | MPL-2.0 | 11.5 MB (wasm inlined in the JS) |
| plantuml | `plantuml`, `puml` | MIT | ~5 MB (official TeaVM build; engine + Graphviz layout + themes, loaded on the first PlantUML fence) |

All four run inside the application, so no document needs a network connection.

---

## Keyboard

| Group | Keys | Action |
|---|---|---|
| File | `ctrl O` / `ctrl shift O` | open file / open folder |
| File | `ctrl shift P` / `ctrl shift A` | recent files / list tabs |
| File | `ctrl W` / `ctrl tab` / `ctrl shift tab` / `ctrl 1-9` | close / next / previous / jump to tab |
| View | `ctrl B` / `ctrl alt O` | sidebar / outline |
| View | `ctrl R` | re-render the current document |
| View | `ctrl ,` / `F1` | settings / help |
| View | `F11` | immersive mode |
| View | `ctrl +` `ctrl -` / `ctrl 0` | zoom / reset zoom |
| View | `ctrl shift M` | cycle the reading width |
| File | `ctrl E` / `ctrl S` | edit this tab's source in place / save it |
| File | `ctrl Z` / `ctrl Y` | undo / redo (while the pane is editable) |
| Find | `ctrl F`, `enter` / `shift enter`, `esc` | find, next / previous, close |

---

## Install and run

- **Portable (zip, Windows x64)**: `MarkdownAura-<version>-windows-x64-portable.zip` holds `markdownaura.exe` together with the `WebView2Loader.dll` it needs. Unzip it anywhere and double-click the exe; the exe on its own will not start. There is no single-file edition any more — it was dropped in 0.1.2, because the launcher it needed was a second updater of its own and earned nothing the zip does not.
- **Installer (Windows x64)**: `MarkdownAura_<version>_windows-x64-setup.exe`. The wizard shows the licence page and puts `LICENSE` and `THIRD-PARTY.md` in the install directory. This is also the update path: when a newer release exists the status bar shows a chip, and clicking it opens the About sheet, whose **check for updates** row downloads the next signed installer from the GitHub release and runs it. A portable copy that updates this way becomes a proper installation; staying portable means downloading the new zip by hand.
- **Linux (x86-64)**: `MarkdownAura_<version>_linux-amd64.deb` installs with `sudo apt install ./MarkdownAura_<version>_linux-amd64.deb` and pulls WebKitGTK 4.1 in as a dependency; `MarkdownAura_<version>_linux-amd64.AppImage` needs nothing installed, because it carries the toolkit inside itself — which is the whole of the size difference between them. The deb registers the app as a handler for Markdown files; the AppImage has to be integrated with the desktop first. The deb is the package manager's to update; the AppImage is what the in-app updater replaces.
- **macOS (Apple Silicon and Intel)**: `MarkdownAura_<version>_macos-universal.dmg` is the one binary for both Apple Silicon and Intel; `MarkdownAura_<version>_macos-aarch64.dmg` is the Apple Silicon-only build — open the dmg and drag the app to Applications. The webview is the system's WKWebView, so nothing extra installs. The `.app` declares Markdown document types, so Finder's *Open With* lists it; the in-app updater replaces the `.app` from the signed `.app.tar.gz` of the next release. Builds are signed with a Developer ID; until a release is notarised, Gatekeeper asks for a right-click → *Open* on first launch.
- **Requirements**: Windows 10 / 11 (x64) with the WebView2 Runtime (already present on Windows 11 and on Windows 10 with Edge); Linux (x86-64), where the deb needs WebKitGTK 4.1 and the AppImage needs nothing; macOS 10.15+ (WKWebView ships with the system).
- **Sizes** (1.7.0): portable zip 13.4 MB; installer 13.1 MB; deb 13.8 MB; AppImage 89.1 MB (it bundles WebKitGTK).

---

## Build from source

Prerequisites: Node 22+, a Rust toolchain targeting `x86_64-pc-windows-gnu`, and the WebView2 Runtime. The GNU build leans on the binutils shim in `tools/unpack-binutils.mjs` and the `gcc` stand-in in `tools/rc-preprocessor.rs`; read `design/IMPL.md` §1 before touching the toolchain. On Linux: Node 22+, a Rust toolchain, and the WebKitGTK 4.1 / GTK 3 development packages (`libwebkit2gtk-4.1-dev`, `libgtk-3-dev`, `librsvg2-dev`, `libssl-dev`); `npx tauri build --bundles deb,appimage` produces both artifacts. On macOS: Node 22+, a Rust toolchain with the `aarch64-apple-darwin` / `x86_64-apple-darwin` targets and Xcode command line tools; `npx tauri build --bundles app,dmg` produces the `.app` and dmg (add `--target universal-apple-darwin` for one binary serving both arches). Signing uses `APPLE_SIGNING_IDENTITY` (a Developer ID Application identity in the keychain); notarisation additionally needs `APPLE_ID`, `APPLE_PASSWORD` (an app-specific password) and `APPLE_TEAM_ID`.

```bash
npm install
npm run dev            # frontend only, in a browser
npm run tauri dev      # the real window
npm run build:prod     # production build: frontend + release binary
npm run typecheck      # TypeScript check
npm run check:prose    # design-constraint check (centred column in prose and code panes, relative sizes)
npm run check:rawhtml  # asserts the mockup honours the raw-HTML allow-list
npm run notices        # regenerates THIRD-PARTY.md from the real dependency tree
```

`build:prod` stops at `dist/` and the release binary. The installer, the portable zip and `latest.json` are a separate signed step — `design/IMPL.md` §12.

---

## Screenshots

Captured from the real app at 1280 × 800, with the document in [`examples/showcase.md`](examples/showcase.md) open — one file that uses every block type the renderer handles, and all four diagram engines.

![Split view with the editor open: line numbers and syntax colours on the left, the caret at the end of the paragraph just typed, the rendered document following on the right, the tab carrying the unsaved mark](assets/readme-editing.png)

|  |  |
|---|---|
| <img src="assets/readme-diagrams.png" width="440" alt="a document section showing mermaid, graphviz and d2 cards"> | <img src="assets/readme-split.png" width="440" alt="split view: highlighted source on the left, rendered document on the right"> |
| All four engines in one document — each card carries its engine badge, the diagram's first source line and the line number. | Source and preview side by side — the splitter drags, and the two panes scroll in sync. |
| <img src="assets/readme-viewer.png" width="440" alt="the d2 architecture diagram open in the viewer"> | <img src="assets/readme-dark.png" width="440" alt="the same document in dark theme"> |
| The diagram viewer — wheel to zoom, drag to pan, copy the SVG or the source, `esc` to close. | Dark theme — light, dark, or follow the system; the whole interface moves together. |

The design reference is [`design/mockup.html`](design/mockup.html): open it in a browser — no build step, no network — and click through the whole interface.

---

## Contributors

Everyone who helped shape MarkdownAura is listed in [`CONTRIBUTORS.md`](CONTRIBUTORS.md) — notably [@laok775](https://github.com/laok775), whose PR #2 prototyped the `\(…\)` inline-TeX support that shipped in 1.8.3.

---

## Licence

MIT — see [`LICENSE`](LICENSE). Third-party components and licences are in [`THIRD-PARTY.md`](THIRD-PARTY.md), generated by `npm run notices` from what the build actually resolves.
