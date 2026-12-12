# Nav 0.1 Foundation Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Deliver the first usable Nav desktop terminal: one GPUI window, one interactive native shell session, reliable terminal rendering and input, scrollback, selection, clipboard, resize, and clean process shutdown on Linux, Windows, and macOS.

**Architecture:** A three-crate Cargo workspace. `nav-core` owns pure Nav contracts; `nav-terminal` owns session orchestration and a private Alacritty adapter; `nav-desktop` owns GPUI, input/focus, clipboard, and terminal rendering. PTY I/O and terminal processing stay off the UI thread.

**Tech Stack:** Rust 1.100.1 (MSVC on Windows), GPUI 0.3.0, gpui_platform 0.3.0, alacritty_terminal 0.26.0, tracing, thiserror where useful, GitHub Actions.

**Spec:** `docs/superpowers/specs/2026-12-11-nav-architecture-design.md`

## Global Constraints

- Target operating systems: Linux (Wayland and X11), Windows, and macOS.
- Pin Rust toolchain to 1.100.1 in the repository; do not change the global Rust default.
- Pin GPUI and gpui_platform to 0.3.0 together; pin alacritty_terminal to 0.26.0.
- Keep all Alacritty types private to `nav-terminal`; keep GPUI types out of `nav-core` and `nav-terminal`.
- Do not introduce portable-pty 0.9.0, Tokio, a second renderer, or a second terminal parser in the initial implementation.
- Keep PTY I/O, process waits, and terminal parsing off the GPUI UI thread.
- Use three workspace crates initially; do not create speculative extra crates.
- Public repository: `lucas-manoguerra/Nav`; local path: `D:\Code\Nav`.
- Required gates: `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets --all-features -- -D warnings`, `cargo test --workspace`, and `cargo check --workspace`.
- CI must run on Windows, Ubuntu, and macOS. Native PTY integration tests must run on each OS, not just compile.
- Preserve the five non-negotiable principles: separation of responsibilities, modularity, extensibility, optimization, and complete testability.
- Use one focused branch and one pull request per plan task; do not commit directly to main.
- Create or link one GitHub Issue per task when it improves public tracking; every PR must reference and close its task issue.
- Merge a task PR only after local acceptance checks pass and required GitHub Actions checks are green.
- Maintain contributor-facing README, CONTRIBUTING, SECURITY, Code of Conduct, issue forms, and pull request template.

## Branch and Pull Request Workflow

| Task | Branch | Pull request |
|---|---|---|
| 1 Repository bootstrap | chore/repository-bootstrap | One PR closing Task 1 issue |
| 2 Core contracts | feat/core-contracts | One PR closing Task 2 issue |
| 3 Terminal session | feat/terminal-session | One PR closing Task 3 issue |
| 4 GPUI terminal view | feat/gpui-terminal-view | One PR closing Task 4 issue |
| 5 Reliability and performance tests | test/terminal-reliability | One PR closing Task 5 issue |
| 6 Cross-platform CI hardening | ci/cross-platform-hardening | One PR closing Task 6 issue |

For each task: create or update its issue, branch from the latest main, implement and verify locally, push the branch, open one PR using the repository template, wait for required CI, merge only when green, then update the local main checkout before beginning the next task.

## Review Focus

- PTY child exits or fails to launch: report a Nav-owned error/event and never hang or crash the UI.
- Large output bursts: coalesce updates, bound scrollback, and keep UI responsiveness.
- Window resize during active output: synchronize grid and PTY dimensions without corrupting terminal state.
- Unicode wide/combining characters and ANSI cursor/erase operations: preserve terminal cell semantics.
- Closing the window while the child is active: terminate/reap the child and release worker resources.

---

### Task 1: Repository bootstrap and reproducible toolchain

