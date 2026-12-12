# ADR 0001: GPUI application with Alacritty terminal core

- Status: Accepted
- Date: 2026-12-11
- Scope: Nav 0.1

## Context

Nav aims to evolve into a complete modern terminal application. The first milestone needs a dependable interactive terminal on Linux, Windows, and macOS, but must not absorb the maintenance cost of implementing a terminal protocol engine from scratch.

## Decision

Use GPUI 0.3.0 for the native desktop application and rendering surface. Use alacritty_terminal 0.26.0 for initial terminal emulation and its platform TTY/event-loop facilities.

Keep both dependencies behind Nav-owned architecture boundaries:
- nav-core has no GPUI or Alacritty dependency.
- nav-terminal owns Alacritty integration and exposes Nav-owned session/event/snapshot contracts.
- nav-desktop owns GPUI presentation and consumes only Nav-owned contracts.

Pin GPUI and gpui_platform to the same exact version while GPUI remains pre-1.0. Pin the Alacritty terminal crate and upgrade it through deliberate, tested changes.

## Alternatives considered

- WezTerm terminal components: capable and worth revisiting for concrete advanced protocol requirements, but more integration surface than the first milestone needs.
- A Nav-owned engine built on VTE: offers control but duplicates a large amount of terminal behavior before the product is usable.

## Consequences

Positive:
- Reuses mature terminal emulation and cross-platform PTY work.
- Keeps the product, UI, and session architecture under Nav's control.
- Allows a future terminal-engine replacement behind a private adapter.

Trade-offs:
- Requires an adapter between Alacritty's model and Nav-owned snapshots/events.
- GPUI is pre-1.0 and may require deliberate compatibility work on upgrades.
- Terminal compatibility and native process lifecycle still require Nav's own tests.

## Revisit when

A concrete Nav requirement cannot be implemented cleanly through the current adapter, a dependency becomes unmaintained or unsuitable, or measured performance shows the selected engine/renderer cannot meet the product's requirements.
