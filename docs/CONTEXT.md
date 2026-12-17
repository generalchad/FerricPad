# How FerricPad works

[The roadmap](ROADMAP.md) describes intended behavior. This page describes
the current Windows build.

## From launch to editing

[main.rs](../src/main.rs) sets up FLTK, reads the Windows theme and creates
one editor with a UTF-8 text buffer. With no argument it opens Untitled.
The first command-line argument can supply an existing file. A missing
path currently leaves the document blank. Reading an existing but
unreadable file can display a blocking error. Reads and saves are synchronous.

`NotepadState` keeps the font, zoom, wrapping and status bar choices for the
current window. They reset at exit. There is no stored path, draft recovery
or Always start blank preference yet. These are
[M1 goals](ROADMAP.md#closing-and-recovery).

## File safety

`Document` tracks the path and unsaved flag. New, Open and Quit check
for unsaved changes. Cancelling or failing a requested save stops that
operation. A successful open or save clears the asterisk in the title.
The editor ignores selection-only updates and suppresses dirty notifications
when replacing the buffer during New or Open.

The file helpers read UTF-8 and write directly to the destination. The
in-memory document keeps its identity on failure. A write interrupted after
truncation can still damage the destination. Use scratch copies for testing.
Encoding conversion, conflict detection and atomic replacement are pending.

## Editing limits

Find searches forward from the caret for a case-sensitive literal and uses
UTF-8 byte offsets. Undo, Replace and Go To menu commands still show
placeholders. Time/Date inserts a Unix timestamp. The status bar shows
zoom and a fixed UTF-8 label. Page Setup does not apply its choices and
Print requests a single page. See the [on-screen checks](TASKS.md#on-screen-checks)
for behavior that still needs desktop verification.
