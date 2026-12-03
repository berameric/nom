# nom (Nano-Opto Manager)

Private CLI package and release manager for internal laboratory software, developed at **Istanbul University Nano-Optoelectronics Laboratories**.

`nom` lets lab members install, update, and manage internal CLI tools with a single command (with automatic OS/architecture detection, SHA-256 verification, and `PATH` setup), and lets maintainers package and publish versioned releases directly to the lab server.

## Features

- **Browser-Based Login (`nom login`)**: Opens the lab server authorization page with a short-lived verification code and issues a 30-day personal token (supports `--token` for headless environments).
- **One-Command Install & Update**: Automatically detects `darwin-arm64`, `darwin-x86_64`, `linux-x86_64`, `linux-arm64`, and `windows-x86_64`, verifies SHA-256 checksums, extracts to `~/.nom/bin`, clears macOS quarantine flags, and configures shell `PATH`.
- **Live Transfer Progress**: Streaming download and upload progress bars with size (`KB`/`MB`) and transfer speed, plus an animated spinner during browser login.
- **Simple Publishing (`nom publish`)**: Reads a lightweight `nom.toml` manifest in any project root, packs a `.tar.gz` archive, computes SHA-256, and uploads to `/api/v2/tools/<slug>/upload/`.
- **Self-Update (`nom self-update`)**: Updates `nom` itself through the same release channel.

## Installation

### Quick Install (macOS Apple Silicon & Linux x86_64 — no Rust required)

```sh
curl -fsSL https://raw.githubusercontent.com/berameric/nom/main/install.sh | sh
```

### Usage

#### Lab Members

```sh
nom login                 # Authorize via browser (30-day token)
nom list                  # Show available and installed lab tools
nom install jash          # Install latest release for current OS/arch
nom install jash@0.1.0    # Install a pinned version
nom update                # Update all installed tools
nom remove jash           # Uninstall a tool
nom doctor                # Check PATH, auth, and server connectivity
```

### Maintainers (Publishing)

Add a `nom.toml` to your project root:

```toml
name = "jash"
description = "Jarrell-Ash monochromator TUI controller"
kind = "cli"
bin = "target/release/jash"
```

Then publish for one or more targets:

```sh
nom publish --version 0.1.0 --notes "Initial release"
nom publish --version 0.1.0 --target linux-x86_64 --file target/x86_64-unknown-linux-gnu/release/jash
```

## Build from Source

```sh
cargo build --release
./target/release/nom --help
```

## Testing

```sh
cargo test
```

## Organization

**Istanbul University Nano-Optoelectronics Laboratories**
