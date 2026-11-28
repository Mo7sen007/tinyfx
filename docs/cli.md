# CLI Reference

```text
tinyfx <command>

Commands:
  init      Initialize a new tinyfx project
  build     Build the project (expand components, emit HTML/CSS/JS)
  generate  Generate code (components, services, interfaces, pages)
  serve     Serve the project
```

## `tinyfx init`

```bash
tinyfx init <name> [--force]
```

Creates a new TinyFX project from embedded templates, then runs `npm install` inside it.

- Refuses to run when the directory already exists unless `--force` is passed.
- If `npm` is not found, scaffolding still completes and the command prints a warning.

Scaffold contents: `src/pages/index.html` + `index.ts`, `src/components/FeatureCard/`, `src/components/ThemeToggle/`, `src/lib/{dto,models,services,state}/`, `src/styles/main.css`, `src/main.ts`, `tinyfx.toml`, `tsconfig.json`, `package.json`, `AGENTS.md`.

## `tinyfx build`

```bash
tinyfx build [--config tinyfx.toml] [--release] [--phase-one-only] [--assets-dir <path>]
```

Runs the full build pipeline.

| Flag | Effect |
|---|---|
| `--config <path>` | Config file to load (default `tinyfx.toml`) |
| `--release` | Minify output, drop debugger statements, set `__DEV__ = false` |
| `--phase-one-only` | Stop after glue generation and leave `src/tinyfx.gen.ts` on disk |
| `--assets-dir <path>` | Override the configured assets directory for this build |

`--release` and `--phase-one-only` also have config equivalents (`release`, `phase_one_only`) and are OR-ed with the flags.

### Phases

| Phase | Description |
|---|---|
| 0 | Dependency graph — scans the components and pages directories for HTML files and component references |
| 1 | Component compilation — reads templates in dependency order, expands nested components, detects dynamic components, parses `<each>` and `<if>` sites |
| 2 | Page processing — compiles pages, expands components, processes page-level directives, writes resolved HTML to the output directory |
| 3 | Glue generation — writes `src/tinyfx.gen.ts` with imports, directive helpers, wrappers, routes, and the `init()` bootstrap |
| 4 | Asset pipeline — bundles the entry with esbuild, copies styles, static dirs, and assets |

Despite its name, `--phase-one-only` stops after **Phase 3**, because that is where the inspectable glue file is produced. `src/tinyfx.gen.ts` is deleted after a successful Phase 4.

### esbuild resolution

esbuild is located in this order:

1. `node_modules/.bin/esbuild`
2. `esbuild` on `PATH`
3. `npx esbuild`

On Windows the order is `esbuild.exe`, then `esbuild.cmd`. Batch shims are executed through `cmd /C`.

## `tinyfx serve`

```bash
tinyfx serve [--config tinyfx.toml]
```

Runs a build, serves the output directory, and rebuilds on change.

- HTTP server: `http://127.0.0.1:<server.port>` (default `3000`)
- Live-reload WebSocket: `ws://127.0.0.1:<server.reload_port>` (default `3001`)
- Watches the `entry` directory recursively
- Ignores changes to the output directory and to `src/tinyfx.gen.ts`, so builds do not retrigger themselves

## `tinyfx generate` (alias: `tinyfx g`)

```bash
tinyfx generate component <Name> [--dynamic] [--force]
tinyfx generate page <name> [--force]
tinyfx generate service <Name> [--force]
tinyfx generate model <Name> [--force]
tinyfx generate dto <Name> [--force]
tinyfx generate interface <Name> [--force]
```

Subcommand aliases: `component` → `c`, `service` → `s`, `model` → `m`, `dto` → `d`, `interface` → `i`, `page` → `p`.

Generated files:

| Command | Output |
|---|---|
| `component <Name>` | `src/components/<Name>/<Name>.html` |
| `component <Name> --dynamic` | `src/components/<Name>/<Name>.html` + `<Name>.ts` (with `tinyfx-dynamic` on the root) |
| `page <name>` | `src/pages/<name>.html` + `src/pages/<name>.ts` |
| `service <Name>` | `src/lib/services/<kebab>.service.ts` |
| `model <Name>` | `src/lib/models/<kebab>.model.ts` |
| `dto <Name>` | `src/lib/dto/<kebab>.dto.ts` |
| `interface <Name>` | `src/lib/<kebab>.interface.ts` |

Naming rules:

- Components and models use **PascalCase** directories/type names (`userCard` → `UserCard`).
- Pages, models, DTOs, and interfaces use **kebab-case** file names.
- Services strip a trailing `Service`: `AuthService` → `auth.service.ts`, exporting `AuthService`.

`tinyfx generate` walks upward from the current directory until it finds `tinyfx.toml`. Running it outside a project is an error.

## Config Fields (`tinyfx.toml`)

| Field | Type | Default | Description |
|---|---|---|---|
| `entry` | `string` | `"src"` | Source root; watched by `tinyfx serve` |
| `entry_ts` | `string` | `"src/main.ts"` | TypeScript entry point for bundling |
| `out_dir` | `string` | `"dist"` | Build output directory |
| `components` | `string` | `"src/components"` | Component templates directory |
| `styles` | `string` | `"src/styles"` | CSS source directory, copied to `<out_dir>/css` |
| `static_dirs` | `string[]` | `[]` | Extra directories copied verbatim into `<out_dir>` |
| `assets_dir` | `string` | `"src/assets"` | Assets directory, copied to `<out_dir>/assets` |
| `pages` | `string` | `"src/pages"` | Page templates directory |
| `phase_one_only` | `bool` | `false` | Stop after glue generation (debug) |
| `release` | `bool` | `false` | Enable production optimizations |

### `[server]`

| Field | Type | Default | Description |
|---|---|---|---|
| `port` | `integer` | `3000` | HTTP port for `tinyfx serve` |
| `reload_port` | `integer` | `3001` | WebSocket port for live reload |

```toml
[server]
port        = 3000
reload_port = 3001
```

There is no `[router]` section — only hard routing is implemented.
