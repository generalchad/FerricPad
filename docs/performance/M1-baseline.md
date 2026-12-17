# Historical M1 baseline for Damn Simple Notepad

> These results belong to the earlier Windows Forms application. FerricPad
> needs [its own measurements](../TOOLS.md). The 500 ms proposal below
> remains a hypothesis for the Rust build.

Measured on the unchanged baseline commit on 2026-12-17. Per-trial data is
in [M1-baseline.csv](M1-baseline.csv). No application sources were changed
for this measurement.

## Setup and environment

- **Git revision:** `2234504b9bef35386396a538982a37e2615eec93` (About says
  `0.0.1`).
- **Build:** Release publish with `--self-contained false`.
- **SDK / runtime:** .NET SDK 10.0.405, .NET Desktop Runtime 10.0.16 (x64).
- **Executable:** `DamnSimple_WindowsNotepad.exe`, 185,856 bytes, SHA-256
  `479074BE4244864B6FF13B1A30053DCF526C54A306DC28AC404D2FEED49D13C3`.
- **OS:** Microsoft Windows 11 Business 10.0.26300 (Build 26300).
- **CPU:** AMD Ryzen 7 5800X3D 8-Core Processor (8 cores / 16 logical
  processors).
- **RAM:** 63.93 GB.
- **Storage:** WDC WDS100T2B0C-00PXH0 (NVMe SSD).
- **Power mode:** Balanced.
- **Display:** AMD Radeon RX 9070 XT at 100 Hz.
- **Reference editors:**
  - Notepad++ 8.9.9.1 launched isolated with
    `-nosession -noPlugin -multiInst -settingsDir="<LAB>\npp-profile"`.
  - Windows Notepad 11.2609.11.0 (system `notepad.exe` 10.0.26100.8457):
    unavailable in the current user account because it auto-restores the
    active user session and lacks a CLI profile-isolation flag. It requires
    a separate disposable Windows account and remains an explicit follow-up.

## Fixtures

UTF-8 without BOM, stored in the isolated `<LAB>\fixtures` directory:

| File | Size | SHA-256 |
|---|---|---|
| `sample notes.txt` | 13 bytes | `7F31E83636F2B8014C2F6E785BD0CD1DDE53598F0EB8D6A38237C10DE6949994` |
| `sample.log` | 10,750,000 bytes (250,000 CRLF log lines) | `3AB1E3147BF93148788F8D2579F1334635469F1458142FD9A0255A84E7667555` |
| `long.txt` | 1,048,576 bytes (1 MiB single line) | `8F990BA0B577B51CF009EA049368C16BBDA1B21E1B93BE07A824758BB253C39B` |
| `sample-search.log` | 10,750,050 bytes (`sample.log` plus a unique final line `DSN_UNIQUE_FINAL_MARKER`) | `9F1BCF2735C5D8C4E40D97C7DC41B37802B286DC6B4DD6C3A7A0095FFFEA8015` |

## Methodology

- Runs were outside the debugger. Timing used a high-resolution `Stopwatch`
  with Win32 `SendInput`, `SendMessageTimeout` (`SMTO_ABORTIFHUNG`, 200 ms)
  and `EM_GETSEL`/`WM_GETTEXT` verification, plus a 650 ms post-key settle
  check (beyond the 500 ms highlighting debounce) to confirm marker
  retention.
- `cold_session` means the first launch in the current Windows session, not
  a post-reboot launch. A true post-reboot cold measurement remains an
  explicit follow-up.
- Open latency separates OpenFileDialog selection from load plus first-key
  latency: the path is set in the dialog and verified, then the timer starts
  on Enter confirmation and ends after the loaded text and accepted `Z`
  keystroke are confirmed.

## Measured summary

Values match [M1-baseline.csv](M1-baseline.csv).

### Launch and explicit open

| Editor / revision | Scenario and file | Cold or warm | Successes / attempts | Median ms | p95 ms | Notes |
|---|---|---|---|---|---|---|
| DSN 0.0.1-2234504 | `blank_launch`, 0 B | cold_session | 1/1 | 344.29 | 344.29 | `win_appear_ms=318.25`; marker retained 1/1 |
| DSN 0.0.1-2234504 | `blank_launch`, 0 B | warm | 20/20 | 282.40 | 294.90 | min 278.03, max 298.23; first trial `win_appear_ms=246.26`; marker retained 20/20 |
| Notepad++ 8.9.9.1 | `blank_launch`, 0 B | cold_session | 1/1 | 780.24 | 780.24 | `win_appear_ms=698.49`; marker retained 1/1 |
| Notepad++ 8.9.9.1 | `blank_launch`, 0 B | warm | 20/20 | 379.38 | 392.10 | min 365.95, max 394.49; first trial `win_appear_ms=334.61`; marker retained 20/20 |
| Notepad++ 8.9.9.1 | `explicit_open_small`, 13 B | cold_session | 1/1 | 377.56 | 377.56 | `win_appear_ms=320.39`; marker retained 1/1 |
| Notepad++ 8.9.9.1 | `explicit_open_small`, 13 B | warm | 20/20 | 374.20 | 386.78 | min 366.69, max 402.69; first trial `win_appear_ms=325.96`; marker retained 20/20 |
| DSN 0.0.1-2234504 | `explicit_open_small`, 13 B | n/a | 0/1 | - | - | `unsupported_in_baseline`: `Program.Main` ignores CLI file arguments |
| Windows Notepad 11.2609.11.0 | `blank_launch` and `explicit_open_small` | n/a | 0/1 each | - | - | `unavailable_without_disposable_account` |

