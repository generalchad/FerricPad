# Measuring FerricPad

## 1. Scratch files

Build with `cargo build --release --locked`. Make a fresh temporary folder
for each series. Use UTF-8 without BOM and record byte sizes and hashes.

| Fixture | Contents |
|---|---|
| `sample notes.txt` | Two LF-terminated lines containing `café` and `東京` |
| `sample.log` | 250,000 copies of `2026-01-01 12:00:00 INFO sample log entry` followed by CRLF |
| `long.txt` | 1,048,576 lowercase `x` characters on one line |
| Search copy | Append a unique final marker to a copy of the log |

Use only generated files. Save each edit to a fresh copy. Compare unchanged
copies with `Get-FileHash`. Keep personal paths out of reports. The
[earlier baseline](performance/M1-baseline.md) lists the original fixtures.

## 2. Measuring speed

### What counts

**Startup latency** runs from process start to the first visible character
entered in the intended document. Record window appearance separately.
A window that takes focus late, drops text or replaces it after a slow load
fails the run. Log the failure even if the window appeared quickly.

**Open latency** runs from confirming Open to the first accepted edit in the
loaded file. Keep that series separate from launch measurements.

### Reproducible comparison

1. Record the Git commit, Release build type, Rust toolchain, Windows build,
   CPU, RAM, drive, power mode, display refresh rate and editor versions.
   Use local disposable files. Record sizes, encoding, line lengths, wrap,
   highlighting, restore settings and whether an existing process was reused.
2. Compare FerricPad, Windows Notepad and Notepad++ on the same machine outside
   the debugger. Time the executable directly. Exclude build and CLI
   overhead. Close all test instances between process launches without
   disturbing other users' sessions.
3. Separate a first launch after reboot from warm relaunches. Record each
   cold run separately. For warm runs use at least 20 trials per scenario.
   Rotate editor order. Use the same timing source and input method.
4. Test blank launch, explicit small-file open, last-file reopen, a missing
   file and restoration of both named and untitled drafts. Use an isolated
   test profile for session tests. Mark unsupported cases as unavailable.
   Run the log and long-line cases separately with highlighting on and off.
5. Use a process-start trace and timestamped UI automation or a synchronized
   screen recording. Send a unique marker to the foreground test window as
   soon as it appears, without clicking. Check again after loading and
   coloring settle. Never send keys to an unrelated foreground window.
   Report timing resolution and input delay. Manual stopwatch results are
   estimates. `WaitForInputIdle` alone cannot confirm an edit.
6. For each warm series sort successful durations. Report the median and
   nearest-rank p95 (rank `ceiling(0.95 × count)`), successful trials and
   failures. Keep raw values. Repeat before and after under matching
   conditions. Investigate slow runs and record any setup changes.

### Editing and resource checks

Measure key-to-paint latency during a burst of typing and after a pause.
Scroll through the same region, find the final occurrence of a marker,
save a copy and verify the text. Record elapsed time for each operation,
peak working set, CPU during 30 seconds idle and time from Close to process
exit. Time clean exits and exits that write a draft separately. Relaunch
after each draft trial and verify the last edit survived and the source
file hash stayed unchanged. Count lost edits as failures. Use identical
contents on each run.

### Result template

| Revision or editor version | Scenario and file | Cold or warm | Successes / attempts | Median ms | p95 ms | First key retained | Notes |
|---|---|---|---|---|---|---|---|
| Record per run group | Include file bytes | Separate series | Include failures | Measured | Measured | Check after load | Link raw timings and setup |
