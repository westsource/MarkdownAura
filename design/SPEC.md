# MarkdownAura — interface spec

Design source of truth. `mockup.html` is the reference implementation — open it in a
browser and click through it; this document explains the *why* behind each decision.

Stack assumption: Tauri 2 shell + WebView2, frontend framework-agnostic. The mockup is
vanilla JS so it ports without rework; the shipped app is vanilla TypeScript + Vite
(`IMPL.md` §1).

Scope convention: this document describes the **target** UX. Every section that differs
from the shipped app carries a **v1 status** note naming three things: what is
implemented, what is deferred *with its feature*, and what deliberately deviates. The
notes were revised on 2026-10-08 against the running build (83 Rust tests on that date, `tsc`
clean, production asset-protocol render verified, the same suite run on Linux, and a live UI sweep),
corrected on 2026-10-11 for the drift since (a card render time and an update check that were
described wrongly, the badge radii, the icon stroke range, the mockup's reading-section row count, the
editor chunk figures and two cross-references — 84 tests as of that pass), and corrected again on
2026-10-15 for the reading trail (§5), the reading column reaching the code panes (§3) and the
cross-references the trail moved. The suite is **103 tests** as of this pass (`cargo test --lib`,
2026-10-15), plus the data-driven conformance gate in `src-tauri/tests/spec/`.

Three terms are used precisely, because the difference between them is the whole point
of the status notes:

- **implemented** — the app does this today.
- **deferred** — designed, the structure is in place, the events are not wired; a v2
  wire-up, not a refactor.
- **deviates** — the app does something else and the difference is intentional. The
  target text stays so the deviation is a decision rather than an accident.

---

## 1. Product position

**A reader first, and now editable in place — on request.** Amended 2026-10-04 (product owner's
call): the reader's guarantees are unchanged and are still the default. What changed is that the
source pane can be edited deliberately; §12 is the design.

- The source view is read-only **until you ask otherwise**. In the reader's default state there is no
  caret, no undo and no save; the pane is a `<pre>`, not a `<textarea>`, and the `read-only` pill is
  the control that changes that (§12).
- Vertical space goes to content: the title bar hosts the tabs, the status bar is 26px.
- Chrome disappears on demand (`F11` immersive, `ctrl B` sidebar, `ctrl alt O` outline).
- Reading comfort is the product: `--measure` (a preset — 60ch, 100ch, 140ch, or the whole pane),
  `line-height: 1.7`, two font weights only.

**Still out of scope:** editing the *rendered* view (WYSIWYG), and anything that would make this an
IDE — project-wide editing, completion, Git. Editing is a mode you enter; it is never the state the
app opens in.

## 2. Window anatomy

```
┌─ title bar (38px) ── logo · tab strip · [⋯] · ─ □ × ──────────────────┐
├─ toolbar (40px) ──── [sidebar] [preview|split|source] [↻] … [find] ────┤
│                               [outline] [↔] [theme] [settings] [i]      │
├─ sidebar (224px) ─┬─ content ───────────────────┬─ outline (200px) ───┤
│  explorer         │  preview / split / source   │  headings           │
│  filter           │  + find bar (floating)      │  diagrams           │
│  tree             │  + diagram overlay          │                     │
│  watching N files │                             │                     │
├─ status bar (26px) ── path · words · encoding · engine health · ms ───┤
└──────────────────────────────────────────────────────────────────────┘
```

**v1 status — title bar buttons.** The target has `[+]` (new tab, `ctrl T`) and `[⋯]`
(all tabs). The app shell carries `[⋯]` and it is **wired**: it lists every tab as a menu
with the current one marked, and `ctrl shift A` does the same from the keyboard. The `[+]`
button exists only in the mockup; the app has no new-tab button because `ctrl T` is not
bound. Of the tab context menu, **close others, close to the right, close all, copy path and
reveal ship**; **pin and duplicate** are still deferred (§5).

**The mark is the app menu.** `<button class="brand" id="brandMark">` opens `recently opened` on top of
settings / help / about — the three rows that were reachable only from two keys and one status-bar chip,
which is what makes this a menu that pays for itself rather than one that adds a layer. It is a
`<button>` and not a div with a handler because the title bar is a drag region: the `no-drag` list is
`.titlebar button, .tab, input`, so a div would look right in the mockup and do nothing in the built app
(it would also bring UA chrome, hence the `.tabbtn` reset idiom in `components.css`). Its tooltip names
the first row it would open, which is the whole of this feature's advertising — see §5.

Tab overflow scrolls horizontally instead of wrapping, and the active tab is scrolled
into view on every switch — a jumping title bar is worse than a hidden tab.

**v1 status — window creation.** The window is built programmatically in
`src-tauri/src/lib.rs` (`WebviewWindowBuilder`), and `tauri.conf.json` carries
`"windows": []` on purpose. A restricted session (remote desktop, some sandboxes)
crashes the WebView2 browser process at startup — a correctly sized, perfectly dark
window and one Crashpad dump per launch, no error surfaced anywhere. `--no-sandbox`
fixes it, and that flag must never be a shipped default, so it is opt-in through the
`MARKDOWNAURA_BROWSER_ARGS` environment variable. Reading it requires the window to be
built in code. Settings: 1200×800, min 720×480, centred, `decorations: false`, drag-drop
enabled. `transparent` is left at its default (false).

The geometry a session remembers is honoured only while it still fits the desktop: a size below that
720×480 floor, or a position that overlaps no monitor which exists now, opens the default window centred
instead — and a minimised window never overwrites the remembered rect in the first place (IMPL §6).

Everything inside the title bar except the drag surface needs
`-webkit-app-region: no-drag` (already in `components.css`). On macOS the drag is native and
synchronous, gated to the title bar's height so the rendered content never moves the window
(IMPL §8, `mac_drag.rs`); the `no-drag` list still names the controls there. Three chrome heights
are tokens (`--h-title`, `--h-toolbar`, `--h-status`) and must never grow.

Double-clicking the title bar's drag surface toggles maximize — the system title-bar behaviour.
On macOS the toggle fires on the second *mouseup* and only when the cursor has not moved since
the second mousedown, so a double-click that turns into a drag moves the window instead of
maximizing it (`main.ts`; Windows/Linux get it from Tauri's own drag-region script). Controls
(buttons, tabs, inputs) are excluded: a double-click on a tab pins it (§5), not maximizes.

## 3. Layout regions

### Sidebar (explorer)

- Resizable **180–640px** by dragging its right edge; the bounds are the `--w-sidebar-min` /
  `--w-sidebar-max` tokens, read at drag time so the design file stays the single source. The floor
  and the cap exist so a drag cannot leave the reading column no room; 360px was the cap and it is
  narrower than the paths the tree has to show on a wide display.
  `ctrl B` collapses it entirely.
- Skips the ignored directory names (`node_modules`, `.git`, build output).
- **Lists markdown only, by default.** A `md` switch at the right end of the foot row — accent when on,
  grey when off — shows files whose extension is `md` / `markdown` / `mdx` / `mdown` / `mkd`; switching it
  off lists every file.
  Directories always show — the tree is read a level at a time, so whether a folder holds markdown is
  not knowable without opening it. The rule is one list in `src/ipc.ts`, shared with the open dialog's
  filter and the drop/argument check.
- **The name filter is asked for, not in the way.** It sits in the foot row too, hidden until the funnel
  beside it reveals it — the input appears *before* the funnel and takes the free space, the watcher label
  yielding with an ellipsis. Revealing focuses the field, and its placeholder says how to leave: `esc`
  closes it. Closing **clears** the filter: a filtered tree with an invisible control is a state the
  reader can neither see nor undo. The reveal is a control, not a preference, so it is not persisted.
- Single click opens a **preview tab**, double click pins it (VS Code semantics — this is
  what keeps a folder with 200 files from becoming 200 tabs).
- Filter box narrows the visible tree; it does not search content.
- Foot shows `watching N files`. This makes the watcher observable instead of silently
  failing.

**v1 status.** The ignore list is **fixed in Rust** (`fs_ops::is_ignored_dir`): any name
starting with `.`, plus `node_modules`, `target`, `dist`. It is deliberately *not* a
setting — the tree and the watcher's `N files` counter read the same function, so they
cannot disagree about what exists. The settings-panel chips in §10 are therefore target
UX, not shipped.

**The explorer's markdown-only toggle ships, on by default.** It is a *view* filter in
`src/ui/tree.ts`, not a change to `fs_ops::list_dir`: `TreeEntry.ext` (lowercase, dotless) decides,
the `md` switch in the foot row is the control, and the choice persists in the session
(`IMPL.md` §6). Applying it in Rust was the other candidate and was rejected: the watcher's
`watching N files` counts what is *watched*, not what is *shown* — a `.txt` beside a document still
reloads it — and a listing that hides files would have to be re-fetched on every toggle. An empty
result says `no files match the filter` when the filter box has text, and `no markdown files here`
otherwise.

**v1 status — resizing ships.** Both side panels are draggable: the sidebar's right edge and
the outline's left edge. Widths live in `--w-sidebar` / `--w-outline`, written by JS, so a drag
is one `setProperty` and never a layout rewrite; the bounds come from the matching
`--w-*-min` / `--w-*-max` tokens. The handle is a child of the panel it resizes, which is why a
closed panel (user toggle or the responsive media query) cannot leave a stray handle behind —
there is no second place deciding whether a handle shows. Widths persist in the session
(`IMPL.md` §6).

Two consequences worth keeping: the outline's own box no longer scrolls (an absolutely
positioned handle inside a scroll container scrolls away with the content), so its list lives in
an inner `.outline-scroll`; and the split view's `#splitter` keeps its own fixed range, it is not
the same control.

### Content area

Three view modes, one segmented control:

| mode | icon | content | use |
|---|---|---|---|
| `preview` | single column, text lines | rendered markdown, full measure | reading — the default |
| `split` | column split by a vertical rule, lines only on the left | source left (soft-wrapped), rendered right, draggable splitter | checking a diagram block against its output |
| `source` | chevrons `‹ ›` in a frame | read-only highlighted markdown, editable on request (§12) | copying a block, checking raw syntax |

**The switch is icons, not text.** (Decision confirmed 2026-10-01; implemented in the
mockup, `index.html` and `components.css`.) Rationale: view mode is a set-once,
low-frequency control — it must not carry the heaviest visual weight in the toolbar (text
was ~196px; icons are ~86px, leaving `find` as the only text-labelled control, which is
correct since find is high-frequency and its kbd hint teaches the shortcut). The three
modes are layout shapes, so their meaning is directly drawable. Icon+text hybrid was
rejected: wider than text alone, fully redundant.

Icon rules: all three share one outer frame; they differ **only by interior marks** —
frame-shape variation is invisible at 15px. Do not use a file icon for `preview`, it
collides with the tree's file icon. Discoverability is covered by tooltip, `aria-label`,
and an accent-coloured active state (colour, not just background).

**The active segment must not be a background step alone.** `.segmented button.on` paints the accent
tint with the accent icon — the same "engaged" treatment `.iconbtn.on` gives the sidebar and outline
toggles, and the text variant takes `--ac-tx` plus weight 500. The first version was a `--bg` chip on
a `--code` track: #ffffff on #f5f4f1 is a ~4% luminance step, and it read as "no state at all" — the
mode you were looking at was the one thing the switch did not say. The accent tint is the app's
existing signal for "this one is on"; do not replace it with a subtler one.

