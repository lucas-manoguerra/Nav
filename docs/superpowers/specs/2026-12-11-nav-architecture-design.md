# Nav - Product and Architecture Design

**Date:** 2026-12-11
**Status:** Approved
**Product:** Nav, an open-source desktop terminal application
**Local workspace:** `D:\Code\Nav`
**Public repository:** `github.com/lucas-manoguerra/Nav`

## 1. Intent

Nav is intended to grow into a complete, modern terminal application in the same product category as Warp. The first release must not attempt to reproduce Warp's full feature set. It must establish a small, genuinely useful terminal that can be run every day and then improved through short, testable iterations.

The first milestone (Nav 0.1) is a native desktop application that opens one interactive shell session, renders terminal output correctly, accepts keyboard input, and behaves reliably on Linux, Windows, and macOS.

The architecture must allow future capabilities—tabs, split panes, command blocks, command history and suggestions, workflows, SSH, extensions, and AI assistance—without implementing those capabilities prematurely.

## 2. Non-negotiable engineering principles

These principles apply to every change, not just the initial implementation.

### 2.1 Separation of responsibilities

- UI and window lifecycle belong to the GPUI application layer.
- Terminal semantics, session contracts, and domain events must not depend on GPUI.
- Alacritty-specific types must remain inside the Alacritty adapter; they must not leak into the UI or Nav's public domain API.
- Process/PTY I/O must not execute on the UI thread.
- OS-specific behavior must be isolated behind narrow adapters and conditional compilation.

### 2.2 Modularity without premature fragmentation

- Start with a small Cargo workspace and explicit module boundaries.
- Create a new crate when it establishes a real dependency, ownership, compilation, or testing boundary—not merely to create more folders.
- Keep UI components and terminal subsystems internally modular so they can be extracted later without moving business logic across layers.
- No crate may become a miscellaneous "everything" package.

### 2.3 Extensibility

- Define Nav-owned session, event, size, input, and snapshot contracts.
- Keep the terminal engine behind a narrow adapter boundary so Alacritty can be upgraded or replaced without rewriting the app.
- Add extension points only where a real variation is expected; avoid speculative plugin systems in 0.1.
- Future product features should compose with the session model rather than become special cases in the renderer.

### 2.4 Optimization

- Keep blocking PTY I/O and parsing off the GPUI UI thread.
- Consume terminal damage/changed-row information and avoid rebuilding the entire scrollback on every frame.
- Render visible rows and group adjacent cells with matching styles into runs where practical; do not create a GPUI element for every character/cell.
- Coalesce bursts of terminal updates so a process producing large output cannot overwhelm the UI event queue.
- Bound scrollback memory.
- Establish repeatable performance baselines before tuning; optimize measured bottlenecks rather than adding speculative caches or custom GPU infrastructure.

### 2.5 Testability

- Keep core domain types and policies independent of GPUI and the external terminal engine.
- Make process transport and session lifecycle testable through narrow interfaces and test doubles.
- Test parser/terminal behavior with deterministic input streams as well as real PTY integration tests.
- Run UI behavior tests through GPUI's test-support facilities where possible.
- Require automated checks for formatting, linting, unit tests, integration tests, and supported-platform builds.
- Every bug fix should add a regression test at the lowest practical layer.

## 3. Goals and non-goals for Nav 0.1

### Goals

1. Launch a desktop window using GPUI.
2. Start one interactive shell process using a real PTY.
3. Send keyboard input to the process and display its output continuously.
4. Support the core VT/ANSI behavior required by ordinary shell use: cursor movement, erase operations, colors, line wrapping, alternate screen, and Unicode cell widths to the extent supported by the selected engine.
5. Resize the PTY and terminal grid when the window changes size.
6. Provide scrollback, text selection, copy, and paste.
7. Close the session cleanly, detect process exit, and report errors without crashing the UI.
8. Build and test on Linux, Windows, and macOS.

### Explicit non-goals for 0.1

- Warp-style command blocks and command grouping.
- Tabs, split panes, workspaces, and persistent sessions.
- AI/chat, command generation, or AI-powered error explanations.
- SSH, remote execution, multiplexing, or collaboration.
- Plugin marketplace or user scripting API.
- Inline image protocols and rich media.
- Advanced settings UI, theme editor, or workflow editor.