**Files:**
- Create: `Cargo.toml` (virtual workspace and workspace dependency policy)
- Create: `rust-toolchain.toml`
- Create: `rustfmt.toml`, `.editorconfig`, `.gitignore`
- Create: `README.md`, `CONTRIBUTING.md`, `SECURITY.md`, `CODE_OF_CONDUCT.md`, `LICENSE`
- Create: `AGENTS.md`
- Create: `.github/workflows/ci.yml`
- Create: `.github/ISSUE_TEMPLATE/bug_report.yml`, `.github/ISSUE_TEMPLATE/feature_request.yml`, `.github/PULL_REQUEST_TEMPLATE.md`
- Create: `docs/architecture/overview.md`, `docs/adr/0001-gpui-alacritty.md`
- Copy approved spec to: `docs/superpowers/specs/2026-12-11-nav-architecture-design.md`

**Interfaces:** Establishes the workspace root, toolchain, repository policies, CI entry point, and documented architecture used by all later tasks.

- [x] **Step 1: Create the public GitHub repository and initialize the local Git repository.**

The repository was created in preparation with a public README, Rust ignore rules, and Apache-2.0 license. Verify authentication, repository visibility, local origin, and the existing main branch; never recreate or overwrite the repository. The approved design and plan are copied into the task branch. The task branch, not main, receives all engineering bootstrap changes.

- [x] **Step 2: Pin the repository Rust toolchain.**

Create `rust-toolchain.toml` with channel `1.100.1-x86_64-pc-windows-msvc` on the Windows development machine and components `rustfmt`, `clippy`. Use a portable channel declaration `1.100.1` plus target-specific host selection only if Rustup cannot resolve the explicit host consistently on CI; document the choice.

- [x] **Step 3: Define the virtual Cargo workspace and shared dependency versions.**

Create workspace members `apps/nav-desktop`, `crates/nav-core`, and `crates/nav-terminal`; resolver 3; edition 2024; minimum Rust version 1.100.1; record exact planned versions for GPUI, gpui_platform, and alacritty_terminal in workspace metadata during bootstrap; promote them to active workspace dependencies when their owning crates first consume them. Confirm actual crate metadata and feature names with `cargo info` before writing the dependency declarations. Do not guess platform feature flags.

- [x] **Step 4: Add repository engineering policy and project documentation.**

Document the five principles, module/crate ownership, dependency direction, test-first workflow, Conventional Commits, branch/PR policy, and platform support policy. Use Apache-2.0 only after confirming the license text and dependency compatibility.

- [x] **Step 5: Add the initial three-platform CI workflow.**

Run formatting, Clippy, tests, and checks on `windows-latest`, `ubuntu-latest`, and `macos-latest`. Install GPUI's documented Linux development packages (Wayland, X11, Fontconfig, Vulkan) in the Ubuntu job. Use MSVC on Windows and the Xcode toolchain on macOS.

- [x] **Step 6: Verify repository bootstrap.**

Run: `rustc --version`, `cargo --version`, `cargo metadata --no-deps --format-version 1`, `git status --short`, and inspect `gh repo view lucas-manoguerra/Nav`.

Expected: pinned compiler is 1.100.1; workspace metadata resolves; origin and public visibility are correct. Commit as `chore: bootstrap Nav workspace`.

### Task 2: Nav-owned core contracts

**Files:**
- Create: `crates/nav-core/Cargo.toml`
- Create: `crates/nav-core/src/lib.rs`
- Create: `crates/nav-core/src/terminal/mod.rs`
- Create: `crates/nav-core/src/terminal/size.rs`
- Create: `crates/nav-core/src/terminal/session.rs`
- Create: `crates/nav-core/src/terminal/event.rs`
- Create: `crates/nav-core/src/terminal/input.rs`
- Create: `crates/nav-core/src/terminal/snapshot.rs`
- Create: `crates/nav-core/src/terminal/error.rs`

