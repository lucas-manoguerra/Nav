# Contributing to Nav

Thank you for considering a contribution. Nav is an early-stage project; focused, well-tested changes are especially valuable.

## Before starting

- Read README.md and docs/architecture/overview.md.
- Review the relevant design documents and open issues.
- For a substantial change, open or comment on an issue before writing code so the scope and approach can be discussed.
- Do not start work on an issue already assigned or actively handled without coordinating first.

## Development environment

The repository pins Rust 1.100.1 in rust-toolchain.toml. Rustup installs or selects that toolchain automatically.

Windows development requires the MSVC toolchain, Visual Studio C++ tools, and the Windows SDK. Linux development requires the native libraries listed in the GPUI Linux platform documentation. macOS development requires Xcode Command Line Tools.

## Branches and pull requests

- Do not commit directly to main.
- Use one branch per objective.
- Suggested branch prefixes:
  - feat/ for user-facing functionality.
  - fix/ for bug fixes.
  - refactor/ for behavior-preserving structural changes.
  - test/ for test-only improvements.
  - docs/ for documentation.
  - chore/ for repository maintenance.
  - ci/ for automation and build infrastructure.
- Keep a pull request focused on one objective. A pull request should not bundle unrelated cleanup.
- Link the issue being addressed. Use GitHub's closing keywords so the issue closes when the pull request is merged.
- A pull request is merged only after its scope is complete, local checks pass, review feedback is addressed, and required CI checks are green.
- Prefer squash merging to keep the main history focused and readable.

## Commit messages

Use Conventional Commits:

- feat: add user-visible functionality.
- fix: correct a defect.
- test: add or improve tests.
- refactor: restructure without changing intended behavior.
- docs: update documentation.
- chore: maintain tooling or project metadata.
- ci: change automation or build pipelines.

Keep commits small and explain the reason for the change.

## Test-driven development

For behavior changes, write a focused failing test first, confirm it fails for the expected reason, implement the minimum change, and confirm the test passes. Add regression tests for bug fixes.

Run these checks before opening a pull request:

~~~powershell
cargo fmt --all -- --check
cargo clippy --workspace --all-targets --all-features -- -D warnings
cargo test --workspace
cargo check --workspace
~~~

Changes to terminal behavior should include deterministic tests using Nav-owned contracts. PTY and platform behavior must be validated on the affected operating systems.

## Pull request checklist

- The PR solves one clearly stated objective.
- Related issue is linked.
- Tests cover the behavior changed.
- All local quality gates pass.
- Platform-specific behavior and limitations are documented.
- Public interfaces and architectural boundaries are preserved.
- Documentation is updated where needed.
- No unrelated files, generated artifacts, credentials, or machine-specific paths are included.

## Architectural boundaries

- nav-core must not depend on GPUI or Alacritty.
- nav-terminal owns the terminal engine adapter and process/session lifecycle.
- nav-desktop owns the GPUI application and presentation layer.
- Blocking process I/O and terminal parsing must never run on the UI thread.
- Keep external engine types private behind Nav-owned contracts.
- Add a crate only when it establishes a real responsibility or dependency boundary.

## Questions

Use GitHub Discussions or a GitHub issue for project questions. Security vulnerabilities must follow SECURITY.md and must not be disclosed in a public issue.
