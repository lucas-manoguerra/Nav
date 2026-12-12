# Nav architecture overview

## Product direction

Nav is a complete terminal application in the long term. The initial milestone is intentionally small: one native desktop window and one useful interactive shell session.

## Workspace boundaries

### nav-core

Owns Nav's domain language: session identifiers, terminal dimensions, launch options, inputs, normalized events, snapshots, and typed errors. It is pure Rust and independent from GPUI, Alacritty, OS handles, and process APIs.

### nav-terminal

Owns the lifecycle of terminal sessions, PTY/process integration, terminal state, and the Alacritty adapter. Alacritty types are implementation details and remain private.

### nav-desktop

Owns application startup, GPUI windows and views, input/focus, clipboard, layout, and terminal rendering. It composes nav-core and nav-terminal but does not parse terminal protocols or manage child processes directly.

## Dependency direction

nav-desktop depends on nav-core and nav-terminal. nav-terminal depends on nav-core and the private Alacritty adapter. nav-core has no dependency on the other project crates.

## Runtime data flow

1. The desktop view sends Nav-owned input, resize, scroll, and lifecycle commands.
2. A background session worker coordinates the PTY and terminal model.
3. Terminal output is parsed away from the UI thread.
4. The adapter publishes Nav-owned events and display snapshots or damage information.
5. The desktop view applies coalesced updates and paints visible rows.
6. Shutdown is explicit and idempotent; child process exit is observed and surfaced to the UI.

## Performance boundaries

- Never block the GPUI UI thread on process I/O, parsing, filesystem access, or process shutdown.
- Keep scrollback bounded.
- Coalesce high-frequency display updates.
- Render visible rows and batch adjacent cells with compatible styles where practical.
- Measure throughput, latency, memory, and resize responsiveness before optimizing.

## Testing boundaries

- Pure domain rules are tested in nav-core.
- Terminal compatibility and adapter behavior are tested in nav-terminal.
- Focus, keyboard routing, clipboard, layout, and view state are tested in nav-desktop.
- Native PTY integration tests run on Windows, Linux, and macOS.
