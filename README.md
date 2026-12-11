<!----------------------------------------------------------------------------->

[ci]:  https://github.com/AmmarAbouZor/tui-journal/workflows/CI/badge.svg
[ci-url]:  https://github.com/AmmarAbouZor/tui-journal/workflows/CI
[crates-io]:  https://img.shields.io/crates/v/tui-journal
[crates-io-url]:  https://crates.io/crates/tui-journal
[docs-rs]:  https://docs.rs/tui-journal/badge.svg
[docs-rs-url]:  https://docs.rs/tui-journal
[downloads]:  https://img.shields.io/crates/d/tui-journal
[lcns]:  https://img.shields.io/github/license/AmmarAbouZor/tui-journal
[lst]:  https://img.shields.io/github/last-commit/AmmarAbouZor/tui-journal
[repository]:  https://github.com/AmmarAbouZor/tui-journal

<!----------------------------------------------------------------------------->

# TUI-Journal

[![][ci]][ci-url]
[![][crates-io]][crates-io-url]
[![][docs-rs]][docs-rs-url]
[![][downloads]][crates-io-url]
[![][lst]][repository]
[![][lcns]][repository]

TUI-Journal is a terminal-based application written in Rust that allows you to write and manage your journal/notes from within the comfort of your terminal. It provides a simple and efficient interface for creating and organizing your thoughts, ideas, and reflections. TUI-Journal supports three local back-ends: plain-text JSON, SQLite, and an iCalendar `VJOURNAL` directory.

