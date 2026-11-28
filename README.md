# TinyFX

A hybrid web framework. The Rust compiler expands components, transforms directives, and generates glue at build time. A small TypeScript runtime provides the browser primitives that remain necessary after compilation.

HTML is the source of truth. Components are static by default and ship zero JavaScript; you opt individual components into runtime behavior.

## Requirements

- **Node.js 18+** — required for `npm install` and for esbuild, which bundles the TypeScript entry point.
- **Rust is not required** to use TinyFX. Prebuilt binaries are published for Linux, macOS, and Windows.

## Install

### Prebuilt binary (recommended)

Linux / macOS:

```bash
curl -fsSL https://github.com/Mo7sen007/tinyfx/releases/latest/download/install.sh | sh
```

Windows (PowerShell):

```powershell
irm https://github.com/Mo7sen007/tinyfx/releases/latest/download/install.ps1 | iex
```

Both scripts download the archive for your platform, verify its SHA-256 checksum, and install `tinyfx` to a user-local directory on your `PATH`.

### From source

```bash
cargo install --path compiler
```

## Quick start

```bash
tinyfx init my-app
cd my-app
tinyfx serve      # builds, watches, and serves on http://localhost:3000
```

## How it works

```
src/components/ + src/pages/
  → Phase 0: dependency graph
  → Phase 1: component compilation
  → Phase 2: page processing
  → Phase 3: tinyfx.gen.ts generation
  → Phase 4: esbuild + asset copy
  → dist/
```

Static components are expanded to plain HTML at build time — no JavaScript ships for them. Dynamic components opt in with `tinyfx-dynamic` on the root element and a sibling `.ts` file.

`src/tinyfx.gen.ts` is generated during Phase 3 and removed again after bundling. Do not edit it, and do not commit it.

## CLI

| Command | Description |
|---|---|
| `tinyfx init <name>` | Scaffold a new project |
| `tinyfx build` | Production build |
| `tinyfx serve` | Dev server with live reload |
| `tinyfx generate c <Name>` | Static component |
| `tinyfx generate c <Name> --dynamic` | Dynamic component |
| `tinyfx generate p <name>` | Page |
| `tinyfx generate s <Name>` | Service |

Full CLI reference → [docs/cli.md](docs/cli.md)

## Documentation

- [Installation](docs/installation.md)
- [Introduction & architecture](docs/introduction.md)
- [Getting started](docs/getting-started.md)
- [CLI reference](docs/cli.md)
- [Components](docs/components.md)
- [Signals & reactivity](docs/signals.md)
- [DOM helpers](docs/dom-helpers.md)
- [HTTP client](docs/http-client.md)
- [Routing](docs/routing.md)
- [Context and services](docs/dependency-injection.md)
- [Component mounting](docs/component-mounting.md)

## Status

| Feature | Status |
|---|---|
| Static component expansion | ✅ |
| Dynamic components | ✅ |
| File-based hard router | ✅ |
| Signals and effects | ✅ |
| `<each>` directive | ✅ |
| `<if>` / `<else>` directive | ✅ |
| Dev server with live reload | ✅ |
| Soft router | 📋 Planned |
| Lazy component loading | 📋 Planned |

## License

MIT
