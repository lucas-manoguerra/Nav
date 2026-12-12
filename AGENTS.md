# Nav engineering instructions

These rules apply to every agent and contributor working in this repository.

## Product direction

Nav is intended to grow into a complete modern terminal application. Keep the first usable milestone small; do not implement future product features before they are needed.

## Non-negotiable engineering principles

1. Separation of responsibilities.
2. Modularity without premature fragmentation.
3. Extensibility through Nav-owned interfaces.
4. Optimization based on measurements.
5. Testability at unit, integration, UI, and platform levels.

## Architecture boundaries

- nav-core owns pure domain types and must not depend on GPUI, operating-system handles, or Alacritty.
- nav-terminal owns session orchestration, process lifecycle, PTY integration, and terminal-engine adapters.
- nav-desktop owns GPUI, input/focus, clipboard, layout, and rendering.
- Alacritty types remain private to nav-terminal.
- Blocking process I/O, parsing, waits, and filesystem access must not block the GPUI UI thread.
- Do not add crates or infrastructure without a clear need.

## Engineering workflow

- Never commit directly to main.
- Use one focused branch and one PR per objective.
- Use GitHub Issues for work that benefits from public tracking.
- Follow Conventional Commits.
- For behavior changes, use test-driven development: write a failing test, observe the expected failure, implement, and verify green.
- Add a regression test for every bug fix.
- Do not claim a test, build, or platform is verified unless the command actually ran and its output was checked.
- Keep the repository buildable after each merged objective.

## Required local checks

- cargo fmt --all -- --check
- cargo clippy --workspace --all-targets --all-features -- -D warnings
- cargo test --workspace
- cargo check --workspace

## Dependencies

- Keep GPUI and gpui_platform versions aligned.
- Keep exact GPUI and Alacritty pins intentional and update them through reviewed PRs.
- Do not expose third-party engine types in Nav-owned public APIs.
- Do not introduce a second terminal parser, renderer, or async runtime without a documented and measured need.
