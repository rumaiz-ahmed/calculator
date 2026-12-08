# CLAUDE.md

This file provides guidance to Claude Code (claude.ai/code) when working with code in this repository.

A minimal desktop calculator built with Rust (edition 2024) and GPUI.

## Commands

```sh
cargo run
cargo build
cargo fmt --check
cargo clippy -- -D warnings
cargo test
cargo test toggles_signs   # single test, by name filter
```

CI ([.github/workflows/ci.yml](.github/workflows/ci.yml)) runs on `windows-latest`: fmt check, clippy with warnings as errors, build, test.

## Architecture

`gpui` is pinned to the crates.io `0.2.2` release. Check APIs against that version, since examples from Zed's main branch may not match.

- [src/main.rs](src/main.rs): window setup, the `NUM`/`OP` button colors, and `Calc`, the single view. Its only state is `display: String`, and `render` lays out the keypad row by row.
- [src/button.rs](src/button.rs): the button constructors, plus the calculator logic (`evaluate`, `toggle_sign`) and its tests.

The display string is the expression itself; there is no separate token or operand state. Click handlers edit the string and call `cx.notify()` to re-render.

- The generic `button()` appends its label to the display and derives its element id from it, so a label is both the visible text and the inserted input, and must be unique. Buttons that do anything else get their own constructor.
- The keypad inserts the Unicode glyphs `−`, `×`, `÷`, while `f64::to_string()` results contain ASCII `-`. `evaluate` normalizes the glyphs, and `toggle_sign` has to accept both forms. It also slices the string by byte index, and the glyphs are multi-byte.
- `evaluate` is a single left-to-right pass with `×`/`÷` precedence over `+`/`−` and no parentheses. It returns `None` for malformed or non-finite results, which `=` shows as `Error`.

## PRs and releases

- PR titles must follow Conventional Commits (`feat:`, `fix:`, `ci:`, ...); [pr-title.yml](.github/workflows/pr-title.yml) enforces it.
- Pushing a version tag releases through `dist` (cargo-dist), for `x86_64-pc-windows-msvc` only. `release.yml` is generated: change [dist-workspace.toml](dist-workspace.toml) and run `dist generate` instead of editing it by hand.
- Release builds use the Windows GUI subsystem (no console), so `println!` output is only visible in debug builds.
