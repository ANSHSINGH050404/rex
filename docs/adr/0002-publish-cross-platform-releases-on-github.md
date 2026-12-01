# Publish cross-platform releases on GitHub

Version tags trigger GitHub Actions to build Windows x64, Linux x64, and Apple Silicon macOS packages for GitHub Releases. Publish a stable release only after all required builds and verification checks succeed, including macOS signing and notarization, Windows signing, and authentication of the release manifest. GitHub Pages and the in-app updater consume the same manifest so users see the same published version and platform artifacts.

Windows ships a per-user installer, macOS ships a ZIP containing the stapled app bundle, and Linux ships an AppImage built against an Ubuntu 24.04 baseline and verified on Ubuntu and Arch/Omarchy. An explicit release approval gates access to CI signing credentials and public publication.

Rehearse the first release privately with test credentials before tagging `v0.1.0`. Each supported platform must launch from its installed desktop entry, discover OpenCode, and upgrade an existing installation while preserving a saved thread.
