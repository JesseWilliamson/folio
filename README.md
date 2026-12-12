# Folio

A native Markdown notebook built in Rust with GPUI. Open a folder, follow wiki links between notes and see which pages link back. Folio uses a compact desktop layout inspired by Obsidian and Zed.

**Alpha.** Try the included sample or a copy of a vault. Edits save directly to disk. Keep a backup and avoid simultaneous writers.

![Folio reading a field journal in the sample vault](docs/workspace.png)

[Graph and sidebar demo](docs/interactions.mp4) · [Original editing demo](docs/folio.mp4) · [Graph view](docs/graph.png) · [Quick switcher](docs/switcher.png)

## Run

Use current stable Rust. Development and desktop smoke tests have been run on Linux x86-64 with X11 and Vulkan. On Debian or Ubuntu, install the build tools and desktop libraries first.

```sh
sudo apt-get install build-essential pkg-config libssl-dev libfontconfig1-dev \
  libxkbcommon-dev libxkbcommon-x11-dev libxcb1-dev libwayland-dev \
  libvulkan1 mesa-vulkan-drivers
git clone https://github.com/JesseWilliamson/folio.git
cd folio
cargo run --locked -- sample
```

To work in another directory, run `cargo run --locked -- "/path/to/vault"`. The directory must already exist. Folio scans UTF-8 files ending in `.md` and skips hidden entries and symlinks. With no argument Folio opens `sample` relative to the working directory.

## Take a tour

Open **Field journal**, tick a task and follow **Coastal walk**. The right sidebar shows incoming and outgoing links. Press **Ctrl+G** to open the graph. The current note appears in purple. Click a circle to open it. Press **Ctrl+E** to edit the Markdown source.

| Shortcut | Action |
| --- | --- |
| Ctrl+N | Create a note. Type `Projects/Idea` to create a nested note. |
| Ctrl+O | Find a note by name or path |
| Ctrl+Shift+F | Search titles and contents |
| Ctrl+P | Open the command palette |
| Ctrl+E | Switch between source and reading views |
| Ctrl+G | Toggle the graph |
| Ctrl+S | Save immediately |
| Ctrl+W | Close the current tab |
| Ctrl+Shift+B | Toggle the file sidebar |
| Up / Down, Enter, Esc | Navigate, choose or dismiss a picker |

Use the calendar for a daily note. The star bookmarks a note. On normal window close Folio writes open tabs, bookmarks, collapsed folders and sidebar visibility under the platform configuration directory in `folio/`. It leaves Obsidian configuration alone.

## Graph and sidebars

Drag a circle to pull connected notes along. Release while moving to throw it, or hold still before releasing. Drag empty space to pan. The wheel zooms around the pointer. Use the arrow keys to pan, hold Shift for larger steps, and press **0** to fit the graph. The gear opens controls for pausing the simulation, adjusting repulsion and changing link length. Switching tabs preserves the layout and camera during the session.

Drag either sidebar divider to resize it. Double-click the divider to reset it. Click anywhere across a file row to reuse the active note tab. Ctrl-click, Cmd-click or middle-click to open another tab. Right-click a file or graph node for bookmarks, wiki links and file reveal. Click a heading in the outline to jump to its section in reading view.

## Data and compatibility

Folio waits 350 ms after typing, then writes a temporary file alongside the note, syncs it and checks the original content before replacing it. Navigation also flushes edits. If another editor changed the file, use **Save draft as new note** to keep both versions. The check and replacement are separate operations, so a concurrent write can still race them. Use **Reload vault** after external changes. Filesystem metadata such as extended attributes may not survive replacement.

The reader handles common Markdown blocks, emphasis, tasks and wiki links with aliases. Clicking an unresolved local target can create a note. A heading suffix opens the note without scrolling to the heading. External URLs, attachment rendering, tables, properties, live inline formatting, split panes, plugins, sync and Canvas are incomplete or absent. The graph displays up to 160 notes. Indexing and saves still run on the UI thread. Large vaults, accessibility, other platforms, crash recovery and packaging need further testing.

## Development

```sh
cargo fmt --check
cargo clippy --locked --all-targets -- -D warnings
cargo test --locked
cargo build --locked
# Optional Linux UI smoke test with Xvfb, xauth, xdotool and a Vulkan driver
xvfb-run -a -s "-screen 0 1360x856x24" bash tests/desktop.sh
# Pointer tests also require ImageMagick and 1x display scaling
xvfb-run -a -s "-screen 0 1360x856x24" bash tests/pointer.sh
```

The smoke test types into a disposable vault, switches notes, verifies saved bytes and simulates an external edit. Run it on an isolated display because it sends keyboard events.

Folio is an independent project. Its interface uses GPUI, gpui-component and bundled component icons. The screenshots and recording show Folio running against original sample notes.