These are future product directions, not architectural promises that must be implemented now.

## 4. Approaches considered

### A. GPUI + Alacritty terminal core — selected

Use GPUI for the desktop application and rendering surface. Use `alacritty_terminal` for the initial VT parser, terminal grid/state, damage tracking, and its cross-platform TTY/event-loop facilities. Put it behind Nav-owned contracts and an internal adapter.

**Why this is selected:** it reuses mature terminal-emulation behavior while leaving Nav in control of the product, UX, application architecture, session model, and future features. It keeps the first milestone small without making the rest of the product a fork of Alacritty.

**Trade-off:** the Alacritty adapter must translate its state and events into Nav-owned structures, and its API is not Nav's long-term public API. Pin the dependency and isolate upgrades.

### B. GPUI + WezTerm components

Use GPUI for the app and selected WezTerm crates for terminal semantics and supporting protocols.

**Trade-off:** interesting capabilities and a mature ecosystem, but it brings more component choices and integration surface than Nav 0.1 needs. Re-evaluate when a concrete feature justifies it.

### C. GPUI + a Nav-owned engine built on VTE

Use `vte` as a parser and implement Nav's own grid, scrollback, state machine, and PTY lifecycle.

**Trade-off:** maximum control, but recreates a substantial amount of terminal behavior before Nav has a useful product. Rejected for the initial milestone.

## 5. Technology choices

| Area | Initial choice | Notes |
|---|---|---|
| Language | Rust, edition 2024 | Stable toolchain |
| Desktop UI | `gpui = "=0.3.0"` | Pin exact version while pre-1.0 |
| Native platform backend | `gpui_platform = "=0.3.0"` | Keep in lockstep with GPUI |
| Terminal engine | `alacritty_terminal = "=0.26.0"` | Private adapter only |
| PTY/process I/O | Alacritty TTY and event-loop facilities initially | Avoid a second PTY implementation until needed |
| Async runtime | None initially | Do not introduce Tokio solely for one local PTY session |
| Logging | `tracing` | Structured diagnostics |
| Error types | `thiserror` where typed crate errors are useful | Avoid broad untyped error plumbing |
| License | Apache-2.0 (proposal) | Confirm before publishing the repository |

GPUI 0.3.0 and `gpui_platform` 0.3.0 must be upgraded together. GPUI is pre-1.0 and can introduce breaking changes between releases, so exact version pins and a committed Cargo.lock are required. Dependency upgrades must be deliberate changes validated on all three operating systems.

The Alacritty terminal crate exposes a terminal grid, terminal state, damage information, selection, and its own TTY/event-loop modules. Its published crate is Apache-2.0 and includes platform-specific dependencies for Unix and Windows.

Do not introduce `portable-pty` 0.9.0 in the initial implementation: an upstream Windows child-process termination bug was reported against that published version in November 2026. Reconsider it only after a fixed release or a separately reviewed alternative.

Do not add a second GPU renderer, font engine, parser, or async runtime unless a measured requirement demonstrates that the selected stack cannot meet it.

## 6. Proposed architecture

Start with three workspace crates. This is enough to create meaningful boundaries while keeping Nav 0.1 easy to navigate.

```text
Nav/
├── Cargo.toml                  # Virtual workspace and shared dependency policy
├── Cargo.lock
├── rust-toolchain.toml
├── rustfmt.toml
├── .editorconfig
├── .gitignore
├── AGENTS.md                   # Repository-wide engineering rules
├── apps/
│   └── nav-desktop/            # Binary, composition root, GPUI views and renderer
│       ├── Cargo.toml
│       └── src/
│           ├── main.rs
│           ├── app.rs
│           └── terminal_view/
├── crates/
│   ├── nav-core/               # Pure Nav-owned domain contracts and value types
│   │   ├── Cargo.toml
│   │   └── src/
│   └── nav-terminal/           # Session orchestration and Alacritty adapter
│       ├── Cargo.toml
│       └── src/
│           ├── session/
│           ├── backend/
│           │   └── alacritty/
│           └── tests/
├── docs/
│   ├── architecture/
│   ├── adr/
│   └── superpowers/specs/
└── .github/
    └── workflows/
        └── ci.yml
```