`split` stays. Diagram-heavy docs are maintained by comparing source and output; removing
it would push users back into an editor. The right pane gets `.prose.compact` (13px, and
`prose.css` multiplies `--doc-size` by .867 with `--zoom`) because it has half the width; the left
pane multiplies the *same* two knobs by the *same* .867, so the source and its rendering sit beside
each other at one size. In the source *view* there is no compaction — the pane is set at exactly the
prose body size, which is what makes source and preview the same document at the same scale.

**Source text soft-wraps.** Both the source view and the split source pane wrap
(`white-space: pre-wrap`), and long unbreakable tokens break (`overflow-wrap: anywhere`) — otherwise
a single URL pushes the pane back into horizontal scrolling, which is what wrapping was for. The
source *view* always did this; the split pane was the one place it did not, which is why it grew a
horizontal scrollbar in a pane that is half the window. If line integrity ever matters more than
width, that is one rule in `prose.css`.

### Reading width — one column for everything

The measure is a *setting*, not a typographic constant: a fixed value is a fraction of the pane that
depends on the pane, and on a 3440px display the old fixed `72ch` came to 582px in a 3016px content
area — 19% of the screen (measured at 15px). It stays a **preset with four values** rather than a
free slider, because line length is the one typographic knob a reader can genuinely wreck.

- **One column for everything.** Every direct child of `.prose` carries the same limit — headings,
  body text, tables, fenced code and diagram cards — so both edges line up across block types. The
  alignment is structural (one rule, one token), not a convention a new block type can quietly opt
  out of. Two consequences are accepted rather than worked around: a table wider than the column
  scrolls horizontally inside it (`.prose table { overflow-x: auto }`), and a large diagram is scaled
  down to the column — the diagram viewer is where you look at one big.
  - The rule is `max-width: var(--measure); margin-inline: auto` on the **children**: the container
    fills the pane and the blocks are centred. On the container instead, a block could never be
    narrower or wider than the text column.
  - It is also why no block rule in `prose.css` may use the `margin` **shorthand**: a shorthand zeroes
    `margin-inline` for that element, and its specificity (0,1,1) beats the centring rule (0,1,0) —
    leaving exactly that block flush left while every other block stays centred. That shipped once
    (`.prose p`, and it is invisible to a width measurement: the box is the right size, in the wrong
    place), so `node design/check-prose-css.mjs` now fails instead (`IMPL.md` §10).
  - **A table narrower than the column starts at the column's left edge at `wide` and `full`, and is
    centred at `narrow` and `comfortable`** (2026-10-18). The two short presets keep the column close
    to the reading width, so a small table sitting in the middle belongs to the text around it; at
    `wide` (140ch) and `full` the column is far wider than most tables, and a centred one floats away
    from the paragraphs it belongs to — every paragraph starts at the column's left edge, so the
    table does too. **The column's edge, not the pane's**: the column is centred in the pane, so
    pushing the table to the pane's left would be wrong in the other direction (the first cut of this
    rule did exactly that and was corrected the same day). The table hugs its grid, so there is
    nothing to left-align *within* it: the box is given the column's width while the grid keeps to
    its block start, and `margin-inline: auto` (the rule above) still centres that box — the grid
    lands under the paragraphs. `max-width: 100%` covers the one case the measure exceeds the pane (a
    140ch column on a narrower window): the box takes the pane, as a paragraph does. The preset
    *name* is the one thing CSS cannot derive from `--measure`, which is a resolved length by the
    time it matters, so `src/measure.ts` writes the id onto `:root[data-measure]` on every
    `applyMeasure` (the mockup mirrors it, and the attribute is a selector target only: it is never
    read by any script).
- **The code panes take the same column, and the preset means the same thing on both halves of a
  split** (2026-10-14). The source pane and the editable pane that replaces it carry the same two
  declarations, so 窄 / 舒适 / 宽 / 撑满 narrows the code and the render side together instead of leaving
  the code side at the full width of its pane — which is what it did until then, in split view and in
  the source view alike, where the presets changed nothing at all. Accepted consequence, stated
  because it is the one place the token is *not* a character count: the source pane is mono while the
  token is resolved against the prose font, so the same preset is the same **pixel** column with
  fewer characters per line there (`components.css`). The editable pane states it on `.cm-content`,
  the read-only pane on its `pre` — and in the mockup's faked editor on the layer container
  (`.editor`), because centring the `<textarea>` itself resolved its auto margins against the pane
  minus the `readonly-pill` float and drifted the caret 31px off the glyphs (measured).
  - A view that renders no prose has nothing to resolve the `ch` presets against, and the source view
    is exactly that: `src/measure.ts` looks for the first *laid out* `.prose`, and with the source
    view up, both rendered panes are `display: none`. The source view therefore carries an empty,
    off-screen `.prose.measure-host` of its own (`index.html`) — the class is the typography, being
    laid out is the whole job — so picking a preset while reading source resolves and applies on the
    pane in front of the reader. `design/check-prose-css.mjs` asserts it is still there, and that it
    hides with `visibility` rather than `display: none`, which would make it unmeasurable.
- **The limit is resolved once, into pixels, not left as `ch`.** `ch` is resolved against the *using*
  element's font, so a `72ch` token on an `h1` (22px) is 40% wider than the same token on a
  paragraph (16px): the "column" came out ragged, with headings jutting past the body text by up to
  40% (measured 733px vs 518px at 60ch before the fix). One measurement against the prose font
  (`src/measure.ts`) gives every block the same column — measured after: 518px for `p`, `h1`, `h2`,
  `ul` and `blockquote` alike at 60ch. The token therefore has to be recomputed whenever the
  document font size or the zoom changes, and once more when webfonts settle; the status-bar tooltip
  shows the resolved figure and its share of the pane (`阅读宽度 — 舒适 · 1035px · 57%`) so the number
  on screen is never a mystery.
  - **Deviates, in one detail**: the share is measured against `#out-preview`, which is `display: none` in
    the split and source views, so the tooltip reads `1035px` there and `1035px · 57%` only in the preview
    view (`measure.ts` `measureReadout`). The pixel figure — the number the token is written with — is
    always reported; a view whose prose pane is hidden simply has no pane to divide by.
- Consequence worth knowing: the resolved column is the same pixel value in both split panes, and a
  half-width pane is narrower than it, so in split view the pane — not the measure — is the binding
  constraint.
- **Four presets: narrow 60ch / comfortable 100ch / wide 140ch / full 100% of the pane.**
  `comfortable` was 72ch and was raised to 100ch on the reader's call: 72 sits in the classic
  45–75-character band, while on-screen technical reading (docs sites, code hosts) runs 80–120, and
  `narrow` covers long-form prose. The three measured presets are in `ch` because that is the only
  unit that keeps a line *readable* whatever the window size; `full` is a percentage, because there
  the request is "use the pane", which is what a percentage measures. Mixed units are deliberate —
  the preset names say what each one is for.
  - **`wide` is the ultrawide step, and its value is a judgement call rather than a band**
    (2026-10-17). Measured in the mockup at 3440×1440 with both panels open and the prose at 15px:
    `ch` is 8.09px, so 60ch is 485px, 100ch is 809px, 140ch is 1132px, and the pane is 2948px. The
    old ladder therefore went from **27% of the content area to 100% in one keystroke** — the gap
    the reader hit. 140ch does not close it (nothing inside the readable range can: the pane is
    ~365 characters a line at `full`), it makes the step honest: 27% → 38% → 100%. 140 is past the
    80–120 the code hosts run at, on purpose, and it is the tier to retune — a different ultrawide
    is one number in `MEASURES` (`src/measure.ts`), and the tooltip reports what it resolved to.
  - Cost of `full`, stated plainly: on a 3016px pane a 100% column is ~350 characters per line at
    16px. That is the reader's explicit choice, and the tooltip reports the resolved width and its
    share of the pane (`阅读宽度 — 撑满 · 100%`) so the number is never a mystery.
  - A stored preset that no longer exists falls back to the default silently (verified with the
    removed `xwide`, `IMPL.md` §6), so adding or retuning a tier costs nothing at load.
- **Four entry points, one field** (see §10): the status-bar chip (carrying a `↔` icon, because its
  meaning is not its value) and the toolbar button both open the preset menu, `ctrl shift M` cycles
  from the keyboard in any mode, and the immersive bar repeats the chip. All of them write
  `state.measure`, persisted by *preset name* so the table in `src/measure.ts` stays the single
  definition.

**Split scroll — synced, both directions.** Scrolling either pane moves the other continuously;
entering split from a scrolled preview opens already aligned. The mapping is **anchor + pixel
fraction within the segment**, because anchors alone would make ordinary prose snap from heading
to heading:

- The anchors are the headings and the diagram cards — `hN` / `dN`, the only positions both panes
  can identify (the source pane carries them as `data-anchor`, the rendered pane as `id` /
  `data-diagram`).
- Between two anchors the mapping is linear in pixels. The two panes render the same document at
  different heights (in the sample doc the rendered pane is ~1.9× the source), so "the same place"
  is exact *at* an anchor and approximate in between — tens of pixels over a ~900px viewport.
  Closing that gap needs per-line line numbers on the rendered output, which `markdown.rs` does not
  emit; do not pretend the current mapping is pixel-identical.
- A programmatic write is remembered per pane, and the scroll event it causes is ignored. Without
  that echo guard the two panes push each other forever.
- The per-tab scroll position (SPEC §5) is the **rendered pane's**; the source pane is aligned from
  it on restore, so a session never stores two positions that can disagree.
- A document with no headings and no diagrams falls back to proportional scrolling: wrong in
  detail, right in direction.

### Outline

- **Expanded by default**, 200px, resizable **160–720px** by dragging its left edge
  (`--w-outline-min` / `--w-outline-max`), `ctrl alt O` to hide.
- Two sections: heading tree (indented by `data-level`, headings of level 1–4 only),
  then a diagram list with engine badges.
- **Clicking an entry scrolls every pane the current view shows**: preview scrolls the rendered
  pane, split scrolls the rendered pane *and* the source pane, source scrolls the source pane.
  The target lands 12px below the pane's top edge. Split scrolling both is the point of split —
  a jump that moved only the right pane leaves the reader comparing two unrelated regions.
- Anchors: the rendered pane uses the heading `id` (`h0`) or the card's `data-diagram` (`d0`);
  the source pane gets a `data-anchor` on exactly those lines (`markdown.rs` reports the line for
  both kinds). Only those lines carry an anchor — stamping every line would add an attribute per
  line for anchors nothing can reach.
- A document-wide query is **not** acceptable here: it finds the first match, which may live in a
  hidden view, and then scrolls nothing at all. The lookup is scoped to the visible panes.
- Auto-hides below 1000px window width; sidebar below 720px. Both are CSS media queries in
  `components.css` so the responsive fallback works even before JS wires up.
- **Implementation warning — now handled in the app.** The mockup toggles panels with an
  inline `style.display`, which wins over those media queries — at narrow widths the
  toolbar button keeps its `.on` state while the panel is hidden, i.e. the button lies.
  `main.ts applyLayout()` implements the fix the mockup lacks: it stamps
  `display: ""` (never `none`) when a panel is open, so the media query keeps ownership of
  the narrow case, and only sets `display: none` when the *user* closed the panel. Keep it
  that way; re-introducing a blanket inline `display` re-breaks the responsive fallback.

