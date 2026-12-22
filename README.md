# nvm-rs

A tool to manage Node.js versions on Windows.

## Requirements

- Windows
- Rust toolchain (edition 2024)

## Installation

### From source

```sh
cargo install nvm-windows
```

### From release

Download the latest binary from [GitHub Releases](https://github.com/Ouka2020/nvm-rs/releases).

## Quick start

```sh
# First-time setup (interactive prompt for symlink path)
nvm setup

# Set the root directory where Node.js versions will be stored
nvm root D:\nodejs

# Install the latest version
nvm install latest

# Install a specific version
nvm install 22.5.0

# Switch to a version
nvm use 22.5.0

# List installed versions
nvm ls

# List available remote versions
nvm ls --remote

# Uninstall a version
nvm uninstall 22.5.0
```

## Commands

| Command | Alias | Description |
|---|---|---|
| `nvm setup` | | Interactive first-time setup (configures symlink path via prompt). |
| `nvm install <version> [--skip]` | `i` | Install a Node.js version. `version` can be `latest`, `lts`, or a semver. `--skip` skips checksum validation. Architecture is auto-detected. |
| `nvm uninstall <version>` | `un` | Uninstall a specific version. |
| `nvm list [--remote]` | `ls` | List installed versions, or remote versions with `--remote`. |
| `nvm on` | | Enable Node.js version management (creates junction link to the latest installed version). |
| `nvm off` | | Disable Node.js version management (removes junction link). |
| `nvm root [path]` | | Set or display the root directory. |
| `nvm current` | | Display the active Node.js version. |
| `nvm node-mirror [url]` | | Set or display the Node.js download mirror. |
| `nvm npm-mirror [url]` | | Set or display the npm download mirror. |
| `nvm use <version>` | | Switch to a specific version. Architecture is auto-detected. |

### Deprecated commands

| Command | Status |
|---|---|
| `nvm arch` | Removed — architecture is auto-detected. |
| `nvm proxy [url]` | Removed — proxy is deprecated. |

## Configuration

The configuration file is stored in the user's preference directory (via the `directories` crate, typically `%APPDATA%\nvm\`). The format depends on the enabled feature:

- **YAML** (default): `settings.txt`
- **TOML**: `settings.toml`

### Configuration fields

| Field | Description |
|---|---|
| `root` | Directory where Node.js versions are stored. |
| `node_mirror` | Node.js download mirror URL. Defaults to `https://nodejs.org/dist/`. |
| `npm_mirror` | npm download mirror URL. |

### Environment variables

| Variable | Description |
|---|---|
| `NVM_SYMLINK` | Path where the Node.js junction link is created (e.g. `C:\Program Files\nodejs`). |

## Features

The crate uses Cargo feature flags to customize the build:

| Feature | Default | Description |
|---|---|---|
| `default` | yes | Enables `yaml` config format. |
| `yaml` | (part of default) | Uses YAML-format config (`settings.txt` via `noyalib`). |
| `toml` | no | Uses TOML-format config (`settings.toml`). |
| `debug` | no | Enables `tracing` logging to console and rotating log files. |
| `i18n` | no | Enables translated output via [Fluent](https://projectfluent.org/) (`.ftl` resources embedded into the binary) and the `-l/--lang_id` flag. Without it, all output is English. |

### Build examples

```sh
# Default build
cargo build --release

# With TOML config + debug logging
cargo build --release --no-default-features --features toml,debug

# Debug logging only
cargo build --release --features debug

# With i18n (translated output)
cargo build --release --features i18n
```

## Internationalization (i18n)

Build with the `i18n` feature to get translated output:

- Without the feature, all messages are English (baked into the binary).
- By default the UI language is detected from the system locale at runtime. Resources resolve with a fallback chain: `{lang}-{region}.ftl` → `{lang}.ftl` → `en.ftl` — e.g. a `zh-HK` locale tries `zh-HK.ftl`, then `zh.ftl`, then `en.ftl`. A notice is printed when the language has no resource and English is used instead (plain region fallbacks such as `en-US` → `en` are silent).
- Use `-l` / `--lang_id <id>` to override the language, e.g. `nvm -l zh-CN ls` or `nvm --lang_id=en-US`. `auto` (the default) keeps the system locale. A malformed identifier falls back to English directly.
- Command output, help text, version output, error messages and the zip extraction progress bar are localized.
- All `.ftl` resources are embedded into the binary at compile time (via `rust-embed`) — no `locales/` directory is needed at runtime.
- Built-in languages: `zh-CN` (Simplified Chinese), `en` (English). Other English locales such as `en-US` fall back to `en` silently.

### Adding a language

Create `locales/{lang}-{region}.ftl` (or `locales/{lang}.ftl`) in the source tree with the same key set as [locales/zh-CN.ftl](locales/zh-CN.ftl), then rebuild with the `i18n` feature — the file is picked up and embedded automatically. A region-less file covers every region of that language (e.g. only `zh.ftl` serves all `zh-*` locales). All keys must be present — a missing key panics when used. Prefer English fallback texts consistent with the non-i18n build so punctuation and wording stay aligned.

## Acknowledgements

This project is inspired by and based on [nvm-windows](https://github.com/nvm-windows/nvm). Many thanks to the original authors and contributors for their foundational work.

## License

MIT