### DSN open, typing, scroll, find and save

All rows are warm runs on the baseline executable.

| Scenario | File | Successes / attempts | Median ms | p95 ms | Notes |
|---|---|---|---|---|---|
| `open_small_hl_on` | 13 B | 20/20 | 171.42 | 186.37 | min 161.48, max 722.19; marker retained 20/20 |
| `open_long_hl_on` | 1,048,576 B | 5/5 | 382.05 | 386.40 | min 377.37, max 386.40; marker retained 5/5 |
| `open_long_hl_off` | 1,048,576 B | 5/5 | 379.86 | 391.02 | min 371.14, max 391.02; marker retained 5/5 |
| `open_log_hl_off` | 10,750,000 B | 5/5 | 1898.40 | 1948.47 | min 1842.86, max 1948.47; marker retained 5/5 |
| `open_log_hl_on` | 10,750,000 B | 0/2 | - | - | `timeout_gt_15000ms_ui_hang`; also observed a >60,279 ms probe hang in UI thread `ApplySyntaxHighlighting` |
| `type_after_delay_small_hl_on` | 13 B | 3/3 | 4.77 | 5.46 | marker retained 3/3 |
| `type_after_delay_log_hl_off` | 10,750,000 B | 3/3 | 59.48 | 59.90 | marker retained 3/3 |
| `scroll_20_pagedown_log_hl_off` | 10,750,000 B | 3/3 | 230.73 | 230.89 | marker retained 3/3 |
| `find_final_marker_log_hl_off` | 10,750,050 B | 3/3 | 824.83 | 826.89 | marker retained 3/3 |
| `save_ctrl_s_log_hl_off` | 10,750,000 B input | 3/3 | 77.50 | 77.50 | min 76.11, max 77.50 |

The save test observed an output file of 10,500,003 bytes on disk:
RichTextBox normalized CRLF to LF and `Encoding.UTF8` wrote a 3-byte BOM
(SHA-256
`25818A0AB2A5CDE3B7106CE67308C4F282093DDBC1D0B046713895CF98DF8680`).

### DSN resource and close-to-exit

| Scenario | Peak working set | 30 s idle CPU | Close-to-exit |
|---|---|---|---|
| Blank DSN | 60.53 MB | 0.0000% | 53.96 ms |
| `sample.log` (highlighting off) | 327.23 MB | 0.0000% | 172.92 ms |

## V1 on-screen check results

Run against an isolated fresh profile copy on the same baseline build.

- Launch without a click: initial focus was on the `RICHEDIT50W` control in
  the target PID. Typing `abc` produced exact text `abc` and title
  `Untitled - Notepad*`.
- Ctrl+S saved `abc` to a scratch file and cleared the dirty marker
  (`v1-scratch.txt - Notepad`).
- Typing `d` then triggering Close showed the Save prompt (`Notepad`);
  Cancel kept the window open. Observed text was `dabc` because baseline
  `FileSaveAs` called `OpenFile(_filePath)`, which reloaded the text and
  reset the caret to index 0 (tracked in B2).
- Ctrl+O discarded dirty text (`n`) and opened `sample notes.txt` with text
  `café\r\n東京\r\n` and title `sample notes.txt - Notepad`.
- Toggled Word Wrap (On to Off), Syntax Highlighting (On to Off) and Dark
  Mode (Off to On); closed cleanly; `settings.bin` was created; relaunch
  confirmed all three settings persisted.

## Proposed automatic reopen deadline for S3b

Use **500 ms** for automatic reopen. The warm small-file open median is
171.42 ms and p95 is 186.37 ms, including dialog teardown and RichEdit
assignment. 500 ms gives about 2.7x headroom over the warm p95 and covers
warm local files up to about 1 MiB (about 382 ms) on NVMe while cutting off
stalled or offline paths under half a second.

## Explicit follow-ups

- Measure a true post-reboot cold launch.
- Compare Windows Notepad in an isolated disposable Windows account.
- Improve large log highlighting responsiveness (deferred to P2 / M2).
