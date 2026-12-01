# AGENTS.md

Single-binary Rust GUI app `rex` (GPUI 0.2, edition 2024). No workspace, no tests, no CI, no lint/format config. `Cargo.toml` is the only manifest.

## Commands
- Build: `cargo build` · Run: `cargo run`. Verify: `cargo check` (faster).
- No tests in repo. No codegen/migrations; `target/` is gitignored.
- **Toolchain gotcha:** `cargo build`/`test` currently fails compiling the `gpui` 0.2.2 crate itself on rustc 1.99.1 (`Self::Element`/`Self::PrepaintState`, errors `E0220`/`E0223`/`E0404`/`E0432`). Nothing is wrong in `src/`. No `rust-toolchain` pins a version.

## Architecture (`src/`, all `src/main.rs` binary; modules declared there)
- `main.rs` — GPUI app `Rex`, `main()`, keybindings, `Assets` (embeds `assets/icons/*.svg` via `include_bytes!`, paths `icons/<name>.svg`), all UI rendering. Entry window title `rex`. Streaming replies via `smol::channel`.
- `model.rs` — plain data types: `Project`, `Thread`, `Message`, `ThreadStatus`.
- `theme.rs` — color constants/helpers.
- `input.rs` — custom `TextInput` / `ComposerInput` GPUI entities; their keybinding actions (`Backspace`, `Submit`, `InsertNewline`, `MoveUp/Down`, …) and `ComposerEvent::Submit`. Contexts `TextInput`/`Composer`.
- `markdown.rs` — markdown rendering.
- `opencode.rs` — shells out to the `opencode` CLI (must be on `PATH`).

## opencode integration (`opencode.rs`)
- Requires external `opencode` binary. Models via `opencode models`. Replies via `opencode run --format json --model X --agent build`, parsing streamed JSONL (`text`, `tool`/`tool_use`, `step_finish`/`step-finish`); session continuity with `--session <id>`.
- **Hardcoded special case:** model `opencode/beam-free` → `opencode/beam-free#max`. Startup prefers `opencode/beam-free` if present in `opencode models`.
- Agent passed as `"build"`.

## Assets
Add an icon by dropping a `.svg` in `assets/icons/` **and** adding a `"icons/<name>.svg" => include_bytes!(...)` arm in `Assets::load`; files on disk alone aren't served.

## Keybindings (registered in `main()`)
- Global: `esc` CloseOverlay, `cmd-b` ToggleSidebar, `cmd-j` ToggleDetails, `cmd-n` NewThread.
- `Composer`: `enter` submit, `shift-enter` newline, `up`/`down`.
- `TextInput`: `cmd-a/c/x/v`, `home/end`, arrows, `shift-arrow` select, `backspace`/`delete`.
