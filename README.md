# Rex

Rex is a desktop workspace for OpenCode, built with Rust and GPUI. Open a folder, watch replies and tool activity stream in, and pick up the same thread after restarting Rex.

[Download site and demo](https://rex-two-pi.vercel.app) · [Releases](https://github.com/ANSHSINGH050404/rex/releases) · [Contributing](CONTRIBUTING.md) · [MIT license](LICENSE)

## What works today

- Open real project folders, including folders without Git.
- Run OpenCode from the project folder. Separate projects can run independently.
- Stop a run and keep its partial output.
- Reopen saved conversations from local SQLite storage and resume their OpenCode sessions.

The first public packages are planned for Windows x64, Linux x64, and Apple Silicon. The download site shows availability as releases are published.

## Run from source

Install a Rust toolchain that supports edition 2024 and the [native dependencies for GPUI](https://github.com/zed-industries/zed/blob/main/crates/gpui/README.md). Install [OpenCode](https://opencode.ai/), sign in to your provider, and confirm that `opencode` is on your `PATH`.

```sh
git clone https://github.com/ANSHSINGH050404/rex.git
cd rex
opencode --version
cargo run --locked
```

In Rex, select **Open Folder**, choose a project, and create a thread. On Linux, Rex stores its database under `$XDG_DATA_HOME/rex`, with `~/.local/share/rex` as the default.

## Development

Run `cargo check --locked` for a compile check and `cargo test --locked` for the desktop regression tests. The Next.js download site lives in [`site/`](site/README.md). See the [design decisions](docs/adr/) for release and update plans.

## License

Rex is licensed under the [MIT License](LICENSE). Included icons retain their upstream terms in [Third-party notices](THIRD_PARTY_NOTICES).
