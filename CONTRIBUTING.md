# Contributing to Rex

For a bug report, include your OS, Rex version or commit, the OpenCode version, and the steps to reproduce it. Describe what you expected and what happened. Remove API keys, tokens, and private prompts from logs or screenshots before posting them.

For a pull request, describe the behavior change and how you verified it. Run the checks for the part you changed.

- Desktop app: `cargo check --locked` and `cargo test --locked`.
- Download site: `npm ci` and `npm run build` from `site/`. See the [site README](site/README.md) for the release manifest.

The [glossary](GLOSSARY.md) defines the terms Rex uses for projects, threads, and runs. The [design decisions](docs/adr/) explain choices that affect compatibility and release behavior.