**v1 status — diagram entries.** The target is "scrolls to the card *and* opens the
viewer". The app scrolls the card into view — plus the matching source line when the pane is
showing — and does not open the viewer; that stays a deliberate click on the card's zoom button
(§4). Deviates.

### Status bar

Left: path, word count, encoding. Right: four engine health dots, render time, **the update chip when a
release is newer** (absent otherwise — the `unsaved` chip is the row's other occasional control), **reading
width**, zoom. The path is the only unbounded item in the row, so it ellipsises rather than pushing the
controls off the edge.

The engine dots are the honest answer to "is this thing offline?" — green when the WASM
module loaded, amber while loading, red if it failed, and **grey until the engine has been
loaded at all**. All four engines ship inside the app (§4), so grey is a "not yet", never
a "you have to install this". `off` and `failed` are different states with different
colours; do not merge them. Render time in milliseconds is shown because it is the
product's whole claim.

Two decode facts change the status bar's shape, both as warn marks rather than silent
substitutions. A `utf-8-lossy` decode turns the encoding text into a warn dot plus the
label, with a tooltip saying invalid bytes were replaced — the file still renders, and the
mark says the screen is not byte-exact. A document past the 8 MiB read cap adds a
`truncated` mark after the encoding: what is on screen is a prefix of the file on disk, and
saying so is the only honest option short of refusing to open it.

## 4. Diagram cards

Fenced ` ```mermaid `, ` ```dot `, ` ```graphviz `, ` ```d2 `, ` ```plantuml ` and ` ```puml `
blocks become cards, not inline SVG dumps. `graphviz` is an alias for `dot` and `puml` for
`plantuml` (`markdown.rs::diagram_lang`): people write the short forms as often, and the badge
should name the engine either way.

```
┌ badge · title · line N ──────────────── [zoom] [copy] ┐
│                                                        │
│                     rendered svg                       │
│                                                        │
└────────────────────────────────────────────────────────┘
```

- Badge colour identifies the engine: mermaid purple, dot teal, d2 amber, plantuml red
  (`--eng-*` tokens). Consistent in cards, outline list and the viewer header.
- Card head carries the source line number — that is the bridge back to `split` view.
- The card's `[zoom]` button opens the **viewer overlay**; `[copy]` copies the diagram
  source. **The whole card is not clickable** — the app opens the viewer from the button
  only, where the target said the card would open it. Deviates; the target text stands as
  the design if it is revisited.
- **Failures render inline** as a red band with the line number and the offending engine
  message. A broken block must never blank the page or throw away the rest of the
  document. This is the one rule that must not regress.
- **A card keeps its identity whatever happens to it** (amended 2026-10-07). `data-diagram` and
  `data-source` survive a failed render, because they are the only anchors the outline, the viewer
  and split-view scroll sync have: an error card without them is a card nothing can jump to, open or
  follow. Its head stays too — the engine badge, the caption and `[copy]` still work; only `[zoom]`
  goes, since there is nothing to show. Before this, a document whose only diagram failed lost that
  diagram from all three affordances at once.
- **A card is opened before its engine answers**, with `rendering…` in the body and a `120px` floor
  under it, so the head is visible immediately and the rest of the page is moved once rather than
  twice. A card served from the render cache never shows this state: the cached SVG is written in
  the same task. The floor is a floor, not a promise — an SVG's real height is unknowable until it
  exists, and `marktext` does not solve this either.
- **An SVG that has pixels and no `viewBox` gets one** (`0 0 w h`) before it is inserted. Without it
  `max-width: 100%` shrinks the element but not its contents: a 900×120 SVG inside a 698px body
  measured 674 wide with its inner `<rect>` still 900 — clipped, not scaled. Measured in a browser,
  not assumed.
- **A rendered card is an image to assistive tech**: `role="img"` and an `aria-label` taken from the
  SVG's own `aria-label`, else its `<title>`/`<desc>`, else the card's caption. The boilerplate
  description Raphael-based renderers stamp on every diagram is ignored.
- Viewer overlay: `− / % / +` zoom (the `%` resets to 100% and re-centres), wheel zoom,
  drag to pan, `copy svg`, `copy source`, `esc` to close. The SVG is **cloned from the
  card**, never re-rendered — re-rendering a large graph to open a viewer would be a
  visible stall. The footer names the engine and repeats the interaction hints.

**v1 status — viewer footer.** The target footer carried the engine's render time. The app
shows the engine name plus `scroll to zoom · drag to pan · esc to close`; the render time stays
in the status bar, and it is the *document's* (`rendered in N ms`), never a per-card one —
no card carries a time of its own. Deviates (harmless).

### Engine loading — measured, not assumed

Sizes below were read off the npm registry on 2026-10-01, not estimated. The "~1.2 / 0.8 / 2.1 MB"
figures this document previously carried were wrong; the corrections matter enough to change the
packaging plan.

| engine | package (licence) | shipped cost | notes |
|---|---|---|---|
| mermaid | `mermaid@12` (MIT) | **29 KB entry**, chunks on demand | The ESM build is code-split: 104 chunks, 5.18 MB on disk, but only the entry plus the chunks for the diagram types actually used get loaded. `dist/mermaid.min.js` — the monolith — is 5.3 MB and must **not** be used. |
| dot | `@hpcc-js/wasm-graphviz@1.29.2` (Apache-2.0) | **~0.8 MB** | 13 files, zero dependencies. The wasm is inlined into the JS, so there is no separate `.wasm` to ship or fetch: `dist/index.js` is 814,770 bytes, re-measured 2026-10-15, which is what the "~0.8 MB" is. |
| dot (alternative) | `@viz-js/viz@3.31.0` (MIT) | ~1.2 MB | One self-contained file, MIT rather than Apache-2.0. Take this one only if the Apache licence or the `@hpcc-js` API is a problem. |
| d2 | `@d2lang/d2@0.1.34` (MPL-2.0) | **11.5 MB** | `dist/browser/index.js` (11,514,165 bytes) is the one file the frontend imports: wasm inlined, and the package runs it in its own worker. Bundled, like the other two. The document's text paints before any card does, so the first `d2` block is the only thing that waits — measured 3.8 s for that parse on this machine, and 19 ms for a re-render once the module is resident. The module is started early on purpose: `paint()` preloads it the moment a document is known to contain an **uncached** d2 block, and `warmHeaviestEngineOnIdle()` preloads it once per session, on idle, after any document that has diagrams has rendered. So the parse normally happens while the reader is still reading, and what remains for the first d2 card is the render, not the parse. |
| plantuml | `@plantuml/core@1.2026.10` (MIT) | **~5 MB**, lazy | The official PlantUML engine, TeaVM-compiled to JS — full PlantUML, not a subset. Three files are imported on the first `plantuml` fence: `plantuml.js` (3,238,458 bytes), `viz-global.js` (1,445,436, Graphviz layout with wasm inlined) and `themes.js` (326,408, the `!theme` catalogue). The WasmGC flavour is **not** used (needs Safari 18.2+); the JS build runs on any ES2015 webview. Versions before 1.2026.6 are GPL — pin ≥1.2026.6. The emoji/openiconic sprite tables and the stdlib icon bundles (awslib, C4, …) are not bundled: a diagram that includes one fails inside its card, locally, like any engine failure. `renderToString` is queued and safe for many fences; `render()` (DOM-target) keeps only the latest call and is not used. |

Consequences, in order:

1. **d2 ships bundled — a reversal, decided 2026-10-03.** The first pass kept it out of the bundle on
   size grounds (11 MB against a then-3.4 MB installer) and made it an opt-in download driven from
   settings. The product owner reversed that: the offline guarantee is worth more than the bytes, so
   all four engines ship and nothing has an install step. The download it replaces — `engine_install`,
   `engine://progress`, a scan of `%APPDATA%/MarkdownAura/engines/d2/` — was never built and is now
   deleted rather than deferred (`IMPL.md` §3, §7). What it cost, measured: `dist/` is 17 MB, of which
   the d2 chunk is **11.0 MB and is not part of the initial load** — Vite code-splits it and the
   browser fetches it on the first `d2` block, like mermaid's chunks — and the release binary grew
   from 6.9 MB to **15.3 MB**. Installer figures: `IMPL.md` §9.
2. **Never import the mermaid monolith.** 5.3 MB versus a 29 KB entry point. This is the single
   largest packaging decision in the app. Verified in production: the code-split chunks resolve
   over the `tauri://` asset protocol.
3. **The d2 package was renamed** to `@d2lang/d2`; `@terrastruct/d2` survives only as a
   compatibility alias. Pin the new name.
4. **Licences differ per engine** — MIT / Apache-2.0 / MPL-2.0 / MIT. MPL-2.0 is file-level copyleft:
   fine to ship unmodified, but d2's files must stay separable and the notices must ship. That is
   why `THIRD-PARTY.md` exists, is generated from what the build actually resolves
   (`npm run notices`), and ships next to the executable together with `LICENSE`; the engine table in
   the About sheet is the in-app half of the same obligation. The Rust dependency graph is listed by
   SPDX identifier rather than with each crate's full licence text — if the app is ever published,
   generate the texts (e.g. `cargo about`) and ship those too.

Nothing is fetched while you read — every engine's wasm is inlined in the bundle, which is what makes
"no network calls" literally true. The two exceptions are both explicit: the installer's WebView2
bootstrapper, on a machine with no WebView2 Runtime (`IMPL.md` §8), and the update check — the same
small `latest.json` is fetched **quietly once at launch**, its answer appearing as the status-bar chip
(§10), and again when the About sheet's `check for updates` row is clicked. Nothing about the reader
travels with either.

**v1 status — d2 ships.** It was the one opt-in download, and the download was never built; it is a
bundled engine now, so `engine_status` reports `installed: true` for all three and there is no install
step left to detect. `IMPL.md` §7 has the loading details, §9 the resulting sizes.

## 5. Tabs

Minimal by design, but correct:

- Seven states: `active`, `inactive`, `hover`, `preview` (italic), `missing` (strikethrough —
  the file could not be read), `reloading` (amber dot replaces the file icon while the tab is
  **out of date**: the re-render may be in flight, for the tab you are looking at, or deferred
  until you activate it, for a background one), `dirty` (an accent dot **after the name** while
  the buffer differs from the file — the mark SPEC §12's editing mode adds).
- Class naming, so the two do not collide: the shipped preview state is **`.tab.preview`**;
  **`.tab.pinned`** is reserved for manual pinning (§v1 status below) and must not borrow
  the preview italic. No pin action ships, and `components.css` has **no rule for
  `.tab.pinned`** — the class is emitted because the mockup emits it, nothing more. Do not
  read its presence as a styled state.
- Close button is always laid out on the active tab and hidden-but-space-reserved elsewhere,
  so tabs do not jitter on hover. It is a `<button>` inside a `<span>`-era stylesheet, so
  `.tab-close` must strip the UA chrome (`border`, `padding`, `background`, `cursor`) the
  way `.tabbtn` and `.iconbtn` do — without that the app rendered a native grey beveled box
  on every tab while the mockup's `<span class="tab-close">` did not, and the shared
  stylesheet hid the difference. It is a real regression that shipped once; the reset is not
  optional. Hover state uses `var(--tx)` on `var(--line-2)` and must be written as
  `.tab .tab-close:hover` so it outranks the resting rule.
- Geometry: height 30, radius `8 8 0 0`, min 96, max 200, middle-ellipsis for long names.
- Overflow: compress to min width → scroll horizontally → the `⋯` / `ctrl shift A` all-tabs
  menu. All three ship.

### v1 status — what the app actually ships

**Implemented**

- open / switch / close tabs; one tab per file, opening an already-open file activates it
  (path comparison is case-insensitive and separator-insensitive — Windows identity)
- preview-tab semantics: a single tree click reuses *the one* preview tab rather than
  opening a second, a double click pins it
- the four reader states `active`, `inactive`, `hover`, `preview`, **plus `missing` and
  `reloading`**: a failed load marks the tab `missing`, a removal event from the watcher
  marks it `missing` too, and a watcher batch marks it `reloading` for as long as the tab is
  out of date — the tab being re-rendered clears it when the load lands, and a background tab
  keeps the amber dot until it is activated, which is when its reload happens. Wiring the two
  v2 fields cost nothing — the record and the CSS already existed
  — so they ship rather than being documented as absent.
- per-tab state: view mode, scroll position, find query/case/hit
- overflow: compress to min width, then horizontal scroll, active tab scrolled into view,
  then the `⋯` / `ctrl shift A` all-tabs menu
- `ctrl W` close, `ctrl tab` / `ctrl shift tab` cycle, `ctrl 1…9` jump
- middle-click closes a tab
- the right-click tab menu — **关闭 / 关闭其它 / 关闭右侧 / 全部关闭 / 复制路径 /
  在资源管理器中显示** — opened on the tab under the pointer and **never activating it**: the menu is
  about the tab you pointed at, and a right click that also changed what you are reading would lose your
  place. Closing a tab *before* the active one keeps the reader on the same document, and a dirty buffer
  in the set asks once before any of it closes (the same prompt as a single close). Markup and styling
  are the app's existing `.menu` / `.menu-item` / `.menu-sep`.
- live reload reaches **every** open tab: the visible one re-renders, a background one drops
  its parsed document and reloads when it is activated. A background tab silently showing
  stale text is the failure the watcher exists to prevent.
- session restore: the last tab set reopens on launch

**Deferred (target UX above, not shipped)**

- **pin and duplicate**, the two actions the shipped tab menu does not have (everything else in it
  ships — see above)
- tab drag-to-reorder and drag-out-to-new-window
- pin/unpin as a user action, and with it any `.tab.pinned` styling
- `ctrl T`, `ctrl shift W` (§7)

**v1 status — `missing`.** Both routes now work: a failed load marks the tab `missing`, and
the watcher's `fs://removed` batch — which Rust emits separately from `fs://changed` — marks
every matching tab. The parsed document is deliberately *kept* on removal, so a stricken tab
stays readable until the file returns; a `fs://changed` for the same path clears the mark and
reloads. Only the tab *strip* changes on removal; the content pane is not blanked.

### Per-tab state — the part that is easy to get wrong

Each tab remembers its own:

- view mode (`preview` / `split` / `source`)
- scroll position
- find query, match-case flag and hit index

Window-level (shared, *not* per tab): theme, zoom, document font size, reduce-motion,
language, sidebar/outline visibility, and both panel widths.

Switching tabs must restore all values. Losing the scroll position on every tab switch is
the single most annoying failure mode of a multi-tab reader; view mode is the same bug in
slower motion, and both were real regressions caught in verification — `paintActive()`
re-selects the tab's view on every switch, and `captureScroll()` runs before every switch
away.

**Switching the view keeps the reader's place too.** A tab's stored scroll is a pixel in *one*
mode's coordinate space, and the panes wrap differently, so the same number means a different place in
another view. The position therefore travels as **anchors plus the fraction of the segment between
them** — headings and diagram cards, the same set split-view sync uses — and is read *before* the view
changes and put back after the new pane has rendered. So `preview → split → source → preview` returns to
the same heading and, between two anchors, to the same fraction of the way down (measured: `h4`→`h5` at
0.833 / 0.831 / 0.832, and a round trip back to the identical pixel). Exact at an anchor, approximate
between them — the same promise split-view sync makes (§3), for the same reason.

**The outline highlight is per tab, and `Tab.outlineHit` is what carries it.** The field was in the
record for two versions without a reader; the reading trail (§5, below) needed exactly it — "which heading is
the reader under" — so the scroll-spy now writes it (with `trailPct`, the fraction of the document it was
at) and two things read it: `renderChrome` marks the heading when a tab comes back, and the trail stores
it. Do not "clean up" either field.

### The reading trail — what was opened, and where you were

**Status: implemented 2026-10-15.** It was prototyped in the mockup first (the `?trail=` corner switcher it
carried then is retired; `?panel=trail` opens the sheet now), and IMPL.md §11
keeps the record of what driving that prototype settled before any of this was written.

A list of documents and folders, most recently touched first, with one extra fact per document: the
heading you stopped under. Three entry points, all of them already on screen, none of them new chrome:

| where | what it opens | why there |
|---|---|---|
| the mark (`#brandMark`, §2) | the app menu: three `recently opened` rows, `all N — open the list`, then settings / help / about | the only dead surface in the title bar, and the only entry point that is always on screen |
| `⋯` / `ctrl shift A` | every open tab, then what was opened recently and is **not** one of those tabs | a reader looking for a document looks at the tab strip, and that menu already answers "what do I have open" — "what did I have open" is the next question, not a second control |
| `ctrl shift P` | the same rows as a flat menu of eight, ending in `all N — open the list` | the key that already existed; the quick path, not the surface |

The sheet is what `all N` opens: grouped by **last touch** (`today` / `yesterday` / `this week` /
`earlier` — not by first open, or a document opened once in March and read this morning files under
March), filterable, one row per entry with `read to §<heading>` as its second line, the full path in the
tooltip, `gone` struck through when the path is no longer on disk, and `clear history` in the footer.

**Nothing on screen advertises it, and that is the price of dropping the status-bar chip** that carried
it during the prototype: the mark's tooltip names the first row it would open (`menu — recently opened:
README.md §Pipeline`), which is the whole of the advertising. A chip in a 26px bar that already reports
eight other things was the more expensive way to say it, and a menu you have to open cannot advertise
anything at all.

**Opening a document resumes it.** The position is stored as the heading's **text** plus the fraction of
the document — never an id (assigned per render, §13) and never resolved through `textContent` (the
renderer puts a `#` anchor chip inside every heading, so the comparison has to come from the parsed
headings; a `textContent` compare silently finds nothing). A heading that is gone falls back to the
fraction, which is all a document with no headings can offer in the first place. The resumed position is
written into the tab *before* the jump and the jump is followed by the usual debounced save, so opening
a document and touching nothing cannot overwrite the place it just resumed.

