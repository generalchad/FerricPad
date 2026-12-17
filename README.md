# FerricPad

[![Windows CI](https://github.com/generalchad/FerricPad/actions/workflows/ci.yml/badge.svg)](https://github.com/generalchad/FerricPad/actions/workflows/ci.yml)

FerricPad is a Windows plain-text editor built with Rust and FLTK. Open a
blank document or pass a UTF-8 file on the command line. Each window edits
one document.

**Speed comes first.** FerricPad continues the work of Damn Simple Notepad
and aims for feature parity with Windows Notepad, Notepad++, Kate and
similar editors. We measure startup from launch to the first visible
keystroke in the intended document.

The [first milestone](docs/ROADMAP.md#5-milestones) targets a quick return
to your last document, including unsaved edits, with an option to always
start blank. **The current build has no session recovery.** It prompts
before closing a modified document.

## Build and run on Windows

Install Git, the stable [Rust MSVC toolchain](https://rustup.rs/) and
Visual Studio Build Tools with **Desktop development with C++** and a
Windows SDK. The first build downloads Rust dependencies and the FLTK
native libraries. Make sure `curl.exe` and `tar.exe` are available.

Run in PowerShell

```powershell
git clone https://github.com/generalchad/FerricPad.git
Set-Location FerricPad
cargo build --release --locked
.\target\release\FerricPad.exe
```

To open an existing file, run `.\target\release\FerricPad.exe ".\README.md"`.

## Editing

| Action | Shortcut |
|---|---|
| New, Open, Save | Ctrl+N, Ctrl+O, Ctrl+S |
| Save As | Ctrl+Shift+S |
| Find from the caret | Ctrl+F |
| Cut, Copy, Paste, Select All | Ctrl+X, Ctrl+C, Ctrl+V, Ctrl+A |
| Zoom in, out or reset | Ctrl+Plus, Ctrl+Minus, Ctrl+0 |

Use **Format** for word wrap and font settings. An asterisk in the title
indicates unsaved edits. This is an early build. The Undo, Replace and
Go To menu commands are placeholders. See [current limitations](docs/CONTEXT.md)
before editing important files.

## Tests and project notes

Run `cargo test --locked --all-targets` for the headless tests. See
[engineering checks](docs/ENGINEERING.md) for linting, coverage and SonarQube.
The [documentation index](docs/README.md) links to the roadmap, open tasks
and performance test procedure.
