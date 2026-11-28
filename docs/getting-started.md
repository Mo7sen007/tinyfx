# Getting Started

## Requirements

- Node.js 18+ (for `npm install` and esbuild)
- The `tinyfx` binary — see [Installation](installation.md). Rust is not required.

## Scaffold

```bash
tinyfx init my-app
cd my-app
tinyfx serve
```

`tinyfx init` writes the project files, then runs `npm install`. If `npm` is missing the scaffold still succeeds, and the command prints a warning telling you to install dependencies yourself.

`tinyfx serve` runs an initial build, starts the HTTP server on `http://127.0.0.1:3000`, starts the live-reload WebSocket server on port `3001`, and rebuilds on source changes.

## First Build

```bash
tinyfx build
```

Build output:

| Path | Contents |
|---|---|
| `dist/index.html` | Resolved page HTML for `src/pages/index.html` |
| `dist/<name>/index.html` | Resolved page HTML for `src/pages/<name>.html` |
| `dist/js/main.js` | Bundled JavaScript |
| `dist/css/` | Copied stylesheets |
| `dist/assets/` | Copied assets, when `src/assets/` exists |

Page output paths are derived from the file name: `src/pages/blog-post.html` becomes `dist/blog-post/index.html`, and `src/pages/index.html` becomes `dist/index.html`.

`src/tinyfx.gen.ts` is generated during the build and deleted after bundling. Do not edit it, and do not commit it.

## Project Layout

```text
my-app/
├── AGENTS.md
├── package.json
├── tinyfx.toml
├── tsconfig.json
├── src/
│   ├── main.ts
│   ├── pages/
│   │   ├── index.html
│   │   └── index.ts
│   ├── components/
│   │   ├── FeatureCard/
│   │   │   └── FeatureCard.html
│   │   └── ThemeToggle/
│   │       ├── ThemeToggle.html
│   │       └── ThemeToggle.ts
│   ├── lib/
│   │   ├── dto/
│   │   ├── models/
│   │   ├── services/
│   │   ├── state/
│   │   └── utils/
│   └── styles/
│       └── main.css
└── dist/
```

## Static vs Dynamic from Day One

- **Static component**: HTML only, expanded at build time. No `.ts` file.
- **Dynamic component**: HTML with `tinyfx-dynamic` on the root element and a same-name `.ts` module.

Compiler checks:

| Situation | Result |
|---|---|
| `tinyfx-dynamic` without a `.ts` file | **Error** — build fails |
| `.ts` file without `tinyfx-dynamic` | **Warning** — component never mounts |
| Directive markup in a static component | **Warning** — directives are ignored |
| Directive-bound field is not `public` | **Error** — build fails |

## Useful Development Commands

```bash
tinyfx build --release            # minified output, __DEV__ = false
tinyfx build --phase-one-only     # stop after glue generation, keep tinyfx.gen.ts
tinyfx build --assets-dir public  # override the assets directory
tinyfx serve --config tinyfx.toml # custom config path
```

## Next

- [Components](components.md)
- [Signals and effects](signals.md)
- [Routing](routing.md)
