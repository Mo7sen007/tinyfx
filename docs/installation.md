# Installation

TinyFX ships as a single native binary. Rust is **not** required to use it.

## Requirements

| Requirement | Why |
|---|---|
| **Node.js 18+** | `tinyfx init` runs `npm install`, and `tinyfx build` invokes esbuild to bundle TypeScript. |
| **npm** | Installs `@tinyfx/runtime` and `esbuild` into your project. |

`esbuild` is resolved in this order: `node_modules/.bin/esbuild`, then `esbuild` on `PATH`, then `npx esbuild`.

## Linux and macOS

```bash
curl -fsSL https://github.com/Mo7sen007/tinyfx/releases/latest/download/install.sh | sh
```

The script detects your OS and CPU architecture, downloads the matching archive, verifies its SHA-256 checksum, and installs the binary to `~/.local/bin` (override with `TINYFX_INSTALL_DIR`).

If `~/.local/bin` is not on your `PATH`, the script prints the line to add to your shell profile.

Supported targets: `x86_64` and `aarch64` on both Linux and macOS.

## Windows

Run in PowerShell:

```powershell
irm https://github.com/Mo7sen007/tinyfx/releases/latest/download/install.ps1 | iex
```

The script downloads the `x86_64-pc-windows-msvc` archive, verifies the checksum, extracts `tinyfx.exe` to `%LOCALAPPDATA%\TinyFX\bin`, and adds that directory to your user `PATH`.

**Open a new terminal** afterwards — `PATH` changes do not apply to already-running shells.

### Windows notes

- **SmartScreen**: the binaries are not code-signed yet, so the first run may show "Windows protected your PC". Choose **More info → Run anyway**. Code signing is planned.
- **No Visual C++ Redistributable needed**: builds use the static CRT (`+crt-static`), so `tinyfx.exe` is self-contained.
- **Execution policy**: if you save `install.ps1` to disk instead of piping it, you may need
  `powershell -ExecutionPolicy Bypass -File .\install.ps1`.

## From source

Requires a Rust toolchain (1.88+):

```bash
cargo install --path compiler
```

Or build without installing:

```bash
cargo build --manifest-path compiler/Cargo.toml --release
# binary at compiler/target/release/tinyfx
```

## Verify

```bash
tinyfx --version
```

## Next

Continue to [Getting started](getting-started.md).