**Bounded, and in its own file**: 100 entries and 90 days (`trail::TRAIL_CAP`, `TRAIL_DAYS`), measured by
last touch, in `reading-trail.json` beside `session.json` — never inside it, because that file is
rewritten on a 500 ms debounce and treats an unknown `version` as "start clean" (IMPL.md §6), which an
append-only list would both grow and make dangerous. `session.recent` survives as one fact only: which
folder to reopen on the next launch.

## 6. Empty state

The window opens here when no folder is loaded. It is also the drop target.

- Dashed dropzone with a folder icon, a title, one line of copy under it, then
  `open folder` (primary) / `open file`.
- Three shortcut hints (`ctrl O`, `ctrl shift P`, `F1`).
- The three most recent **reading-trail** entries as links (§5): `README.md 12m · notes.md 3h ·
  architecture.md yesterday · all 12 →`. A name and a time, not a raw path — the path is in the tooltip
  and in the sheet. The `all N →` link opens the sheet, the same surface every other entry point ends in.
- Dragging a file over it tints the whole area (`--ac-bg`) so the drop affordance is
  obvious. With native drag-drop enabled the WebView fires no HTML5 drop events, so the
  tint is driven by Tauri's core drag events adding `.empty.dragover` — see `IMPL.md` §8.

## 7. Keyboard map

| key | action | v1 |
|---|---|---|
| `ctrl O` | open file | implemented |
| `ctrl shift O` | open folder | implemented |
| `ctrl alt O` | toggle outline | implemented |
| `ctrl T` | new tab | **not bound** (mockup-only, §5) |
| `ctrl W` | close tab | implemented |
| `ctrl shift P` | recently opened (top 8, as a menu) | implemented (§5) |
| `ctrl shift W` | close all tabs | **not bound** |
| `ctrl tab` / `ctrl shift tab` | next / previous tab | implemented |
| `ctrl 1…9` | jump to tab N | implemented |
| `ctrl shift A` | list all tabs | implemented |
| `ctrl B` | toggle sidebar | implemented |
| `ctrl F` | find in document | implemented |
| `enter` / `shift enter` | next / previous match (while the find bar is open) | implemented |
| `ctrl R` | re-render | implemented |
| `ctrl E` | edit the source pane (toggle) | implemented (§12) |
| `ctrl S` | save | implemented (§12) |
| `ctrl Z` / `ctrl Y` | undo / redo, while the pane is editable | implemented (the editable pane's own history keymap, §12) |
| `ctrl ,` | settings | implemented |
| `ctrl +` / `ctrl -` / `ctrl 0` | zoom in / out / reset | implemented |
| `ctrl shift M` | cycle reading width | implemented |
| `F11` | immersive | implemented |
| `F1` | help | implemented |
| `esc` | dismiss one layer (see below) | implemented |

This table is what the app binds; the mockup's extra keys are not listed here. `ctrl shift P` is the one
row that had a prototype behind it, and it settled on 2026-10-15: the mockup's bottom-left switcher
(`today` / `menu of 8` / `list sheet`) was carrying three candidate shapes, and the shipped one is the
**flat menu of eight**, ending in `all N — open the list`, which opens the same sheet the other two entry
points open (§5). The status-bar chip the prototype also carried was dropped with it; §5 says why the
mark's tooltip is now the whole of the feature's advertising. The record of what driving the prototype
settled is `IMPL.md` §11.

> **Resolved 2026-10-01.** `ctrl shift O` was bound to both "open folder" and "toggle
> outline". **Open folder keeps `ctrl shift O`** (VS Code muscle memory, and it is the
> higher-frequency action); **toggle outline moves to `ctrl alt O`**. Both are implemented.
>
> **AltGr caveat:** Windows synthesises AltGr as ctrl+alt, so on layouts where AltGr+O
> composes a character, `ctrl alt O` is unreachable. If that surfaces on the dev machine,
> fall back to `ctrl shift K` (currently unbound).

`esc` dismissal is ordered, and the app's order is the **reverse of opening order**: menu
→ diagram viewer → **the reading trail's sheet (§5)** → settings → help → about → find bar → **edit
mode (§12)** → immersive. Only one layer closes per keypress. Leaving edit mode with unsaved changes
asks first, which is why it belongs inside this chain rather than beside it.

