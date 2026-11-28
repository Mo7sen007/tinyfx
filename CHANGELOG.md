# Changelog

All notable changes to this project are documented here. The format follows
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and this project
adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

## [0.1.0] - 2026-11-28

First official release. Prebuilt binaries are published for Linux, macOS, and
Windows, so Rust is no longer required to use TinyFX.

### Added

- **Prebuilt binaries** for `x86_64`/`aarch64` Linux, `x86_64`/`aarch64` macOS,
  and `x86_64` Windows, published as GitHub Release assets with SHA-256
  checksums.
- `install.sh` (Linux/macOS) and `install.ps1` (Windows) installers.
- `docs/installation.md` covering all three platforms.
- `[server]` config section: `port` and `reload_port` are now honoured by
  `tinyfx serve`. Previously both ports were hardcoded.
- `tinyfx init --force` is documented; the flag itself was previously inert.
- `@utils/*` path alias is now declared in the scaffold's `tsconfig.json`,
  matching the alias esbuild already received.
- Runtime: `isHttpError`, `isTimeoutError`, `isParseError` and the HTTP types
  are exported from the package root.
- Runtime: subpath exports for `./each` and `./context`, plus `types` entries
  for every subpath.
- CI workflow covering Linux and Windows for the compiler, runtime, and e2e
  suites.

### Changed

- **BREAKING:** `{{item.field}}` inside `<each>` now writes `textContent`
  (escaped) instead of `innerHTML`. Use the new triple-brace form
  `{{{item.field}}}` to render markup. This closes an XSS hole where
  user-generated content was injected as HTML.
- `@tinyfx/runtime` version is `0.3.0`; the CLI is `0.1.0`.
- **BREAKING:** the runtime package now uses explicit `.js` extensions in its
  internal imports, so it loads under native Node ESM. Previously it only
  worked through a bundler.
- The Cargo package is named `tinyfx` (was `compiler`). The binary name is
  unchanged.
- The e2e harness is a Node script instead of a `bash -lc` command, so the
  suite runs on Windows.
- Generated `src/tinyfx.gen.ts` is deleted after bundling. It was always
  transient, but docs previously implied it persisted.

### Fixed

- **Windows:** `tinyfx build` failed on every project. The temporary esbuild
  entry embedded an absolute Windows path (`C:\Users\...`) in a JS import
  specifier, where `\U` and friends were parsed as escape sequences. Imports
  are now relative and use forward slashes.
- **Windows:** `node_modules/.bin/esbuild` resolved to the extensionless POSIX
  shim, which is not executable there. Candidate order is now platform-aware
  (`esbuild.exe`, `esbuild.cmd`) and `.cmd`/`.bat` shims run through `cmd /C`.
- **Windows:** the dev-server watcher could loop forever. `canonicalize()`
  returns verbatim `\\?\C:\...` paths while directory notifications may not,
  so the generated-file and output-directory ignore rules never matched. Both
  sides are now normalized.
- **Windows:** compiler warnings printed raw ANSI escapes on consoles without
  virtual-terminal processing. Colour is skipped on Windows and when
  `NO_COLOR` is set.
- A component attribute named `name` shadowed the component lookup key, so
  `<Greeting name="World" />` emitted an unexpanded `<component>` tag. The
  resolved name now uses a reserved internal attribute.
- **`tinyfx build --release` failed on every project.** The compiler passed
  `--tree-shaking=ignore-annotations`, but esbuild only accepts `true`/`false`
  for that flag. `ignore-annotations` is a separate flag and is now passed
  correctly.
- Release builds no longer ship a `main.js.map` left behind by an earlier dev
  build.
- `examples/basic` did not work: `Counter` lacked the `tinyfx-dynamic` marker
  and `Greeting` was both static-with-a-script and tripping the `name`
  collision.
- HTTP requests cancelled by the caller were retried, delaying cancellation by
  `retryDelay * attempts` per attempt.
- `cargo clippy -D warnings` and `cargo fmt --check` are clean.
- CI pins the Rust toolchain (`rust-toolchain.toml`) so lint output does not
  drift with new stable releases, and lints the Windows code paths from Linux.

### Removed

- Stale `di.js`/`di.d.ts` artifacts from the removed dependency-injection
  container no longer ship in the published runtime package.
- `[router]` section removed from the scaffold. Routing mode is not
  configurable and soft routing is not implemented.

[Unreleased]: https://github.com/Mo7sen007/tinyfx/compare/v0.1.0...HEAD
[0.1.0]: https://github.com/Mo7sen007/tinyfx/releases/tag/v0.1.0
