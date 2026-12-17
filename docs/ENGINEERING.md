# Engineering and verification

## Local checks

Use the [Windows build instructions](../README.md) and run these checks
from the repository root in PowerShell.

```powershell
rustup component add rustfmt clippy llvm-tools-preview
cargo fmt --all -- --check
cargo clippy --locked --all-targets -- -D warnings
cargo test --locked --all-targets
cargo build --locked --release
```

[The unit tests](../src/tests.rs) exercise document state, file errors,
UTF-8 search and change notifications without opening a window. For UI
work, use [disposable files](TOOLS.md) and the [manual test plan](TASKS.md).
Record any lost input, change of focus, selection or scroll position.
Repeat editing checks with wrapping enabled and disabled.

## Design rules

- Keep launch choices, decoding and save outcomes testable without a window.
  Distinguish cancellation from failure. Change document identity only on success.
- Use the same protections wherever one document can replace another.
  Keep the previous path, dirty state, text and selection available on failure.
- Keep FLTK widget access on the UI thread. Check the active document and
  revision before applying delayed work. A late read must never erase typing.
- Measure first input, memory and packaging impact before adding dependencies.
  Keep ordinary editing usable offline. Use Release builds for timing.
- Keep behavior, tests and documentation together. Update the
  [feature index](ROADMAP.md#7-feature-index) when status changes.

## Coverage and SonarQube

Install cargo-llvm-cov once. Generate a fresh LCOV report before running
SonarScanner CLI locally.

```powershell
cargo install cargo-llvm-cov --locked
cargo llvm-cov --locked --lcov --output-path target/lcov.info
```

[Scanner settings](../sonar-project.properties) select the FerricPad project,
classify `src/tests.rs` as tests and import coverage for production code.
For an authorized Cloud scan, supply `SONAR_TOKEN` through your secret
manager, set `SONAR_HOST_URL` to `https://sonarcloud.io` and run
`sonar-scanner` from the project root. Keep credentials out of the repository.

[GitHub Actions](../.github/workflows/ci.yml) checks formatting, lint,
build and tests on Windows for pushes and pull requests. Default-branch
pushes with the `SONAR_TOKEN` Actions secret also generate coverage and
wait for the [SonarQube Cloud quality gate](https://sonarcloud.io/project/overview?id=generalchad_FerricPad).
Project access is required to view the private dashboard.