**A menu also closes on any pointer press outside it, and a second press on the control that opened
it closes it** — the control is a toggle. One rule, one implementation (`dom.ts`): every menu opened
by a control passes that control to `showMenu`, which is also what positions the menu. Menus opened
from the keyboard (`ctrl shift P`'s recently-opened list) have no control and simply dismiss on the
next press anywhere.

**The help table and the dispatcher are two lists.** `src/ui/help.ts` owns `KEYMAP` and the
panel is generated from it; `main.ts` owns a hand-written `switch`, and the two are kept in
step by review. They have already drifted apart: the dispatcher binds `ctrl shift tab` (previous tab,
the row above) and `KEYMAP` has no row for it, so the help panel is a binding short. Nothing enforces the
match — either generate the dispatch
from the table, or add a test that asserts the two lists match. Until one of those exists,
adding a key means editing two files and the help panel can silently go stale.

## 8. Visual language

- **Flat.** No gradients, no shadows, no blur. Elevation comes from 0.5px hairlines at three
  strengths (`--line`, `--line-2`, `--line-3`) plus background shifts.
- **Two weights on the reading surface**, 400 and 600 (`--fw-emphasis`). 500 would be the obvious
  middle and it is the one weight these fonts do not have: "Microsoft YaHei UI" ships Regular and
  Bold only, so a request for 500 was rendered as Regular and every heading and every `**bold**` run
  in a Chinese document came out at body-text weight — the failure was invisible in English and
  total in Chinese. 600 takes Segoe UI Variable's Semibold and makes YaHei reach for Bold, so
  emphasis reads in both scripts. Chrome may still ask for 500 on a UI label
  (`.segmented button.on`), where colour is carrying the state anyway.
- **Heading sizes are `em`, never px** — multiples of the prose base (`--doc-size` x `--zoom`), so one
  control moves the whole document. The scale is 1.47 / 1.27 / 1.13 / 1em for h1–h4 (22 / 19 / 17 /
  15px at the default size; h5 and h6 are grouped with h4 and carry their level through weight and
  spacing). Fixed-px headings fell behind the body the moment the reader raised the size or the zoom,
  and h3–h6 shipped *smaller* than body text because their values were lifted from the 13px UI scale.
- **The document's furniture has its own tokens, and the thematic break is dashed** (amended
  2026-10-08). `hr`, the table borders, list markers, and the blockquote's text and rule each read a
  `--*` token instead of borrowing `--line`/`--tx-2`: they render identically today, and the point is
  that a theme can move one without moving the other three. A document's `---` is drawn **1px dashed**,
  because every other horizontal line on the page — table borders, card hairlines, a quote's rule — is
  solid, and the one line that means "the subject changes here" has to look unlike them.
- **One accent.** Purple `#534ab7` (the "aura"), used for: active tab bar, active tree row,
  links, focus rings, primary buttons. The three diagram badges are the deliberate exception —
  each reads its own engine-identity token (`--eng-mermaid` / `--eng-dot` / `--eng-d2`), never
  the accent. Nothing else is saturated.
- **Sentence case everywhere** — `open folder`, not `Open Folder`. Lowercase UI reads as
  tool-like rather than corporate.
- Radii come from the three tokens, not from the element: 6px (`--r-sm`) rows, menu items and the small
  buttons — tree rows, outline rows, `tab-close`, the status and immersive bars; 8px (`--r-md`) buttons,
  inputs, tabs, the segmented control, menus, toasts, the find bar; 12px (`--r-lg`) cards, overlays, the
  window. Badges are 5px and chips/frontmatter pills are full pills (99px), so neither is a step on that
  scale.
- **Control height is one token, and it is not a hierarchy signal** (amended 2026-10-13). Both button
  weights read `--h-btn` (25px): the filled primary and the outline ghost beside it measured 32.125px and
  24.675px, so no pair in the app ever lined up — the About update row showed the 7.46px outright, and the
  empty state and unsaved dialog only looked even because their flex containers' default `stretch` pulled
  the ghost up. Emphasis is carried by fill and type size; box height is not available for it. Rows of
  controls align on **baselines**, not on box centres — `.about-brand` sets four text facts at three sizes,
  and centring their boxes left the 16px name 2.75px below the metadata beside it.
- Icons are inline SVG, 1.1–1.6px strokes — most 1.1–1.3, 1.4 on the find controls and two 10px status
  glyphs, 1.5 on the tree chevrons, 1.6 on the tab close's ✕ — no icon font, no emoji.
- Motion is 90ms/140ms `ease-out`. Reduce-motion is honoured twice: the OS query in
  `tokens.css` zeroes the motion tokens, and the settings toggle stamps
  `[data-motion="reduce"]` which does the same — the in-app control exists because the OS
  setting is not always the reader's wish. Nothing animates on scroll or on render.

Dark mode is a full token swap under `[data-theme="dark"]`, not a filter. The accent lifts
from `#534ab7` to `#b3adf0` to hold contrast on dark surfaces; semantic and engine colours
do the same. Follow the OS by default, with a manual override in settings; a `system`
selection re-resolves on OS change rather than freezing the value at startup.

See `tokens.css` for the complete palette — it is the only place colours may be defined.

## 9. Files

| file | role |
|---|---|
| `tokens.css` | every colour, size, radius, height, duration. Import first. |
| `components.css` | chrome: window, tabs, toolbar, panels, cards, overlays, menus, status bar |
| `prose.css` | rendered markdown only, scoped under `.prose`. Also the source-view highlighting (`.src .h/.em/.code/.meta/.quote`) |
| `mockup.html` | interactive reference — open in a browser, no build step |
| `mockup.js` | behaviour spec: state shape, tab logic, find, menus, keyboard map |
| `check-raw-html.mjs` | asserts the mockup honours the raw-HTML allow-list (`IMPL.md` §4) |
| `check-prose-css.mjs` | asserts the reading column stays centred (`IMPL.md` §5): no `margin` shorthand may reach a direct child of `.prose` |
| `IMPL.md` | the build contract: repo layout, IPC surface, state shape, persistence, engine packaging |

`prose.css` is kept separate because it is the one stylesheet that styles rendered content, and
it is scoped under `.prose` so it cannot reach the chrome. What it styles beyond CommonMark — code
highlighting, math, the footnote section — is §13.

Raw HTML in a source document is **not** passed through. Only a short exact-match allow-list
survives, and the tags on it — `<details>`, `<summary>`, `<kbd>`, `<sub>`, `<sup>`, `<br>`,
`<hr>` — are the ones `prose.css` styles. `components.css` also carries a *global* `kbd`
rule for the chrome, which is exactly the leak `.prose kbd` exists to pin down. The policy,
and the reason it is an allow-list rather than a sanitiser, live in `IMPL.md` §4.

The mockup hand-draws its diagram SVGs. The real app calls the engines — the card, badge,
overlay and error markup in `mockup.js` (`renderMarkdown`) is what was ported, and
`src/render/pipeline.ts` keeps the class names byte-identical so the two share one
stylesheet.

**Scope note — what the mockup does not mirror.** It stays the clickable design reference, not a
copy of the app, and these surfaces have drifted apart: the status bar has no truncation cluster
(`#stTrunc`), the About sheet has neither the lede paragraph nor the `logs` row and its
unclean-run line — and its version is a literal (`MarkdownAura 1.2.0`) where the app injects
`__APP_VERSION__` —, the settings sheet still draws the pre-2026-10-06 row set (an `engines` section,
the ignore chips, the watch-debounce read-out) and lacks the shipped math switch, default-app row
and diagnostics section, and the two editor panes are a `<textarea>` stand-in for CodeMirror. Three
smaller ones are drift rather than scope: its shortcut table omits `ctrl 1-9`, `ctrl shift M` and
`ctrl shift tab` and adds `ctrl T` (§7), its `esc` chain puts the menu last where the app puts it
first, and the empty state's subtitle reads `no network, no telemetry` where the app says `no network
needed`. The app-only classes that follow from this — and from a state the mockup's synchronous
renderer has no answer for — are listed in `IMPL.md` §4 (the renderer's five).

## 10. Settings, immersive, help

Three entry points had been in the chrome with nothing behind them. All three reuse the
existing overlay shell (`.overlay` > `.sheet`), so the app gains no new window and no new
surface type. This section is the design; `IMPL.md` is where each row's state is specified
and persisted.

### One shell, every panel

| panel | sheet | body |
|---|---|---|
| settings | `.sheet.tight` (560px) | top-aligned, scrolling (`.sheet.form`) |
| help | `.sheet.wide` (640px) | top-aligned, two columns |
| about | `.sheet.tight` (560px) | top-aligned, scrolling — a colophon page, not form rows |
| reading trail (§5) | `.sheet.tight` (560px) | top-aligned, scrolling (`.sheet.form`); the filter sits in the head, `clear history` in the foot |
| diagram viewer | `.sheet` (full bleed) | centred (unchanged, §4) |
| unsaved | `.sheet.tight` (560px) | centred: one sentence, and the action row in the foot |

**The foot's action row is right-aligned, primary last.** One row pushed to the right edge by a leading
`.spacer` (the repo's flex idiom): `cancel` · `discard` · `save`. That is the order a native dialog uses —
the affirmative nearest the corner the hand comes from — and it keeps the destructive action adjacent to
the safe one rather than to the primary. Tab order follows the visual order for the same reason. The
unsaved sheet is the first sheet with actions in its foot; this is the rule the next one follows.

### About

The toolbar's last control answers "what is this, who made it, and where does it keep my data"
without leaving the window, in that order. Its own overlay sheet, because a separate window for a
few read-only rows would cost a window lifecycle for nothing.

The sheet is a **colophon page, not a form** — revised 2026-10-03 from the settings-shaped first
version. No section heads, no cards, no bullet lists: hairlines, type and hanging labels, read like
the front matter of the book this app wants `.md` to be. The only boxes left are the engine badges,
which carry colour because they carry identity.

| block | content |
|---|---|
| brand line | logo · `MarkdownAura` · the version (mono) · `MIT` · `github.com/westsource/MarkdownAura ↗`, set off by a hairline. The version is `__APP_VERSION__`, injected at build time from `package.json`, and written every time the sheet opens — never a literal in the markup: one lived there and showed `0.1.0` through two releases to anyone reading the unopened DOM |
| update | its own area below the facts block, after a hairline, and nothing else: `check for updates` (ghost) → `v1.2.0 is available` + `download and install` (primary), with the state beside the button. The note that used to sit under it — claiming this was the app's only network call — is gone: the launch check exists now, so that sentence stopped being true |
| what it is | **one** paragraph: what the app is, then the seven capabilities after a `capabilities:` lead-in, the editing one directly after the views because it is the thing this release changed — same size, same colour, no separate block |
| facts | hanging labels (`author` / `engines` / `editor` / `data` / `logs`): 道荣（黄超） · the three engine badges with their licence (and a version where the UI shows one) · the editor badge with CodeMirror's licence and its measured size, loaded on demand · the data path in mono with an `open` button · the log directory in mono with an `open` button, and — only when the previous run did not exit cleanly — a line naming its run id |
| foot | `LICENSE · THIRD-PARTY.md` (both ship next to the executable) |

**v1 status — the logs row has one button (amended 2026-10-08, product owner's call).** The row
carried `open` / `export` / `copy`: export wrote a `report-<ts>.md` into the log directory and
revealed it, copy put the same Markdown on the clipboard. Opening the folder is enough — the files
there *are* the report, and the crash report a panic writes (`crash/<ts>-<run>.md`, IMPL.md §13.5)
never went through those two buttons. Both buttons and everything behind them are gone; the row is
the path in mono plus `open`. Deviates from the target text above only in that sentence.

Decisions inside that shape, each of which was made deliberately:

- **The licence sits in the brand, not the foot.** It is a fact about the build like the version is,
  so it belongs beside the version; the foot is left for the one claim that is not a noun.
- **The homepage sits on the brand line too**, right after the licence and separated by a hairline.
  It is a fact about the build, and the brand line is where those facts live; it also keeps the
  facts block to the three questions the sheet exists to answer.
- **The version comes from `package.json`, injected at build time** (`vite.config.ts` →
  `__APP_VERSION__`). The help panel's footer reads the same constant, so bumping the package version
  is the whole change and no panel can lie about its own build.
- **No runtime block.** Tauri 2 / WebView2 is how the app is built, not something a reader of the
  About sheet needs; it was in the first version and was removed on review.
- **The author's name carries no role subtitle and is not transliterated** — the Chinese catalogue
  and the English one carry it identically, because a name is spelled the way its owner spells it.
  A second contributor later is another facts row, not a redesign.
- **Capabilities are the tail of the sentence, not a block.** They run on in the same paragraph,
  at the same size and the same colour as the sentence that introduces them (`　`-separated
  phrases), because they are the same claim. A reader opening About wants a reminder of what the
  app does, not a feature matrix to scan — and not a second, quieter grey that reads as a footnote.
- **The capabilities list states facts; the one adjective lives in the lead.** No capability phrase
  carries an adjective ("rendered locally", not "renders instantly"). The lead may name the product
  in its own voice — 2026-10-03, product owner's call: 极速极简 / "fast, minimal" — because that is
  a statement of what the app is for, not a claim about how it performs.
- **The foot carries the notices and nothing else.** It used to also carry a privacy claim ("nothing
  leaves this machine"); 2026-10-03, product owner's call: removed. Nothing about the reader is ever sent,
  and the runtime fetches only the update manifest (below) — but that is a claim, and the foot is where
  facts about the build live.

- **The update check happens at launch and when asked, and either way it is one small manifest.** The launch
  makes one request for `latest.json` — a version, a download URL and a signature — and does it silently:
  offline, rate-limited and "nothing published yet" are indistinguishable from one another and none of them
  is surfaced. When it does find something, the status bar gains a chip, and clicking that chip opens this
  sheet to do the install — which is also what the *check for updates* button is for. Nothing about the
  reader is sent either way, and an update is refused unless it is signed by the key baked into
  `tauri.conf.json` (key custody and the release steps are in `IMPL.md` §12).
- **It sits below the facts block, not inside it.** Tried under `author` first (2026-10-03, product
  owner's request) and moved again the same day: the facts block is hanging labels answering "what is
  this build", and a button and its state are a control, not one of those answers. A hairline, the button
  and its state are enough to say what it is.
- **The GitHub line is the only URL the app itself offers**, and it is opened through
`tauri-plugin-opener` rather than by shelling out to `cmd /C start` — the same plugin a web link in a
rendered document goes through (SPEC §13). The capability therefore allows `https://*`, `http://*` and
`mailto:*` and refuses every other scheme; the refusal is the capability layer's, not our code. The
element is an `<a>` for semantics and cursor, but its click is intercepted (`preventDefault`): an
`<a href>` inside the webview would try to navigate the webview itself, and CSP would block it rather
than open a browser.