**Interfaces:**
- `TerminalSize::new(columns: u16, rows: u16) -> Result<TerminalSize, TerminalSizeError>`
- `SessionId`: opaque, cloneable, hashable identifier.
- `SessionState`: `Starting`, `Running`, `Exited { code: Option<i32> }`, `Failed`.
- SessionLifecycle: validates legal state transitions, makes identical duplicate notifications idempotent, and rejects conflicting terminal transitions.
- TerminalError: Nav-owned error kind and message, without backend or OS error types.
- TerminalSnapshotError: typed validation failures for grid shape, cursor position, scrollback offset, and cell-width metadata.
- `TerminalEvent`: Nav-owned output/state/exit/error notifications; no GPUI or Alacritty types.
- `TerminalInput`: byte-oriented input command owned by Nav.
- `TerminalSnapshot`: immutable display snapshot with dimensions, visible cell rows, cursor state, and scrollback metadata. Cell/style types must be Nav-owned, including explicit wide-cell and continuation-cell semantics.

- [x] **Step 1: Write unit tests for valid and invalid terminal dimensions.**

Test non-zero columns/rows, zero columns, zero rows, and maximum supported u16 dimensions. Invalid dimensions must return an error, not panic.

- [x] **Step 2: Run the focused tests and confirm failure.**

Run: `cargo test -p nav-core`.

Expected: tests fail because the crate/types are not implemented yet.

- [x] **Step 3: Implement the smallest Nav-owned value types and state model.**

Implement the interfaces above. Keep the module pure Rust and avoid GPUI, Alacritty, OS handles, or process types.

- [x] **Step 4: Add tests for session state transitions and event payloads.**

Test legal lifecycle transitions, duplicate exit notification handling, SessionId identity/hash semantics, byte-preserving input, event payloads, and snapshot grid/cursor/scrollback/wide-cell invariants.

- [x] **Step 5: Run core tests and quality gates.**

Run: `cargo test -p nav-core`, `cargo clippy -p nav-core --all-targets -- -D warnings`.

Expected: all pass. Commit as `feat(core): add terminal domain contracts`.

### Task 3: Terminal session and Alacritty adapter

**Files:**
- Create: `crates/nav-terminal/Cargo.toml`
- Create: `crates/nav-terminal/src/lib.rs`
- Create: `crates/nav-terminal/src/session/mod.rs`
- Create: `crates/nav-terminal/src/session/handle.rs`
- Create: `crates/nav-terminal/src/session/worker.rs`
- Create: `crates/nav-terminal/src/backend/mod.rs`
- Create: `crates/nav-terminal/src/backend/alacritty/mod.rs`
- Create: `crates/nav-terminal/src/backend/alacritty/adapter.rs`
- Create: `crates/nav-terminal/tests/pty_session.rs`

**Interfaces:**
- `TerminalSession::spawn(options: ShellOptions, size: TerminalSize) -> Result<(TerminalSessionHandle, SessionEvents), TerminalError>`
- `TerminalSessionHandle::write(input: TerminalInput) -> Result<(), TerminalError>`
- `TerminalSessionHandle::resize(size: TerminalSize) -> Result<(), TerminalError>`
- `TerminalSessionHandle::snapshot() -> Result<TerminalSnapshot, TerminalError>`
- `TerminalSessionHandle::shutdown() -> Result<(), TerminalError>`
- `SessionEvents`: receiver/stream of Nav-owned `TerminalEvent`; implementation must coalesce high-frequency display updates.

- [ ] **Step 1: Inspect the pinned Alacritty API before coding the adapter.**

Use Cargo registry source/docs to identify the exact `Term`, `TermMode`, `Config`, `EventLoop`, `tty`, and event-proxy APIs for version 0.26.0 on Windows and Unix. Record only the required API mapping in the adapter module documentation.

- [ ] **Step 2: Write tests for session lifecycle and fake backend behavior.**

Test spawn failure, input forwarding, resize forwarding, output notification, process exit, repeated shutdown, and event receiver closure with a deterministic fake backend.