Before opening a PR, please read the [Contribution and AI Policy](#contribution-and-ai-policy).

## Demo
<p align="center">
   <img src="assets/demo.gif">
</p>

<details>
  <summary><h3>Fuzzy Finder</h3></summary>

<p align="center">
   <img src="assets/fuzzy_find.gif">
</p>

</details>

## Table of Contents

- [Features](#features)
- [Roadmap](#roadmap)
- [Installation](#installation)
  - [Arch Linux](#arch-linux)
  - [Alpine Linux](#alpine-linux)
  - [FreeBSD](#freebsd)
  - [NetBSD](#netbsd)
  - [Nix](#nix)
  - [Homebrew](@homebrew)
  - [Build & Install via Cargo](#build--install-via-cargo)
- [Usage](#usage)
- [Configuration](#configuration)
- [Themes](#themes)
- [Documentation](#documentation)
- [Contribution and AI Policy](#contribution-and-ai-policy)
- [Acknowledgments](#acknowledgments)
- [License](#license)

## Features

- Write and manage journal/notes entries from the terminal.
- Store your entries as JSON, in a SQLite database, or as iCalendar `VJOURNAL` files.
- Intuitive, responsive and user-friendly text-based user interface (TUI).
- Create, edit, and delete entries easily.
- Edit journal content with the built-in editor or use your favourite terminal text editor from within the app.
- Add custom colored tags to the journals and use them in the built-in filter.
- Fuzzy Finder: Locate your desired journal with lightning-fast speed using smart-case search.
- Smart search functions for journals title and content in the built-in filter.
- Sort the journals based on their date, priority and title.
- Control many journals at once via the multi-select mode
- History management with Undo and Redo actions to easily revert or reapply changes in your entries
- Keybindings is a combination of VIM and Emacs motions (VIM for navigation and Emacs for editing texts in edit-mode).
- Utilize Editor's Visual Mode for VIM-style text selection, copying, and deletion.
- Export and Import journals between different back-end files.
- Export the current journal's content to a predefined export path or the current directory
- Transfer text between the built-in editor and the system clipboard using Cut, Copy, and Paste.
- Optionally sync the clipboard between the built-in editor and the operating system, with vim and emacs keybindings.
- Sorting and full-screen preferences in the App State will be retained.
- Easily cycle through tags in the main view with a single command \<Ctrl-t\>, applying the current filter for quick navigation.
- See the keybindings from inside the app
- Cross-platform compatibility (Windows, macOS, Linux, NetBSD).

## Roadmap

#### Back-ends:
- [x]  Plain text JSON back-end.
- [x]  Database back-end using SQLite.
- [x]  `VJOURNAL` directory back-end for use with external CalDAV sync clients.
#### Application:
- [x]  Edit journals content with external text editor from within the app.
- [x]  Filter & Search functionalities.
- [x]  Customize themes.
- [x]  Preview mode for journals supporting Markdown highlighting and word wrapping.
- [ ]  Add mouse support
- [ ]  Improve app input and rending cycle using app events to support real concurrency within the app.

## Installation

Grab the most recent pre-built binaries for your platform from the [Releases page](https://github.com/AmmarAbouZor/tui-journal/releases), or utilize the available package managers.

### Arch Linux

On Arch Linux, you can install TUI-Journal by using [pacman](https://wiki.archlinux.org/title/Pacman):

```bash
pacman -S tui-journal
```

### Alpine Linux

TUI-Journal is available for [Alpine Edge](https://pkgs.alpinelinux.org/packages?name=tui-journal&branch=edge). It can be installed via [apk](https://wiki.alpinelinux.org/wiki/Alpine_Package_Keeper) after enabling the [testing repository](https://wiki.alpinelinux.org/wiki/Repositories).

```bash
apk add tui-journal
```

### FreeBSD

On FreeBSD, you can install TUI-Journal by using [pkg](https://www.freshports.org/textproc/tui-journal):

```bash
pkg install -y tui-journal
```

### NetBSD

On NetBSD a pre-compiled binary built with default features is available from the official repositories. To install it, simply run:

```bash
pkgin install tui-journal
```

### Nix

TUI-Journal is available on the [Nix package manager](https://nixos.org/). You can install it using the following commands:

```bash
# On NixOS:
nix-env -iA nixos.tui-journal

# On Non NixOS:
nix-env -iA nixpkgs.tui-journal
```
For more information, visit the [TUI-Journal package page on Nix](https://search.nixos.org/packages?show=tui-journal).

### Homebrew (macOS and Linux)

For macOS and Linux users, TUI-Journal can be installed via Homebrew using a direct installation method:

```bash
brew install AmmarAbouZor/homebrew-tui-journal/tui-journal
```

### Build & Install via Cargo

Ensure you have [Rust](https://www.rust-lang.org/tools/install) installed on your system.

#### Install with default features:

To install TUI-Journal with the default JSON, SQLite, and `VJOURNAL` back-ends, you can use `cargo` to install directly from [crates.io](https://crates.io/crates/tui-journal):

```bash
cargo install tui-journal --locked
```

#### Install nightly version:
To use the current nightly version, you can install it directly from the GitHub repository

```bash
cargo install --git https://github.com/AmmarAbouZor/tui-journal
```

#### Install with Specific Features:

You can choose to install TUI-Journal with specific features enabled or disabled by customizing the cargo installation command. To install TUI-Journal with only the JSON back-end feature, use the following command:

```bash
cargo install tui-journal --locked --no-default-features --features json
```

To install TUI-Journal with only the SQLite back-end feature, use the following command:

```bash
cargo install tui-journal --locked --no-default-features --features sqlite
```

To install TUI-Journal with only the `VJOURNAL` back-end feature, use the following command:

```bash
cargo install tui-journal --locked --no-default-features --features vjournal
```

## Usage

Once installed, you can run TUI-Journal by typing `tjournal` in your terminal:

```bash
$ tjournal
```

To view the available arguments and commands, you can use the `--help` or `-h` flag:

```bash
$ tjournal --help

Usage: tjournal [OPTIONS] [COMMAND]

Commands:
  print-config     Print the current settings including the paths for the backend files [aliases: pc]
  import-journals  Import journals from the given transfer JSON file to the current back-end file [aliases: imj]
  assign-priority  Assign priority for all the entries with empty priority field [aliases: ap]
  theme            Provides commands regarding changing themes and styles of the app [aliases: style]
  help             Print this message or the help of the given subcommand(s)

Options:
  -j, --json-file-path <FILE PATH>    Sets the entries Json file path and starts using it
  -s, --sqlite-file-path <FILE PATH>  Sets the entries sqlite file path and starts using it
      --vjournal-dir-path <DIR PATH>  Sets the entries VJOURNAL directory path and starts using it
  -b, --backend-type <BACKEND_TYPE>   Sets the backend type and starts using it [possible values: json, sqlite, vjournal]
  -c, --config <DIR PATH>             Specifies the path for the configuration directory.
                                      The configuration directory is considered as the root for themes files too.
                                      It still accepts the path for configuration file for backward compatibility.
                                      (default path: <config-dir>/tui-journal/)
  -v, --verbose...                    Increases logging verbosity each use for up to 3 times
  -l, --log <FILE PATH>               Specifies a file to use for logging
                                      (default file: <cache_dir>/tui-journal/tui-journal.log)
  -h, --help                          Print help
  -V, --version                       Print version
```

### Markdown preview

Press `p` in the journals list to toggle the preview. Select another journal to preview it, or press `Tab` to focus the preview. Tables switch to labeled rows when the pane is too narrow.

| Key in preview | Action |
| --- | --- |
| `j` / `k` or Down / Up | Scroll one line |
| Page Down / Page Up | Scroll one page |
| `g` / `G` or Home / End | Jump to the top / bottom |
| `Ctrl-f` | Toggle fullscreen |
| `Esc` | Return to the list, keeping preview enabled |
| `p` | Close preview and return to normal editor mode |
| `Enter` | Edit the original Markdown |

In the editor's normal mode, `p` still pastes. See [Markdown styles](THEMES.md#themes-groups) to customize the preview.

## Configuration

The configuration for TUI-Journal can be found in the `config.toml` file located in the configuration folder within the TUI-Journal directory.

Here is a sample of the settings in the `config.toml` file:

```toml
backend_type = "Sqlite"   # Available options: Json, Sqlite, Vjournal. Default value: Sqlite.

default_journal_priority = 3  # Sets the suggested priority while creating a new journal

auto_title = { kind = "date" } # Pre-populates the title field when creating a new entry. Two forms are accepted:
#   - Literal string: `auto_title = "Daily Note"` inserts the text as-is.
#   - Computed value: `auto_title = { kind = "date" }` inserts today's date formatted with `date_format`.
# Omit the key entirely (default) to leave the title field empty.
# Note: the string form is always literal. `auto_title = "date"` inserts the literal word "date",
# not today's date — use the struct form `{ kind = "date" }` for computed values.

scroll_per_page = 5  # Sets how many journals will be scrolled when using page up/down commands

sync_os_clipboard = false  # Syncs editor clipboard actions with operating system clipboard

history_limit = 10  # Sets the maximum changes limit for the undo & redo stacks. Use 0 to disable it.

colored_tags = true   # Sets if automatically coloring for tags is enabled.

# Sets the visibility option for the datum of journals. Available options:
#  - `show`: Render datum in journals list.
#  - `hide`: Hide datum without providing an extra empty line for journal without `priority` value.
#  - `empty_line`: Hide datum providing an extra empty line for journal without `priority` value.
datum_visibility = "show"

# Sets the format used to render the datum of journals, and to read the date while creating or editing a journal.
# Uses chrono's strftime syntax: https://docs.rs/chrono/latest/chrono/format/strftime/index.html
# The format must be a single line containing the day, month and four-digit year without any time
# fields, so an entered date can be read back.
# Examples:
#  - "%d-%m-%Y"  -> 23-04-2026
#  - "%Y-%m-%d"  -> 2026-04-23
#  - "%m/%d/%Y"  -> 04/23/2026
#  - "%-d %b %Y" -> 23 Apr 2026
# Default value: "%d-%m-%Y"
date_format = "%d-%m-%Y"

# Sets the directory where the application persists its state between sessions.
# Default are "~/<HOME>/.local/state/tui-journal/" on Linux and "C:\Users\Alice\AppData\Roaming\tui-journal\" on Windows
app_state_dir = "<STATE_DIRECTORY>/tui-journal/"

[export]
default_path = "<Absolute_path_to_export_directory>"   # Optional default path to export multiple journals or a single journal's content. Falls back to the current directory if not specified.
show_confirmation = true   # Show confirmation after successful export.
scroll_per_page = 5    # Sets how many journals will be scrolled using Page-Up and Page-Down command

[external_editor]
# Set the external terminal editor to use from within the app.
# If the value isn't set the app will try to retrieve the editor from git global configurations then It'll try with the environment variables VISUAL, EDITOR then it'll fallback to vi.
command = "nvim"
# Enabling this save the journal content automatically after closing the external editor
auto_save = false
# Set the extension of the temporary file used with the external editor.
# This influences syntax highlighting in external editor (e.g., "md" for Markdown support).
temp_file_extension = "txt"

# Note: external_editor can still be configured in one line to set the command. In that case, the default values for the other fields will be used
# external_editor = "nvim"

[json_backend]
file_path = "<Documents-folder>/tui-journal/entries.json"

[sqlite_backend]
file_path = "<Documents-folder>/tui-journal/entries.db"

[vjournal_backend]
directory = "<Documents-folder>/tui-journal/journal"
```

### VJOURNAL back-end

The `VJOURNAL` back-end stores journal entries as iCalendar `.ics` files in the configured directory. To use it with CalDAV, point the directory to one managed by an external synchronization client. TUI-Journal does not connect to a CalDAV server or monitor external file changes while running, so restart it after the directory is changed externally.

## Themes

Please refer to the [Themes Page](THEMES.md) for a detailed guide on customizing colors and styles within the app.

## Documentation

For detailed information about the TUI Journal app, including usage guide, keymaps, and configuration details, please refer to the [Wiki](https://github.com/AmmarAbouZor/tui-journal/wiki).


## Acknowledgments

TUI-Journal would not have been possible without the following open-source crates:

- [tui-rs](https://crates.io/crates/tui-rs) and its revival [ratatui](https://github.com/tui-rs-revival/ratatui): TUI-Journal utilizes the `tui-rs` and `ratatui` crates, which provide a framework for building terminal user interfaces in Rust. They offer a wide range of components and utilities to create interactive and responsive TUI applications.

- [tui-texteditor](https://crates.io/crates/tui-texteditor): TUI-Journal leverages the `tui-texteditor` crate, which offers a text editor widget specifically designed for terminal-based applications. It provides functionalities such as text manipulation, cursor movement, and scrolling within the TUI environment.

- [sqlx](https://crates.io/crates/sqlx): TUI-Journal benefits from the `sqlx` crate, which is a Rust library for interacting with databases. It enables seamless integration with SQLite, allowing TUI-Journal to store journal entries and notes in a reliable and efficient manner.

These crates have greatly contributed to the development of TUI-Journal, and the project extends its gratitude to the maintainers and contributors of these fantastic open-source libraries.

## Contribution and AI Policy

Thank you for considering contributing to TUI-Journal. Your support is highly appreciated!

In the age of powerful AI agents, we need to specify clear rules for contributions in this repository to save my time and yours:

* Always start by **opening an issue** before starting implementation. Please **write the issue yourself**. I would rather read an issue full of typos and mistakes than a wall of AI-generated text.
* I don’t mind accepting code generated by AI agents, I do that myself. But you **must review** the code carefully before submitting it. If I review your PR and spot code that is clearly generated by AI and not reviewed by a human developer, you will be **banned from contributing to this repository**. If reviewing code generated by your agents is not worth your time, **do not expect me to waste my time** reviewing it for you.

## License

[MIT](https://choosealicense.com/licenses/mit/)