### Dependency direction

```text
apps/nav-desktop
      |       \
      v        v
  nav-core  nav-terminal
                |
                v
       alacritty_terminal
```

- `nav-core` owns Nav's terminal/session IDs, dimensions, launch options, input commands, normalized events, snapshots, and error contracts. It must not depend on GPUI or Alacritty.
- `nav-terminal` owns session orchestration, process lifecycle, PTY integration, terminal state updates, and the Alacritty adapter. External Alacritty types stay private to this crate.
- `nav-desktop` owns application startup, GPUI views, keyboard/focus handling, clipboard integration, sizing, and a custom terminal-surface element. It composes the other crates but does not parse VT sequences or manage OS processes directly.

Do not create separate `nav-ui`, `nav-renderer`, `nav-platform`, or `nav-process` crates in the first scaffold. Their responsibilities should exist as modules where needed. Extract a crate only when code volume or a genuine dependency boundary justifies it.

### Session and data flow

1. The GPUI view sends Nav-owned input, resize, scroll, and lifecycle commands to a session handle.
2. A background session worker coordinates the PTY and Alacritty terminal state/event loop.
3. PTY output is parsed into the terminal model away from the UI thread.
4. The adapter publishes normalized events and changed-row data/snapshots.
5. GPUI applies coalesced updates and paints the visible terminal surface.
6. Shutdown requests are explicit and idempotent; child-process exit is observed and surfaced as a Nav event.

The UI must never hold a lock while waiting for PTY output, parsing, process exit, or filesystem work. The initial implementation should prefer the Alacritty event-loop model and lightweight channels over adding an independent async runtime.

### Rendering responsibilities

The terminal surface is a specialized GPUI element, not a large tree of per-character controls. It calculates rows/columns from the available bounds and monospace font metrics, handles cursor and selection presentation, and paints visible rows. The adapter should use Alacritty's damage information to update only changed lines where practical. The exact GPUI painting API and batching strategy remain implementation details to validate in the first rendering spike.

## 7. Platform behavior

- **Windows:** native Windows desktop backend; launch PowerShell when available, then Windows PowerShell, then the system command interpreter as a fallback. Use the Alacritty Windows PTY/ConPTY path.
- **Linux:** support both Wayland and X11 GPUI backends. Use the user's configured `$SHELL`, falling back to `/bin/sh`.
- **macOS:** use the native GPUI/Metal backend and the user's configured `$SHELL`, falling back to `/bin/sh`.
- Inherit the parent environment unless Nav explicitly overrides a variable required for terminal correctness.
- Keep platform-specific shell discovery and launch behavior behind a small adapter.
- Minimum supported OS releases are not fixed in this design; establish and document them before distributing production binaries. CI must cover the three operating-system families from the start.

## 8. Testing and quality strategy

### Test layers

1. **Unit tests — `nav-core`:** dimensions, event ordering, session state transitions, error mapping, and other pure policies.
2. **Terminal contract tests — `nav-terminal`:** deterministic input byte streams for ANSI/VT behavior, cursor movement, colors, erase, wrapping, alternate screen, Unicode widths, and resize.
3. **Adapter tests — `nav-terminal`:** PTY startup, input/output, resize, process exit, shutdown, and error paths using fakes where possible.
4. **PTY integration tests:** launch the native shell on each CI operating system and verify actual process interaction.
5. **GPUI tests — `nav-desktop`:** focus, keyboard routing, resize behavior, event application, and view state with GPUI test-support.
6. **Manual visual checks:** native font rasterization, clipboard, DPI/scaling, window resize, and behavior on real Linux display servers and macOS.

### Required automated gates

- `cargo fmt --all -- --check`
- `cargo clippy --workspace --all-targets --all-features -- -D warnings`
- `cargo test --workspace`
- `cargo check --workspace`
- Dependency and license policy check (cargo-deny) once its initial policy is committed.