- [ ] **Step 3: Run tests to confirm failure.**

Run: `cargo test -p nav-terminal`.

Expected: tests fail because session and backend interfaces are not implemented.

- [ ] **Step 4: Implement session orchestration and private Alacritty adapter.**

Keep Alacritty types private. Run PTY reads, parser updates, and process waits on a worker thread. Use bounded/coalesced notifications for display changes; never block the GPUI thread. Enforce a bounded scrollback policy.

- [ ] **Step 5: Add native PTY integration tests.**

On Windows, launch PowerShell (fallback to Windows PowerShell, then cmd); on Linux/macOS, launch configured `$SHELL` (fallback `/bin/sh`). Verify a deterministic command produces a known output, input reaches the process, resize is applied, exit is observed, and shutdown reaps the child.

- [ ] **Step 6: Run terminal tests on Windows and inspect Unix cfg paths.**

Run: `cargo test -p nav-terminal`, then `cargo clippy -p nav-terminal --all-targets -- -D warnings`. Confirm Windows integration tests pass locally and Unix code compiles in CI. Commit as `feat(terminal): add cross-platform terminal sessions`.

### Task 4: GPUI desktop window and terminal surface

**Files:**
- Create: `apps/nav-desktop/Cargo.toml`
- Create: `apps/nav-desktop/src/main.rs`
- Create: `apps/nav-desktop/src/app.rs`
- Create: `apps/nav-desktop/src/terminal_view/mod.rs`
- Create: `apps/nav-desktop/src/terminal_view/state.rs`
- Create: `apps/nav-desktop/src/terminal_view/render.rs`
- Create: `apps/nav-desktop/src/terminal_view/input.rs`
- Create: `apps/nav-desktop/src/terminal_view/clipboard.rs`

**Interfaces:**
- `TerminalViewState`: owns the Nav session handle, latest immutable snapshot, viewport dimensions, selection, and focus state.
- `TerminalSurface`: GPUI element/view responsible only for layout, visible-cell painting, cursor, and selection presentation.
- `TerminalInputController`: translates GPUI keyboard/focus events into Nav-owned `TerminalInput` commands.
- App composition root constructs the session and injects its handle into the view.

- [ ] **Step 1: Verify GPUI 0.3.0 application and platform APIs with a minimal compile spike.**

Use the official 0.3.0 quick-start and crate examples. Confirm the correct platform entry point and Windows/Linux/macOS feature flags from the published crate metadata. Do not copy the old 0.2.2 proof of concept without updating its API.

- [ ] **Step 2: Create the minimal GPUI application and test launch.**

Create a window with a title of `Nav` and a neutral terminal surface. Run `cargo check -p nav-desktop`, then launch it locally to verify the native window opens.

- [ ] **Step 3: Add a terminal view state test.**

Test snapshot replacement, cursor visibility, selection state, and viewport-to-terminal size calculation, including zero-sized/unmounted viewport handling.

- [ ] **Step 4: Implement terminal surface rendering.**

Render visible rows only. Batch adjacent cells with equal style where practical. Do not create a GPUI element for each character. Apply changed-row updates and coalesce events to avoid full-screen work on every byte.

- [ ] **Step 5: Implement keyboard input, focus, resize, and clipboard.**

Map key events to terminal bytes using GPUI's platform APIs. Route copy/paste through the platform clipboard. Resize the terminal grid and PTY when the view's measured cell dimensions change; ignore transient zero-size layouts.

- [ ] **Step 6: Run UI tests and manual Windows verification.**

Run: `cargo test -p nav-desktop`, `cargo check --workspace`. Manually verify launch, command execution, interactive input, selection, copy/paste, scrolling, resize, and close.

Commit as `feat(ui): render interactive terminal in GPUI`.

### Task 5: End-to-end reliability and performance checks