### Settings

**Decision: settings is an in-app overlay sheet, not a second window.** A separate Tauri window
costs a window lifecycle, a second webview and cross-window state sync, for a panel that is two
screens tall. If it ever needs to be a real window the sheet markup moves across unchanged.

Content order — reading, files, cache, diagnostics. **Every row changes something** (2026-10-06, product
owner's call): the engines section and the watch-debounce read-out are gone, because a fact nothing can act
on is not a setting. The engines keep their three homes — the badges, licences and costs in About, the live
health dots in the status bar, and §4 here — and the debounce keeps its one home in `IMPL.md` §3.

| section | rows (shipped) |
|---|---|
| reading | theme (`system` / `light` / `dark`, segmented), language (`system` / `English` / `简体中文`, segmented), document font size (stepper, 12–22px, the `--doc-size` token), reading width (4 presets — 60ch / 100ch / 140ch / full, the `--measure` token), math (a switch, **off** by default — it changes the HTML, so flipping it re-renders the open documents; §13), reduce motion |
| files | default app — a read-out of what opens `.md` now, plus the one action this platform allows: `xdg-mime` on Linux, and on Windows the *Open with* dialog (or the Default Apps page when no document is open), because the choice is the user's and no process may set it |
| cache | rendered-SVG size + clear (the in-memory cap is 6 MB, `IMPL.md` §5) |
| diagnostics | log level (`off` / `error` / `warn` / `info` / `debug`, default `info`) and the log directory with a `change…` picker and a `reset` to the platform default — the row that lets the logs live somewhere a second machine can reach; what the log is for is `IMPL.md` §13 |

The theme control and the toolbar's theme button are **the same field**: toggling the button sets
an explicit `light`/`dark`, and the sheet's `system` option is what restores OS-following. A
`system` selection re-resolves on OS change (`matchMedia`); it does not freeze the resolved value.

**Principle — anything you want to change while reading must be changeable on the reading
surface.** The settings sheet lists a choice and supplies its default; it does not own it. Three
settings are already wired this way and must stay that way:

| field | reading surface | settings row |
|---|---|---|
| theme | toolbar button | reading ▸ theme |
| reading width | status-bar chip (`↔` icon + value) · toolbar `↔` button · `ctrl shift M` · the immersive bar | reading ▸ reading width |
| zoom | status bar (`100%`) + `ctrl +/-` / `ctrl 0` + the immersive bar | — (surface only is enough) |

`ctrl +/-` and `ctrl 0` reach the zoom from the keyboard in every mode, which is why the immersive
bar can afford to offer only "reset" rather than a stepper.

Language is the deliberate exception: it is a set-once choice, so it has no surface control. Adding
one later means adding it to this table, not inventing a second source of truth.

**v1 status — two rows short.** The target's `files` row is "ignore list as chips, watch
debounce". Neither part ships: the chips because the ignore list is not a setting (§3), the
debounce read-out because it was dropped — the row is the default-app read-out only. The
target's `cache` row also named the session file path;
the app shows size and clear only. Both are deviations, not omissions to be re-added
without a decision.

### Language

Two catalogues ship: **English** and **简体中文**. The setting is `system` / `English` /
`简体中文`, lives in the reading section, defaults to `system`, and is persisted with the session
(`IMPL.md` §6). Like the theme, `system` resolves against the OS and re-resolves on the next
launch — it is a choice, not a frozen value.

Three rules keep it from rotting:

- **English is the key set.** `en` defines the keys; `zh-CN` is typed against them, so a missing
  or stray translation fails the type check instead of silently falling back to English.
- **Two homes for a string, and no third.** Static shell copy sits in `index.html` with a
  `data-i18n` (or `-title` / `-aria-label` / `-placeholder`) attribute and is filled by
  `applyStatic()`; anything a module renders goes through `t()` at render time. A `data-i18n`
  attribute on text a module owns is a bug — `applyStatic()` would overwrite live data (the
  watcher count, the viewer's engine name) with the key's fallback.
- **A language change re-renders.** `main.ts applyLang()` is the single place that knows the
  list of surfaces (chrome, tabs, outline, status, open overlays); nothing caches a translated
  string in a module.

Language names stay in their own language, because a picker written in a language you cannot
read is useless; only `system` is translated. Numbers go through one shared formatter so a count
groups the way the active language expects.

**Not translated, deliberately:** proper nouns and identifiers — engine names (`mermaid`, `dot`,
`d2`), `MarkdownAura`, key names (`ctrl B`, `F11`), encoding values (`utf-8-lossy`), file paths,
and the diagram source. Translating them would make the UI harder to search, not easier to read.

**Scope note.** The mockup carries the language row (layout parity) but stays English: two
catalogues in the reference implementation would drift from `src/i18n.ts`, which is the app's only
catalogue. The mockup's row exists so the five-row reading section it draws can be reviewed at the right
height (the app's is six — it adds the math switch; the row table above is the shipped order).

### Immersive (`F11`) — what survives

Everything goes: title bar and with it the tab strip, toolbar, sidebar, outline, status bar. What
survives is the content, plus the diagram cards' own controls — opening the viewer full screen is
still a reading action.

**The way out is a 5px hot zone at the top edge** of the window. Hovering it reveals a single 34px
bar carrying the file name, the two reading controls — reading width and zoom — and `esc exit`.
Nothing is permanently on screen. Entering fires a toast once, because a mode whose exit is
invisible is a mode people get stuck in.

The bar's controls write the same fields the status bar does — immersive takes the chrome away, not
the ability to change what you are looking at. Clicking empty bar space exits; clicking a control
does **not**, and that distinction is the whole reason the exit handler checks for a button first
(`immersive.ts`).

Note the consequence: with `decorations: false` (§2) the window controls leave with the title bar,
so in immersive the exits are `esc`, `F11`, and whatever the OS offers (alt+F4, the taskbar).
Acceptable for a reading mode; the hover bar is what keeps it from being hostile.

**v1 status.** The target bar carried `N of M tabs` alongside the file name. The app shows the file
name plus the two reading controls — the tab count needs a tab-strip lookup the bar does not do.
Deviates; if it returns, it belongs in `immersive.ts set()` next to the filename.

### Help (`F1`)

Two columns: the shortcut table on the left, grouped `file` / `view` / `find` / `edit`; a diagram-syntax
card per engine on the right. d2 needs no install note any more: it is bundled like the other two.

**The shortcut table is data, not markup.** `KEYMAP` in `src/ui/help.ts` is a
`{ group, keys, label }[]` and the panel is generated from it. It is *not* the dispatcher —
see §7; the mockup's comment claiming "the app must dispatch from this table" is the target,
not the present.

### Screenshot parameters

The mockup takes `?view= &theme= &tab= &preview= &find= &overlay= &edit=`, plus `?panel=settings`,
`?panel=help`, `?panel=trail`, `?immersive=1`, and `?peek=1` to force the immersive hover bar open — a
headless browser cannot hover, so the bar is otherwise uncapturable.

`preview=N` and `overlay=N` are **indices, not booleans**: `?preview=1` marks tab 1 as the
italic preview tab (the single-click-from-tree state), `?overlay=1` opens viewer overlay
number 1. Parameters without an explicit boolean value are still "present" to
`URLSearchParams`, so `?immersive` and `?immersive=1` behave the same — the mockup checks
`!== null`, not truthiness.

## 11. Not designed yet

Deliberately out of scope for this pass; each needs its own decision before implementation.
Tab-related deferrals are not here — they live in §5, already designed and waiting.

- **A curated recents list.** The panel itself is designed and shipped (§5): grouped by last touch,
  filterable, `clear history` in the foot. What is still undesigned is any way to *curate* it — pin an
  entry, hide one, or sort by anything but the last touch. `Entry.opens` is stored for that and is shown
  nowhere yet (`trail.rs`).
- Error toast / notification styling beyond the placeholder in `mockup.js`
  (`dom.ts toast()` is the shipped shape: colour dot, 1.8 s fade).
- Touch and pen input
- Multi-window behaviour — specifically *open a second folder in a second window*. Settings is
  decided (§10) as an overlay rather than a window; the folder case is still open.
- PDF / image export of a rendered document
- Windows high-contrast and forced-colors modes

> Amended 2026-10-07: **syntax highlighting for rendered code fences** was on this list and is now
> designed and shipped — see §13, which also covers math and footnotes. Nothing else on the list
> changed.

## 12. Editing

**Status: implemented** — the v1 status note at the end of this section is what shipped. §1 was
amended for this section on 2026-10-04 (product owner's call). The control is chosen and measured in
`IMPL.md` §11 — CodeMirror 6 with an explicit extension list; shipped, entering the mode loads five
chunks plus one stylesheet, 483.5 KB minified / 167.2 KB gzip in total, the largest chunk 214.9 KB
(the single-entry probe that chose the control measured 498.8 KB / 173.4 KB, which is the worst case)
— together with the four integration facts that were measured rather than assumed.

### The stance

- **Read-only stays the default.** Editing is a mode of the *source* pane; the app never opens in it,
  and every reading affordance keeps working while it is on.
- **The rendered view is never edited.** WYSIWYG is a different product: the document is the source
  and the preview is a rendering of it. That relationship is what the split view exists for (§3).
- **The pill becomes the control, in every pane that shows source.** The `read-only` pill already says
  what the pane is; it is the one thing in the pane that can say the other thing, so it is the pointer
  path into the mode — and it therefore has to be present in the split view's left pane as well, not only
  in the source view. `ctrl E` is the same action from the keyboard.
- **Editing is per tab**, like every other per-tab value (§5). Switching tabs or views does not lose
  a buffer, and it does not silently commit one either. The mode itself is **not persisted**: a restored
  session comes back read-only, because "never opens in it" has to hold across a restart too, not only
  on a cold start.

### Entering and leaving

- `ctrl E` toggles the mode; the pill is the same action with a pointer. `esc` leaves it, as the
  outermost layer of the dismissal chain (§7) — so a menu, the find bar or an overlay closes first.
- In **split view** the left pane becomes editable and the right pane keeps rendering. That is the
  most valuable shape this mode has: the app already keeps both panes at one size and syncs their
  scroll (§3), so "edit on the left, watch the render on the right" costs no new layout.
- In **source view** the same pane is the only one, at the uncompacted size (§3).
- Leaving the mode with unsaved changes asks first. Immersive (`F11`), view switches and tab switches
  never ask — they are not a commit and they do not drop the buffer.
- The mode is visible without being loud: the pill changes state, the pane gains a caret, and the line
  the caret is on is tinted — `--active-line`, a neutral step over the pane's `--bg`, with its number in
  the gutter coming up from `--tx-3` to `--tx-2`. The tint is neutral rather than accent-coloured for a
  reason that is only visible once you select something: the accent already means *selected* in this
  pane, so a current line in `--ac-bg` would swallow the selection sitting on it (and §8's one accent
  says nothing else is saturated). Nothing else in the chrome moves — no toolbar row appears, and no new
  button is added except the three the unsaved sheet needs while it is open.
- **Undo and redo belong to the pane while it is editable.** They come from the editor's own history
  keymap (`CodeMirror`'s), so they work exactly as long as the mode is on, together with the editing keys
  the platform gives a text field. There is no undo button: the keyboard has this one, and a pair of
  buttons in the chrome would be the first piece of an editor toolbar — which §1 and this section both
  rule out.

### What cannot be edited

Five refusals. They exist because the reader surfaces these conditions rather than resolving them — the
pane carries the blocked state, the status bar carries truncation, the tab strip carries `missing` — and a
surface is safe only while nothing can write:

- **Truncated** (a file past the 8 MiB cap): the buffer holds the first 8 MiB, so saving would delete
  everything after it.
- **Lossy decode** (`utf-8-lossy`, invalid UTF-8): the replacement characters are already in the
  buffer, so saving would make them permanent.
- **Mixed line endings** (the file has both CRLF and lone LF): a write rejoins the buffer with one
  ending, which would silently rewrite every line that used the other. `Tab.blocked` carries it as
  `mixed` and the write is refused rather than normalising.
- **Missing** (the file was deleted or renamed under us, §5): there is nothing to write into.
- **Not writable** (read-only attribute, permissions, a read-only medium): the OS's refusal is
  surfaced as an error, never swallowed.
- **A preview tab is not a refusal but a promotion.** A single tree click reuses the one preview tab
  *in place* (§5), so a buffer with edits in it would be replaced by the next click without a word.
  Entering the mode pins the tab first, and the pin is what the tab strip already reserves
  (`.tab.pinned`, §5).

### Saving

- `ctrl S`. The write is atomic — temp file plus rename — which is the rule the session already
  follows, for the same reason: a crash mid-write must not lose what was there.
- **Byte fidelity is the contract, not a nicety.** The file is written back in the encoding it was
  read in: `utf-8`, `utf-8-bom` (the BOM is restored, since reading strips it), `utf-16le` /
  `utf-16be` (re-encoded, same endianness). Line endings are **one value per file, not per line**: the
  reader carries `lf`, `crlf` or `mixed` (`mixed` when the file has both), a write rejoins the buffer
  with the single ending the file had, and a `mixed` file is **refused** rather than rewritten — a
  silent normalisation is a permanent change to the reader's file, so the refusal is the honest answer
  (it is the third entry in the list above). A trailing newline, or its absence, is preserved too.
- **Dirty is visible in two places**, because a lost buffer is the failure this mode can cause: the
  tab strip (§5's six states gain a seventh, `dirty`) and the status bar. Closing a dirty tab, or
  quitting with any dirty buffer, asks first.
- **A failed save stays dirty.** The error is a toast (§10's shell) and the buffer keeps its state;
  a failure must never look like a success.
- After a successful save the document is re-rendered through the normal path, so the preview, the
  outline, the word count and `rendered in N ms` all follow the new text.
- **The save never disturbs the pane it came from.** Re-rendering the document is not re-rendering
  the editor: the pane stays the editable pane, its text is replaced only when it actually differs,
  and the caret, the selection, the undo history and the focus all survive `ctrl S`. Which pane this
  is, is the *mode's* answer rather than the text's — a re-read leaves the text absent for a moment,
  and reading that as "no editor" put the read-only sheet back under the caret (found 2026-10-13).
- **A write this process made is not an external change**, and the watcher does not treat it as one
  (`SelfWrites`, IMPL.md §3): the save path has already re-read and re-rendered the file, so the
  event its own atomic replace produces has nothing left to reload. Without that rule one `ctrl S`
  repainted the whole document twice, ~120 ms apart.
- **The dirty mark is also the save control.** `ctrl S` is the keyboard path, and the status bar's
  `unsaved` mark is the pointer path: it already says the one thing that is wrong, it is already in the
  accent colour, and it already exists — so the mouse route to saving costs no new chrome. Without it a
  mouse-only reader could only save by *trying to leave* (the pill → the sheet → save), which is a
  route nobody would guess. Like the pill, it must not take focus on click: a control that steals the
  caret from the pane it reports on breaks the next keystroke.

### External changes

- **Decided 2026-10-04: an external change reloads silently.** That is what the watcher already does
  — it drops the tab's parsed document and source and re-reads through Rust — so the mode adds no
  conflict machinery. The accepted cost, recorded so it is not later mistaken for an oversight: an
  unsaved buffer is lost when something else writes the file.
- One addition is still required: when the buffer **was dirty**, the reload is announced. Text that
  reverts under the cursor with no explanation is indistinguishable from a bug.
- A deleted file keeps today's behaviour (the tab goes `missing`, the last rendering stays) and
  additionally refuses to save into a file that is gone.

### Coexisting with the reading features

This is where the work is; the control itself is the easy part.

- **Find moves into the pane.** Today it walks DOM text nodes and injects `<mark>` elements, which
  cannot work over an editable surface. When the pane is editable, the editor's own search replaces it
  *in that pane only*: the find bar, `ctrl F`, `enter` / `shift enter` and the hit count are unchanged
  from the reader's point of view (§7).
- **Outline jumps, the scroll spy and split scroll sync** keep working: they address the pane's
  scroller, which becomes the editor's.
- **Reading width, zoom and font size reach the editable pane like any other pane.** `--measure`
  applies to its content column, and the same `--doc-size` × `--zoom` multipliers apply. Two measured
  traps: the `ch` preset resolves against the view's rendered pane — `src/measure.ts`, a *sans*
  element, while this pane is mono, so the same preset means a different number of columns — and the
  editor brings its own `line-height: 1.4` against this pane's `1.8`.
- **The status bar reports the buffer**, not the last render: word count, byte size, encoding and EOL
  follow what is on screen. `rendered in N ms` keeps meaning "the last render" and refreshes on save.
- **The split stays in sync across a mode change.** Entering or leaving the editable pane hands the
  reading place over — `capturePosition` before the repaint, `applyPosition` after it, both panes written
  in split view — so the position survives the round trip and the two-way scroll sync is still alive
  afterwards (fixed 2026-10-15; `IMPL.md` §9 has the three defects that made one direction die after a
  single cycle).
- **One pane, one editor, one state per tab.** Every tab shares the single source element, so the
  mode swaps the editor's document state per tab instead of creating an editor per tab — which is also
  what keeps undo history per tab and the DOM count at one.
- **The keyboard map gains two bindings** (§7), and this mode makes the existing "the help table and
  the dispatcher are two lists" problem worse before it gets better: an editable surface swallows keys
  the reader never noticed. Settling it turned out to be a refactor of its own — generating the dispatch
  from the table, or a test that compares the two — and folding that into this feature would have made
  both harder to review. So it stays an open item (IMPL.md §11), with the cost now stated: more rows in
  `help.ts` that a hand-written switch has to keep up with.

### v1 status — implemented

- **implemented**: the mode, end to end. `ctrl E` and both pills enter it, `ctrl S` and the status bar's
  mark save, `esc` leaves it through the unsaved sheet, the five refusals hold, and the file goes back with
  its own encoding and its own line ending — or is refused, when the file mixes them. The write path is `save_doc` in Rust (`fs_ops::write_file`:
  mtime check, atomic replace, the document's permissions carried over), and the live preview is
  `render_text`, because a buffer has no file for `render_doc` to read.
  Verified on a real build, not by reading the code: a UTF-8-BOM + CRLF file edited in the pane and saved
  kept its BOM, its three CRLF endings and no stray LF; a mixed-ending file was refused with its reason
  instead of opening; find inside the pane searched the buffer (one hit for a word that appears once, with
  no `<mark>` elements in the DOM — the current hit is the selection); and `dirty` means "differs from the
  file", so undoing back to the saved text clears the mark instead of outliving the difference.
  The current line's tint (2026-10-14) is the one piece of this section added after the fact, and the only
  one driven without the shell — IMPL.md §10's throwaway page, importing the real `ui/editor.ts` and the
  real stylesheets, mounting both panes: the class lands on the `.cm-line` div and on the
  `.cm-gutterElement` cell, exactly one line at a time, moving with `revealRange`; and the token resolved
  to `rgba(0, 0, 0, .045)` / `rgba(255, 255, 255, .05)` in the two themes rather than to CodeMirror's own
  `#cceeff44`, which is what a lost tie against its base theme would have looked like. The screenshot for
  the part a JSON report cannot say (a 4% step is a pixel fact) came from there too.
- **deferred**: the `KEYMAP`/dispatcher two-lists refactor this section deliberately did not absorb.
  (Rendered code-fence highlighting left this line on 2026-10-08 — it ships, §13.)
- **deviates**: §1's former prohibition ("if a proposed feature turns MarkdownAura into an editor, it
  is out of scope") is kept in the record but no longer governs. This section supersedes it for
  **source** editing only.
- **Deliberately not in this section**, so that it is a boundary rather than a backlog: project-wide or
  multi-file editing, completion and language services, Git, collaborative editing, formatters,
  project-wide search and replace, visual table editing, image drag-and-drop, and WYSIWYG editing of
  the rendered view. Syntax highlighting inside *rendered* code fences stays where it is (§11).
- **The mockup carries this mode** (`design/mockup.html`, `?edit=` for the states below), and it fakes
  exactly three things, all loudly: the editor is a `<textarea>` over the same 5-role highlight layer
  instead of CodeMirror 6; *save* has no file writer behind it; and the current-line tint is the third,
  because a `<textarea>` cannot be made to show one — the visual line a caret is on is not knowable from
  it without building a mirror element to measure against, which is a bigger piece of machinery than
  the affordance it would draw. Everything the design is about is real — the caret, the dirty marks,
  the promotion of a preview tab, the refusals, and the live render beside the buffer.
- **Driving that prototype changed two decisions**, which is what it was for. The pill has to exist in
  **both** panes: it lived only in the source view, so in split view — the shape this mode exists for —
  there was no pointer path into it at all. And a toolbar-style control must not take focus on click
  (`mousedown` → `preventDefault`): the browser focuses the clicked button after the handler runs, which
  left the caret unfocused and the next keystrokes going nowhere.


## 13. Rendered markdown beyond CommonMark

Amended 2026-10-07 (product owner's call), extended 2026-10-08. This section is the one §11 pointed at:
what a reader sees in the preview that CommonMark and GFM do not give us, plus the app's own affordances
around rendered content. All of it was checked against `marktext`'s implementation before being designed —
the reasons below are mostly its reasons.

### Code fences are highlighted — on, with no switch

Prism, loaded lazily on the first code fence rather than at boot — once per session, not per
document. The core `7.3 KB` plus a curated set of
grammars in one lazy chunk (measured: `120.31 kB` raw, `41.73 kB` gzipped). A document with
no fenced code never loads it.

- **An unknown language is not an error.** ```` ```foo ```` stays plain monospace text — no
  badge, no message, nothing in the status bar. A fence that is never highlighted is still a
  fence a reader can read, and a renderer that complains about a language it does not have is
  a renderer that complains about the reader's document.
- **The colours are the nine `--code-*` tokens**, not a Prism theme file. A code palette is
  its own system of colours that must work together inside a tinted block, which is exactly
  why it lives beside the rest of the palette in `tokens.css` instead of in a stylesheet the
  theme cannot reach.
- This was listed in §11 as "not designed". It is on by default because the alternative — a
  monochrome block next to a coloured source pane in split view — reads as a bug.

### Footnotes collect into one section at the end

`text[^1]` becomes a numbered reference in place; every note becomes a `<li>` in one
`<section class="footnotes">` after the document, each with an `↩` link back to the reference
that cited it. Numbering follows the **first reference**, not the definition order, and a note
cited twice gets a link back from each citation (`↩`, `↩2`).

Two consequences worth stating because they decide what a reader sees:

- A reference with **no definition** goes back to the literal `[^1]` the author typed. A dead
  link is worse than visible source text.
- A definition **nothing refers to** is not printed. That is what pandoc and GFM do, and it is
  the only way "collect the notes at the end" can be true.
- A reference inside a note body does not resolve: pandoc has no nested notes.

`prose.css` carried a `.footnotes` rule for a long time while nothing produced that class — the
notes rendered where they were written, unstyled, with no way back. The section shape is why
the rule finally matches something.

### Math is a setting, off by default

`$…$` and `$$…$$` render through KaTeX (with `mhchem`, so `\ce{…}` works). The setting exists
because turning it on **takes `$` away from ordinary text**: `Revenue rose from $13B to $24B.`
must stay a sentence about money, and that sentence is the reason a reader would otherwise
find their document rewritten by a setting they never asked for. `pulldown-cmark` already
refuses the two adjacent-`$` forms that produce the classic false positives; it is the
remaining freedom that the switch is for.

- **`\(…\)` is inline math inside plain text.** LaTeX writes inline formulas that way, but
  CommonMark reads `\(` as an escaped parenthesis and never hands the parser a delimiter. With
  math on, a `\(…\)` pair inside one run of plain text becomes one inline formula carrying the
  source verbatim (so `\( -20^{\circ}C \)` renders like `$-20^{\circ}C$`). The candidate must
  look like TeX — a control word (`\circ`, `\mathrm`), a superscript, or a braced subscript —
  otherwise it goes back as the escaped parentheses it parses as today (`\(note\)`,
  `\(file_name\)`, `C:\work…`). A pair never crosses a line, markup, a code span, a link,
  image alt text, a code block, or a footnote reference; a bare variable or a formula that
  contains markup is still `$x$` / `$…$`.
- **`$$` is display math only when it has its paragraph to itself.** `text $$a=1$$ text` renders
  inline instead: `.katex-display` is a centred block, and a centred block in the middle of a
  sentence breaks the paragraph around it (pandoc's rule; `marktext` demotes the same way). The
  decision is made in Rust, where the paragraph's other events are visible.
- **A formula that fails to parse keeps its place**: the source stays on the line with KaTeX's
  own error marker and the reason in `title`. Replacing an inline formula with a block-level
  error card would break the line it sits in.
- **Turning the setting on re-renders the open documents**, because the setting is a render
  input, not a style: the same file genuinely has two different HTML outputs. KaTeX's import is
  started when the setting goes on, so the first formula does not pay for it. Off by default
  also means most sessions never load its ~260 KB of JS, its CSS or its fonts.

### Chinese text writes emphasis the way it is read

`中文**"加粗"**中文` renders bold. CommonMark refuses it: its flanking test treats a CJK ideograph exactly
like a Latin letter, so a `**` before `"` cannot open and the run after the closing quote cannot close.
Chinese and Japanese have no word spacing, which makes that shape ordinary prose rather than an edge case —
`marktext` widens it and labels the widening `NON-STANDARD EXTENSION — a deliberate divergence from
CommonMark`; Typora, VS Code and Joplin do the same.

The widening is **additive**: it applies only where the neighbour CommonMark refuses is CJK and the other
side is punctuation, so a run can only gain an opening or closing it was denied, never lose one it had. A
Latin neighbour is untouched, whitespace still blocks both directions, and a run the parser already
accepted never reaches the pass. Deliberately left alone — each keeps CommonMark's answer, which is the
status quo rather than a regression: runs longer than two characters, and anything across a *content*
boundary — a code span, inline math, raw HTML, a footnote reference or an image. Inline containers whose
children *are* rendered (emphasis, strong, strikethrough, a link) are crossed rather than stopped at, so a
widened span may contain them. Code spans are text, never markup, and are not touched at all: the pass
rewrites the *event stream*, not the source, and it reads a run's `Text` events **flattened into one
string** — the parser splits `**` into one event per marker, so that is the only place the neighbours
exist.

**The mockup carries none of this.** `mockup.js` renders markdown with a stand-in renderer that
fakes its diagrams and has no code colouring, no math and no note section, so `mockup.html` is not
where these three are reviewed — §13 is. The card is the exception: the pending body is the one card
state the mockup has no markup for (it draws its diagrams synchronously), and `IMPL.md` §4 says so
where it says the class names match in three places.

### A code block carries its language, and a copy button

Every code block — fenced or indented, named or bare — gets a caption row above it with the language
the fence named (omitted when it named none) and a `copy this code` button. Amended 2026-10-08:
copying a snippet is the one thing a reader does with a code block, and until now the only copy
button in the app belonged to a diagram card.

The row sits **outside** the `pre`, because a control inside a horizontally scrolling block scrolls
away the moment the code is wider than the column. The block keeps its own box; the row is a caption,
not a second frame — which is also why the mockup (no row) does not become wrong, only plainer.

### A broken image says so

An image that fails to load keeps its `alt` — that is the author's description, and it is what the
reader gets instead of the picture — inside a dashed box that carries the reason in its `title`
(`image failed to load`). While an image is still on the wire the box is reserved at 50px, so the text
below it does not jump when the bytes land. Amended 2026-10-08: the alternative was Chromium's
broken-image glyph and a paragraph that moved twice.

### A link leaves the document

A link in a rendered document is the one place a reader expects to go somewhere else, and there are
exactly four somewheres (added 2026-10-13, product owner's request): **a URL** opens in the system
browser, **another markdown file** becomes a tab of this window, **any other local file** opens the
file manager on its folder with the file selected, and **`#id`** is a scroll in the document already
open.

Three consequences of taking the *destination* rather than the click at face value:

- **Classification is Rust's, and only the classification.** `commands.rs::classify_link` answers
  `external` / `anchor` / `local` + `exists`, for the same reason `resolve_target` is Rust's: a
  markdown destination is URL-shaped, so `E:%5Cdocs%5Ca.md` reads as a one-letter scheme and a colon
  to anything that looks at the text naively, and the decode has to happen before that look. What is
  **not** decided there is whether a path is markdown — `MD_EXTENSIONS` in `src/ipc.ts` is the one
  definition of that and Rust keeps no copy, so the click asks `isMarkdownPath` and nothing else.
- **A fragment is the document's own.** `#fn-1` and `#fnref-1` are element ids the renderer writes,
  and they are what a document really links itself with (footnote refs and their `↩` back-refs), so
  those work. An author's `#heading` does not: heading ids are assigned per render (`h0`, `h1`, …),
  and a slug table exists nowhere. A fragment on a link to *another* document is dropped rather than
  guessed at — the file opens, the fragment names nothing in it.
- **A click never navigates the webview.** Every `a[href]` click is `preventDefault`ed before it is
  even classified: an `<a href>` left to itself makes the webview navigate, and CSP refuses that
  rather than opening a browser — the dead click this replaces. The listener is delegated onto the
  two rendered panes because the markup is rebuilt on every render, next to the diagram-card and
  code-copy buttons that are delegated for the same reason.

Two boundaries that are visible, and are therefore stated:

- **A URL is the capability's decision, not the app's.** `opener:allow-open-url` allows `https://*`,
  `http://*` and `mailto:*` — the schemes a document links a person with — and refuses everything
  else. A refusal is shown as the URL itself, in a toast, so the reader can act on it.
- **A destination that is not on disk is a toast, not a failure.** `link_target` reports `exists`, so
  a link to a deleted file says `nothing at C:\…` instead of opening a failing tab or a file manager
  on an empty folder. An empty destination (`[x]()`) does nothing at all: it is a link with nowhere
  to go, which is what the author wrote.

A `file:` URL is read as the path it names (`file:///C:/docs/a.md` is `C:\docs\a.md`), because that is
the form a copied browser address bar has. Protocol-relative (`//host/a.md`) stays a URL, the same rule
the image resolver keeps.