GitHub Actions must run on Windows, Ubuntu, and macOS. Linux jobs install GPUI's documented Wayland/X11, Fontconfig, and Vulkan development packages. Windows jobs use the MSVC toolchain and Windows SDK. macOS jobs use the Xcode toolchain.

No platform is considered supported merely because it compiles: the native PTY integration test must also run on that platform.

### Performance guardrails

- Record a baseline for PTY output throughput, input-to-display latency, memory use during sustained output, and resize responsiveness.
- Include a high-volume output test to detect unbounded event queues and UI stalls.
- Track scrollback memory and enforce a bounded default.
- Avoid hard numeric performance promises until a repeatable baseline exists on representative hardware.

## 9. Repository and contribution policy

- Public repository: `lucas-manoguerra/Nav`.
- Local checkout: `D:\Code\Nav`.
- Use `main` as the protected integration branch; day-to-day work happens on focused branches and lands through pull requests.
- Keep the repository buildable at each meaningful milestone.
- Add README, contribution guide, security policy, code of conduct, license, PR/issue templates, architecture overview, and ADRs as part of repository bootstrap.
- Keep code identifiers, source comments, commit messages, and public documentation in English as a proposal for an international open-source project. Project discussion with the owner can remain in Spanish.
- Use Conventional Commits as the proposed commit convention.

## 10. Development environment

The current Windows development machine has Git, GitHub CLI, Visual Studio Community 18, MSVC C++ tools, and Windows SDK 10.0.26100.0 installed. Rust 1.100.1 is installed with Cargo, rustc, rustfmt, and Clippy. The global `stable` toolchain is incomplete, so Nav should pin Rust 1.100.1 in its own `rust-toolchain.toml` rather than changing the user's global default.

The Visual Studio developer environment must be initialized for native builds so MSVC's `cl.exe` and `link.exe` are on PATH. The existing `D:\Code\_gpui-official-poc` is a GPUI 0.2.2 hello-window proof of concept; it remains untouched and is not the Nav codebase.

The current developer machine is Windows. Linux and macOS native builds will be validated by CI; their local system dependencies are installed only on machines that will actually build Nav.

## 11. Nav 0.1 acceptance criteria

Nav 0.1 is considered usable when all of the following are true:

- It opens a GPUI desktop window on Linux, Windows, and macOS.
- It starts the expected default shell for the host OS.
- The user can type commands, receive output, and run ordinary interactive terminal programs.
- ANSI colors, cursor movement, line wrapping, Unicode, and alternate-screen applications behave correctly for the tested compatibility set.
- Window resizing updates the PTY and terminal dimensions without corrupting the display.
- Scrollback, text selection, copy, and paste work.
- Exiting the shell and closing the window release child processes cleanly.
- Automated unit, terminal contract, and platform PTY integration tests pass.
- The CI matrix is green on all three operating systems.

The first delivery is deliberately narrow: one window, one terminal session, and a dependable terminal surface. Every later feature is a separate iteration with its own design, tests, and measurable acceptance criteria.

## 12. Source references reviewed

- GPUI installation and platform feature guidance: https://gpui.rs/docs/installation/
- GPUI release/versioning policy: https://gpui.rs/docs/reference/versioning/
- GPUI Linux platform requirements: https://gpui.rs/docs/platforms/linux/
- GPUI Windows platform requirements: https://gpui.rs/docs/platforms/windows/
- GPUI macOS platform requirements: https://gpui.rs/docs/platforms/macos/
- GPUI testing facilities: https://gpui.rs/docs/concepts/testing/
- GPUI 0.3.0 crate: https://docs.rs/crate/gpui/0.3.0
- GPUI platform 0.3.0 crate: https://docs.rs/crate/gpui_platform/0.3.0
- Alacritty terminal 0.26.0 API: https://docs.rs/alacritty_terminal/0.26.0/alacritty_terminal/
- Alacritty terminal 0.26.0 manifest and license: https://docs.rs/crate/alacritty_terminal/0.26.0/source/Cargo.toml.orig
- portable-pty Windows process termination issue: https://github.com/wez/wezterm/issues/8338
- Rust 1.100.1 release: https://blog.rust-lang.org/2026/11/27/Rust-1.100.1/
