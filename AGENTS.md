# AGENTS.md

Rex is a single-binary Rust desktop app using GPUI. The download site is a separate Next.js project under `site/`.

## Verification

- Desktop changes: run `cargo check --locked` and `cargo test --locked`.
- Site changes: follow [site/README.md](site/README.md) for the build and release manifest.
- Changes to project, thread, or run terminology: check [GLOSSARY.md](GLOSSARY.md).
- Changes to persistence, release packaging, or updates: check the relevant [ADR](docs/adr/).

## Architecture (`src/`, all `src/main.rs` binary; modules declared there)
- `main.rs` — GPUI app `Rex`, `main()`, keybindings, `Assets` (embeds `assets/icons/*.svg` via `include_bytes!`, paths `icons/<name>.svg`), all UI rendering. Entry window title `rex`. Streaming replies via `smol::channel`.
- `model.rs` — plain data types: `Project`, `Thread`, `Message`, `ThreadStatus`.
- `theme.rs` — color constants/helpers.
- `input.rs` — custom `TextInput` / `ComposerInput` GPUI entities; their keybinding actions (`Backspace`, `Submit`, `InsertNewline`, `MoveUp/Down`, …) and `ComposerEvent::Submit`. Contexts `TextInput`/`Composer`.
- `markdown.rs` — markdown rendering.
- `storage.rs` — SQLite project and thread storage, single-instance lock, and interrupted-run recovery.
- `opencode.rs` — shells out to the `opencode` CLI (must be on `PATH`).

## opencode integration (`opencode.rs`)
- Requires external `opencode` binary. Models via `opencode models`. Replies via `opencode --standalone run --format json --model X --agent build`, parsing streamed JSONL (`text`, `tool`/`tool_use`, `step_finish`/`step-finish`); session continuity with `--session <id>`.
- **Hardcoded special case:** model `opencode/beam-free` → `opencode/beam-free#max`. Startup prefers `opencode/beam-free` if present in `opencode models`.
- Agent passed as `"build"`.

## Assets
Add an icon by dropping a `.svg` in `assets/icons/` **and** adding a `"icons/<name>.svg" => include_bytes!(...)` arm in `Assets::load`; files on disk alone aren't served.

## Keybindings (registered in `main()`)
- Global: `esc` CloseOverlay, `cmd-b` ToggleSidebar, `cmd-j` ToggleDetails, `cmd-n` NewThread.
- `Composer`: `enter` submit, `shift-enter` newline, `up`/`down`.
- `TextInput`: `cmd-a/c/x/v`, `home/end`, arrows, `shift-arrow` select, `backspace`/`delete`.
