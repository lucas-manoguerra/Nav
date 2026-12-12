# Nav

Nav is an open-source, cross-platform desktop terminal application built with Rust and GPUI.

The long-term goal is a modern terminal experience in the same product category as Warp. Nav is being developed incrementally: the first milestone focuses on a dependable native terminal before adding higher-level productivity features.

## Project status

**Early development - not yet ready for daily use.**

The initial Nav 0.1 milestone targets Linux, Windows, and macOS. It focuses on one window, one interactive shell session, correct terminal behavior, scrollback, selection, clipboard, resizing, and clean process shutdown.

Future directions may include tabs, split panes, command blocks, command history and suggestions, workflows, SSH, extensions, and AI-assisted workflows. These are not part of the initial milestone.

## Engineering principles

Every contribution must preserve:

1. Clear separation of responsibilities.
2. Modularity without unnecessary fragmentation.
3. Extensibility through Nav-owned interfaces.
4. Measured performance and resource-conscious rendering.
5. Comprehensive, repeatable testability.

## Workspace

- apps/nav-desktop - GPUI application, input/focus, clipboard, and terminal presentation.
- crates/nav-core - Nav-owned domain contracts and value types.
- crates/nav-terminal - session lifecycle and terminal-engine adapters.

The Alacritty terminal engine is an implementation detail behind nav-terminal. Its types must not leak into the desktop application or nav-core.

## Development requirements

- Rust 1.100.1 (the repository pins its own toolchain).
- Git.
- Windows: Visual Studio C++ Build Tools / MSVC and Windows SDK.
- Linux: X11/Wayland, Fontconfig, FreeType, and Vulkan development libraries required by GPUI.
- macOS: Xcode Command Line Tools.

## Build and verify

Run these commands from the repository root:

~~~powershell
cargo fmt --all -- --check
cargo clippy --workspace --all-targets --all-features -- -D warnings
cargo test --workspace
cargo check --workspace
~~~

The current repository bootstrap contains a placeholder desktop executable. The GPUI window and interactive shell are implemented in the next milestones.

## Contributing

Contributions are welcome once the project reaches a buildable application milestone. Please read CONTRIBUTING.md, follow the issue and pull-request templates, and keep each pull request focused on one objective.

## License

Nav is distributed under the Apache License 2.0. See LICENSE.