**Files:**
- Create: `crates/nav-terminal/tests/terminal_compatibility.rs`
- Create: `crates/nav-terminal/tests/terminal_stress.rs`
- Create: `apps/nav-desktop/tests/terminal_window.rs`
- Modify: relevant core, terminal, and UI modules only where a failing test demonstrates a defect.

- [ ] **Step 1: Add deterministic terminal compatibility tests.**

Feed byte streams covering ANSI colors, cursor movement, erase, line wrapping, alternate screen, Unicode wide/combining characters, and resize. Assert Nav-owned snapshots/cell state.

- [ ] **Step 2: Add stress tests for high-volume output and bounded memory.**

Simulate sustained output and assert event coalescing, bounded scrollback, and no unbounded notification growth.

- [ ] **Step 3: Add shutdown and error-path regression tests.**

Cover shell missing, spawn permission failure, process exits before first render, repeated close, and window close during active output.

- [ ] **Step 4: Establish initial performance baselines.**

Record PTY throughput, input-to-display latency, memory under sustained output, and resize responsiveness. Store reproducible methodology; do not claim arbitrary numeric performance targets without hardware context.

- [ ] **Step 5: Run full local quality gates.**

Run: `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets --all-features -- -D warnings`, `cargo test --workspace`, `cargo check --workspace`.

Expected: all pass on Windows. Commit as `test: cover terminal compatibility and lifecycle`.

### Task 6: Cross-platform CI and release readiness

**Files:**
- Modify: `.github/workflows/ci.yml`
- Create: `.github/dependabot.yml`
- Create: `deny.toml`
- Modify: `README.md`, `CONTRIBUTING.md`, `docs/architecture/overview.md`

- [ ] **Step 1: Complete the GitHub Actions matrix.**

Run formatting, Clippy, unit tests, terminal compatibility tests, native PTY integration tests, and workspace checks on Windows, Ubuntu, and macOS.

- [ ] **Step 2: Add cargo-deny policy.**

Define allowed licenses, advisories, bans, and sources. Resolve policy findings explicitly; do not suppress warnings broadly.

- [ ] **Step 3: Add Dependabot for Cargo and GitHub Actions.**

Use grouped minor/patch updates where appropriate, but require CI before merging.

- [ ] **Step 4: Verify all platform jobs.**

Expected: all three OS jobs green, including actual PTY interaction and clean child-process shutdown. Fix platform-specific failures with regression tests.

- [ ] **Step 5: Document Nav 0.1 build and run instructions.**

Document Windows MSVC setup, Linux system dependencies, macOS Xcode requirements, build/test commands, supported shell discovery, and known limitations.

- [ ] **Step 6: Review repository and prepare the first milestone.**

Verify license, docs, CI, repository visibility, branch protections where available, and a clean working tree. Tag a release only after the owner approves the tested milestone.

---

## Self-review

- **Spec coverage:** MVP goals are covered by Tasks 1–6. Explicit non-goals (blocks, tabs, AI, SSH, plugins, inline media) are deliberately not implemented.
- **Five engineering principles:** enforced in Global Constraints and tested through module boundaries, worker isolation, bounded updates/scrollback, and layered tests.
- **Platform coverage:** Windows native development plus Linux/macOS CI, including PTY integration.
- **High-risk cases:** child lifecycle, burst output, resize, Unicode/ANSI semantics, and shutdown each have explicit tests.
- **Dependency/API uncertainty:** exact Cargo metadata and GPUI/Alacritty APIs are verified before declarations and adapter implementation; no guessed feature flags or copied 0.2.2 API.
- **Proportion:** six independently reviewable tasks; each task produces a testable increment and a focused commit.

### Task execution ruling

- Keep exact GPUI, GPUI Platform, and Alacritty pins in workspace.metadata during bootstrap; promote each pin into workspace.dependencies when its owning crate first consumes it. This avoids unused-dependency warnings and keeps bootstrap verification independent of third-party downloads; Tasks 3 and 4 must run real native builds.
