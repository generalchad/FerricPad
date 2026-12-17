# FerricPad work plan

The [roadmap](ROADMAP.md) defines the launch order and milestones. The IDs
below follow the predecessor’s backlog. Its completed checks need new
evidence for this executable. Use [scratch files](TOOLS.md) throughout.

## M1 · Start typing immediately

- [ ] **P1 and V1.** Record a Release baseline and check first input, Save,
  Cancel, Open, word wrap, zoom and theme on the Windows desktop. Include
  the exact revision and keep the raw timings.
- [ ] **S3c.** Trace launch and defer costly optional work. Measure the
  theme query, window creation and file read separately before changing them.
- [ ] **B2.** Verify Save As cancellation, locked files and interrupted
  writes. Preserve the original file on disk as well as the in-memory
  buffer. Check the selection, caret, title and next Save destination.
- [ ] **B1.** Handle a file drop through the same prompt and read path as
  Open. Ignore empty or non-file drops. Consider only the first file.
  Check that native text drops cannot bypass this policy.
- [ ] **S1.** Test [startup](ROADMAP.md#startup-rules) and
  [exit decisions](ROADMAP.md#closing-and-recovery) without a window.
  Cover explicit paths, drafts, blank mode, unavailable drives, invalid
  settings and failed draft writes.
- [ ] **S2a and S2b.** Remember the active document at exit, including a
  blank Untitled. Persist Always start blank. When enabled, clear path
  history and stop recording paths and drafts. Protect unresolved drafts.
- [ ] **S2c.** Preserve named and untitled drafts separately from source
  files. Check that the latest edit is recoverable before skipping the
  exit prompt. Test interrupted writes and concurrent windows. Protect
  externally changed files when saving recovered text.
- [ ] **S3a.** Focus the editor on launch. Handle missing or unreadable
  explicit paths with a nonmodal notice. Check relative and Unicode paths.
- [ ] **S3b and S3d.** Bound automatic reopen using FerricPad measurements.
  Use a controlled reader to test late results after typing, New, Open,
  timeout and Close. Apply results only to the original untouched document.
- [ ] **S4.** Repeat P1 after V2, V3 and V5. Publish median and p95 for
  first input and shutdown, including failure counts. Investigate any
  blank-start regression or lost first input.

## M2 · Everyday editing

- [ ] **E1.** Go To jumps to a one-based logical line with wrapping on or off.
- [ ] **E2.** Implement literal Replace and Replace All. Exercise dollar
  signs, backslashes, multiline text, empty terms and Undo.
- [ ] **E3.** Compare saved bytes for UTF-8 with and without BOM, UTF-16,
  CRLF, LF, CR, mixed endings and a final line without a newline.
- [ ] **E4.** Detect external edits, removal and read-only destinations.
  Offer a safe choice before overwriting changed files.
- [ ] **P2.** Measure large logs and long lines. Bound any future syntax
  coloring and reject results that belong to an older revision.

## On-screen checks

These are acceptance tests. Record the actual result separately. Create
two distinct readable scratch files A and B, and a missing or unreadable
path C. For V2 type a marker as soon as the window appears without
clicking. Type a second marker after the read settles. For V3 edit A first.

### V2 launch matrix

| Requested | Stored state | Expected active document and focus |
|---|---|---|
| None | First run or corrupt history | Untitled, ready to type |
| None | Reopen A | A with original text intact |
| None | Blank Untitled after working on A | Untitled, without reopening A |
| None | Modified A or untitled draft | Exact draft text with the unsaved marker |
| None | Draft for unavailable C | Recovered edits, still unsaved |
| None | Corrupt draft | Untitled, with the draft preserved for recovery |
| None | Always start blank, stale A | Untitled, no attempt to open A |
| B | Reopen A | B, regardless of A |
| B | Unsaved draft of A | B opens and the skipped draft remains recoverable |
| B | Always start blank | B, no history recorded |
| C | Reopen A | Untitled with a nonmodal failure notice, never A |
| None | Reopen C | Untitled with no blocking prompt |
| None | Reopen A with a simulated read beyond the deadline | Untitled keeps both keys after the late completion |
| None | Draft read exceeds the deadline | Untitled keeps both keys and the draft can open separately |
| B with spaces and Unicode | Relative path from the launch folder | The requested B with its complete filename |

Also force a late completion after New, after opening B and after closing
the window. Verify no stale data, error dialog or lingering process. Run
the simulated cases with S3d's controlled reader if a local delay cannot
be reproduced on the desktop.

### V3 replacement matrix

| Action | Expected result |
|---|---|
| Cancel the dirty prompt | A remains dirty and unchanged. |
| Choose Yes and cancel Save As | Original buffer stays dirty. No second file opens. |
| Choose Yes with a locked save destination | One error, original path and dirty text retained, destination unchanged. |
| Choose Yes and save successfully | Saved text is on disk. B opens clean. |
| Choose No and open B | B opens clean. A on disk retains its prior contents. |
| Choose No and try an unreadable file | Read fails. Original edits remain available. |
| Drop B and C together | Only B is considered. The dirty prompt appears once. |

Repeat the locked-target case from File → Save As and from the fallback
exit prompt in V5. Release the lock and retry. Check that a successful Save does
not reopen the file or reset the selection.

### V4 print and layout

Use a virtual printer and scratch output. Check orientation, margins,
wrapping, clipping and multi-page text at several display scales. Cancel
the dialog and verify that focus and unsaved text survive.

### V5 exit and recovery

Exercise both the window close button and File → Exit. Relaunch without
arguments unless specified. Compare the source file bytes and recovered
text, including the last keystroke before exit.

| Action | Expected result |
|---|---|
| Exit with clean A | No prompt. Relaunch reads A from disk. |
| Edit A or Untitled and exit | No prompt after draft storage succeeds. Relaunch restores the unsaved text. A on disk is unchanged. |
| Change A externally before restoring its draft | Restore the draft. Saving requires a choice before overwriting the external changes. |
| Block draft storage or enable Always start blank, then exit with edits | Offer Save, Discard or Cancel. Cancel or a failed save keeps the edits in the window. |
| Save a restored draft, then relaunch | The saved file opens clean. The old draft does not reappear. |
| Explicitly discard a draft and exit | Discarded edits do not return on relaunch. |
| Enable Always start blank with a pending draft | Resolve the draft before deletion. Subsequent launches skip history and create no new drafts. |
