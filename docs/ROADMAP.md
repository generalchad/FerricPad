# FerricPad roadmap

Adapted from the [Damn Simple Notepad plan](README.md). Feature IDs and milestones carry forward. Status refers to FerricPad.

**Speed is FerricPad's first feature.** Start the editor, type a character and see
it appear in the right document. That is the startup test.

[Startup rules](#startup-rules) · [Closing and recovery](#closing-and-recovery) ·
[Reference editors](#reference-editors) ·
[Milestones](#5-milestones) · [Feature index](#7-feature-index) · [Next tasks](TASKS.md)

## 1. Vision

FerricPad should be the quickest way to jot down a thought,
correct a file or inspect a log on Windows. Aim for feature parity with
Windows Notepad, Notepad++, Kate and similar editors. Prioritize familiar
Windows shortcuts, Notepad++-style session restore and Kate's navigation
and split views. Add each workflow only when it preserves responsiveness.

## 2. Decisions locked

- **D1. Speed comes first.** Measure from process launch through the first
  visible keystroke. Track typing, opening, scrolling, searching, saving
  and shutdown too. Measure the cost of each feature and dependency.
- **D2. Open directly to edit.** Put keyboard focus in the document. No
  splash, welcome page, project picker or click before typing.
- **D3. Resume the last open document by default.** Include unsaved edits
  and untitled drafts. Fall back to a blank document. Offer **Always start
  blank**. An explicit file wins in either mode.
- **D4. Exit quietly when work is safe.** Preserve unsaved text separately
  from the original file. Ask before an action would lose edits.

### Startup rules

Evaluate the rows in order. These are acceptance criteria for M1.

| Launch condition | Where the first keystroke goes |
|---|---|
| Open a readable file from Explorer or the command line | Into that file. Ignore the remembered file and the blank preference. |
| The explicitly requested file cannot open | Into a new Untitled document. Explain the failure without taking focus. Never substitute another file. |
| No file requested and Always start blank is on | Into a new Untitled document. Skip session restore. |
| The last document has a valid draft | Into the recovered text, still marked unsaved, even if the original file is unavailable. |
| The last document was a readable file with no pending edits | Into that file, read from disk. |
| First run, blank last document, unavailable file or unusable session | Into a new Untitled document without a blocking prompt. Preserve any unresolved draft. |

Never replace newly typed text when a slow read finishes. If a file or
draft misses the automatic restore deadline, keep the blank document and
offer to open the delayed result separately. An explicit launch must leave
any skipped draft recoverable.

### Closing and recovery

M1 covers the last open document across a normal application exit.

| Action | Expected behavior |
|---|---|
| Exit with no unsaved changes | Close without prompting. Remember the active file or blank document when history is enabled. |
| Exit with unsaved edits | Persist the latest text as a session draft. Close without prompting once recovery is assured. Leave the source file untouched. |
| Draft storage fails or is disabled | Offer Save, Discard or Cancel before losing edits. A cancelled or failed save keeps the editor open with the edits intact. |
| New, Open or drop would replace unsaved work | Ask before discarding edits. Keep them available if the replacement fails or is cancelled. |
| Save a recovered draft | Protect against changes to the original file since the draft was made. Clear the draft only after a successful save or intentional discard. |

**Always start blank** clears path history and stops recording paths and
new drafts. Resolve existing unsaved work before deleting any draft.

## 3. Guiding principles

- Time the first usable edit. A visible but unresponsive window fails.
- Preserve every edit across a failed read, failed save or cancellation.
- Keep the usual shortcuts and plain text behavior predictable.
- Defer optional work such as syntax coloring when it competes with typing.
- Compare one workflow at a time. Add a feature when its benefit justifies
  its cost in startup time, complexity and memory.

## 4. Where we are

The [current build](CONTEXT.md) opens a blank document or reads a UTF-8
file given on the command line. It reads and writes on the UI thread.
It prompts on exit with unsaved changes and has no session recovery or
saved display settings. The [historical baseline](performance/M1-baseline.md)
measured Damn Simple Notepad. FerricPad needs its own first-input and
shutdown measurements.

See [Tasks](TASKS.md) for the next checks and implementation order.

### Reference editors

The primary comparisons are Windows Notepad, Notepad++ and Kate. The other
projects supply specific workflows to try. Each link is a project or vendor
reference. Features vary by version, particularly Windows Insider previews.
The list is a working comparison set, not a claim of complete market coverage.

| Editor | What to compare with FerricPad |
|---|---|
| [Windows Notepad, classic](https://support.microsoft.com/en-us/windows/apps/help-in-notepad) | Blank launch, familiar menus, F5, `.LOG` timestamps, page headers and footers. |
| [Windows 10 Notepad](https://blogs.windows.com/windows-insider/2018/07/11/announcing-windows-10-insider-preview-build-17713/) | Wrap-around search, zoom, line and column display, large-file responsiveness. |
| [Windows 11 Notepad](https://blogs.windows.com/windows-insider/2023/08/31/new-updates-for-snipping-tool-and-notepad-for-windows-insiders/) | [Tabs](https://blogs.windows.com/windows-insider/2023/01/19/tabs-in-notepad-begins-rolling-out-to-windows-insiders/), session restore, unsaved edits and starting fresh. |
| [Notepad++](https://github.com/notepad-plus-plus/npp-usermanual/tree/master/content/docs) | [Session and backup settings](https://github.com/notepad-plus-plus/npp-usermanual/blob/master/content/docs/preferences.md), [editing](https://github.com/notepad-plus-plus/npp-usermanual/blob/master/content/docs/editing.md), [search](https://github.com/notepad-plus-plus/npp-usermanual/blob/master/content/docs/searching.md) and [macros](https://github.com/notepad-plus-plus/npp-usermanual/blob/master/content/docs/macros.md). |
| [Notepad2](https://www.flos-freeware.ch/notepad2.html) | Time to open a single source file and start typing. |
| [Notepad3](https://github.com/rizonesoft/Notepad3) | Highlighting and navigation in a small Windows editor. |
| [Notepad4](https://github.com/zufuliu/notepad4) | Code folding, completion and browsing nearby files. |
| [Notepad Next](https://github.com/dail8859/NotepadNext) | Familiarity for a Notepad++ user switching editors. |
| [Notepads](https://github.com/0x7c13/Notepads) | A minimal Windows interface with tabs and draft recovery. |
| [AkelPad](https://akelpad.sourceforge.net/en/index.php) | Single-document and multi-document editing. |
| [EditPad Lite](https://www.editpadlite.com/) | Search across open documents, Unicode handling and portability. |
| [TextPad](https://forums.textpad.com/viewtopic.php?t=13616) | Assigning shortcuts to repeated edits. |
| [EmEditor](https://www.emeditor.com/) | Opening huge files, filtering logs and editing CSV data. |
| [UltraEdit](https://www.ultraedit.com/products/ultraedit/) | Column selection, large files and comparing files. |
| [Sublime Text](https://www.sublimetext.com/) | Jumping between files, split panes and simultaneous edits. |
| [Visual Studio Code](https://code.visualstudio.com/docs/editing/codebasics) | Multiple cursors, folder search and preserving edits across restarts. |
| [Kate](https://kate-editor.org/about-kate/) | Split views, sessions and document navigation. |
| [SciTE](https://www.scintilla.org/SciTE.html) | Scintilla editing behavior and compact source editing. |
| [PSPad](https://www.pspad.com/en/) | Syntax support, hex inspection and localized menus. |
| [EditPlus](https://www.editplus.com/) | Editing files on remote systems. |
| [BareTail](https://www.baremetalsoft.com/baretail/) | Following a growing log while keeping scrolling responsive. |

## 5. Milestones

### M1. Start typing immediately

1. Measure the current Release build with an empty document and local files.
   Compare equivalent launches with Windows Notepad and Notepad++.
2. Trace startup overhead, focus the editor and defer optional work.
3. Implement the startup rules and safe draft recovery on exit. Protect
   unsaved text on file drop and failed Save As.

**Done when** the startup and exit checks pass, the first character appears
without a click and delayed reads lose zero edits. Publish before and after
median and 95th percentile times using the [same procedure](TOOLS.md#2-measuring-speed).
Investigate any slowdown on the existing blank launch before shipping.

### M2. Handle everyday files reliably

Fix Go To and literal replacement. Preserve encoding and line endings.
Detect conflicting disk changes. Keep typing and scrolling responsive in
large plain text files and highlighted logs.

**Done when** the file fixtures round-trip, cancel and error tests preserve
edits, and changes have measured results for open, type, scroll, find and
save. Repeat M1 for every change to the loading path.

### M3. Make common edits faster

Evaluate recent files, find previous, whole words, line numbers, more
shortcuts and better status information. Use the feature index to select
small changes that save keystrokes.

**Done when** each selected workflow passes keyboard-only checks and retains
M1 performance. Keep unselected features in the comparison list.

### M4. Evaluate advanced workflows

Evaluate tabs, multi-document sessions, split views and crash recovery
individually. Measure the cost with each feature enabled and disabled.

**Done when** each prototype has a recorded adopt or defer decision, with a
user scenario, timing results and data protection checks.

## 6. Release mapping

| Review point | Scope | Evidence |
|---|---|---|
| First startup candidate | M1 | Startup, exit and recovery checks plus baseline comparison |
| File handling candidate | M2 | Round-trip fixtures and large-file results |
| Follow-up releases | Selected M3 and M4 work | Keyboard checks and repeat of startup measurements |

Assign dates and versions when preparing a release.

## 7. Feature index

IDs are stable. **Built** means present in source, pending on-screen checks.
**Partial** names a gap. **Planned** means scheduled work. **Candidate**
means a comparison idea awaiting a decision. **Deferred** has no scheduled
implementation. Milestones for candidates indicate when to evaluate them.

### Speed and direct editing

| ID | Feature | Milestone | FerricPad status |
|---|---|---|---|
| F-01 | Cold and warm time to first visible input | M1 | Planned. Baseline first. |
| F-02 | Start directly in an editable Untitled document | M1 | Partial. Blank launch exists. Confirm focus and first key. |
| F-03 | Open a file supplied by Explorer or command line | M1 | Partial. The first argument is read synchronously. Verify focus and handle failures without blocking. |
| F-04 | Resume the last open document or start blank | M1 | Planned. Include drafts from F-32. |
| F-05 | Always start blank setting | M1 | Planned |
| F-06 | Keep typing and scrolling smooth during highlighting | M2 | Planned. Measure plain text before adding highlighting. |
| F-07 | Responsive open, find and save on large files and long lines | M2 | Planned. Measure size and memory limits. |
| F-08 | Low idle CPU, memory use and quick shutdown | M1 | Planned measurements |

### Windows Notepad essentials

| ID | Feature | Milestone | FerricPad status |
|---|---|---|---|
| F-09 | New, Open, Save, Save As and exit | M1 | Partial. Modified documents still prompt on exit. Verify V3 and V5. |
| F-10 | Drag a file onto the window | M1 | Planned. Route drops through the same checks as Open (B1). |
| F-11 | Undo, cut, copy, paste and select all | Current | Partial. Undo menu action is a placeholder. |
| F-12 | Redo, delete command and multiple undo steps | M3 | Partial. Delete is wired. Verify native undo and redo. |
| F-13 | Find next, wrap around and match case | Current | Partial. Forward case-sensitive literal search only. |
| F-14 | Replace one or all literal matches | M2 | Planned. Replace opens a placeholder. |
| F-15 | Find previous, whole words, selected text and search history | M3 | Candidate |
| F-16 | Go to a logical line | M2 | Planned. Go To opens a placeholder. |
| F-17 | F5 at caret and automatic `.LOG` timestamps | M3 | Partial. Menu inserts Unix time at the caret. |
| F-18 | Font, word wrap, zoom and status bar | Current | Built |
| F-19 | Line, column, zoom, encoding, character and selection counts | M3 | Partial. Encoding label is fixed and counts are absent. |
| F-20 | Page setup, preview, print and custom headers and footers | M3 | Partial. Print requests one page. Setup choices are discarded. |
| F-21 | Dark mode, smooth scrolling and remembered display settings | Current | Partial. Windows theme is read on launch. No saved settings. |
| F-22 | Follow system theme, high contrast, keyboard access, screen readers and DPI changes | M3 | Candidate for accessibility checks and fixes |
| F-23 | Read and preserve UTF-8, BOM choice, UTF-16 and CRLF/LF/CR endings | M2 | Partial. UTF-8 only. Test byte preservation through the editor. |
| F-24 | Legacy code pages, explicit encoding conversion and right-to-left text | M3 | Candidate |
| F-25 | Recent files, clear history, new window and reopen closed file | M3 | Candidate |
| F-26 | [Explorer context menu](https://blogs.windows.com/windows-insider/2023/12/07/announcing-windows-11-insider-preview-build-23601-dev-channel/), file associations and Open With | M3 | Candidate beyond path handling |
| F-27 | [Spellcheck and autocorrect](https://blogs.windows.com/windows-insider/2024/03/21/spellcheck-in-notepad-begins-rolling-out-to-windows-insiders/) | M4 | Candidate |
| F-28 | [Markdown source and formatted view](https://blogs.windows.com/windows-insider/2025/05/30/text-formatting-in-notepad-begin-rolling-out-to-windows-insiders/) with lists, links, headings and [tables](https://blogs.windows.com/windows-insider/2025/11/21/notepad-update-begins-rolling-out-to-windows-insiders/) | M4 | Candidate |
| F-29 | Web search, [AI writing, rewriting and summaries](https://blogs.windows.com/windows-insider/2025/09/17/paint-snipping-tool-and-notepad-app-updates-begin-rolling-out-to-windows-insiders/) | — | Deferred. Consider privacy and startup cost first. |

### Notepad++ and other editor workflows

| ID | Feature | Milestone | FerricPad status |
|---|---|---|---|
| F-30 | Tabs, reorder, pin, detach, switch, Save All and Close Others | M4 | Candidate |
| F-31 | Restore multiple files, caret positions, selections and scroll offsets | M4 | Candidate |
| F-32 | Preserve unsaved work across exit and relaunch | M1 | Planned for named and untitled documents. Periodic snapshots, crash recovery and backup copies remain M4 candidates. |
| F-33 | Detect external changes, reload safely and protect read-only files | M2 | Planned |
| F-34 | Split view, clone a document and synchronize scrolling | M4 | Candidate |
| F-35 | Line numbers, current line, visible whitespace, indentation guides and end marks | M3 | Candidate |
| F-36 | Highlight logs and configuration files | M2 | Planned. Measure impact before enabling. |
| F-37 | Language detection, custom syntax, themes and style editor | M4 | Candidate |
| F-38 | Folding, matching brackets, auto-pairs, indentation and completion | M4 | Candidate |
| F-39 | Comment lines, change case, trim, sort, deduplicate, move and duplicate lines | M3 | Candidate |
| F-40 | Convert tabs and spaces, customize tab width and line endings | M3 | Candidate |
| F-41 | Rectangular selection, column insertion and multiple cursors | M4 | Candidate |
| F-42 | Escaped text, regex, capture groups, counts and search in selection | M4 | Candidate |
| F-43 | Find in files, filter folders, show results and replace across files | M4 | Candidate |
| F-44 | Bookmarks, mark matches, jump between results and copy matching lines | M3 | Candidate |
| F-45 | Document list, minimap, function list, project tree and quick file switcher | M4 | Candidate |
| F-46 | Follow growing logs, filter lines and pause live updates | M4 | Candidate |
| F-47 | Compare files, navigate changes and merge selected lines | M4 | Candidate |
| F-48 | Record and replay macros, remap keys and expand snippets | M4 | Candidate |
| F-49 | Portable builds, localization, distraction-free mode and always on top | M4 | Candidate |
| F-50 | CSV columns, large-file viewing and hex inspection | M4 | Candidate |
| F-51 | Plugins, plugin management, scripting and external commands | — | Deferred pending security and startup review |
| F-52 | Remote file editing, cloud sync and shared workspaces | — | Deferred pending a concrete need |

## 8. Open questions

- **Speed targets.** Which reference machine and absolute thresholds should
  govern releases? Measure M1 first. Use matched comparisons until then.
- **Large files.** At what size should FerricPad defer highlighting? Use the first
  repeatable increase in input latency to guide the threshold.
- **Draft storage.** Where should drafts live, how should they be protected
  and how can users recover drafts skipped during launch? Define retention
  and cleanup for interrupted writes and multiple running instances.

## 9. Risks

| Risk | Check |
|---|---|
| A slow or disconnected drive stalls startup. | Simulate delayed reads. Bound automatic reopen and leave typing intact. |
| Session data exposes private names or text. | Test blank mode and cleanup. Keep paths and draft contents out of logs. |
| An older draft overwrites newer work. | Test interrupted writes, concurrent windows and external edits before saving a recovered draft. |
| Recoloring or restore steals focus. | Type during startup and again after the highlighting delay. Verify both characters. |
| Speed comparisons reward doing less work. | Compare the same file, settings and visible outcome. Record skipped work. |
| Additional editor tools slow down a blank launch. | Repeat the M1 measurements for each candidate. |
