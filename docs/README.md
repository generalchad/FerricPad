# FerricPad documentation

FerricPad continues the work of [Damn Simple Notepad](https://github.com/generalchad/DamnSimple_WindowsNotepad).
Speed comes first, from the first visible keystroke through editing and
shutdown. The [session plan](ROADMAP.md#closing-and-recovery) explains
when FerricPad should restore unsaved text and when it should ask to save.

| Question | Guide |
|---|---|
| How do I build and run it? | [Getting started](../README.md) |
| What works in the Rust version today? | [Current behavior and constraints](CONTEXT.md) |
| Which document should open at launch? | [Startup rules](ROADMAP.md#startup-rules) |
| Which product decisions carry forward? | [Roadmap and feature index](ROADMAP.md) |
| What should I work on next? | [Tasks and acceptance checks](TASKS.md) |
| How do I check a change? | [Engineering and SonarQube](ENGINEERING.md) |
| How do I measure first input? | [Fixtures and timing](TOOLS.md) |
| What did the predecessor measure? | [Historical M1 baseline](performance/M1-baseline.md) |

## Attribution

Damn Simple Notepad, copyright 2025 GenChadT. The product plan, testing
procedures and performance records under `docs/` are copied or adapted
from that project's documentation under the [GNU GPL version 3](LICENSE.txt).
The December 17, 2026 adaptation updates the implementation status, build
steps and verification plan for Rust and FLTK. Historical measurements
remain attributed to the original programs.
