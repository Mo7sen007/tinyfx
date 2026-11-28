# TinyFX Docs

This folder contains topic-focused documentation that matches the current implementation in the compiler and runtime.

## Sections

- `installation.md`: Install the binary on Linux, macOS, or Windows.
- `introduction.md`: Framework model, architecture split, and design intent.
- `getting-started.md`: Scaffold, run, and first build workflow.
- `cli.md`: Current CLI commands, flags, generator behavior, and config fields.
- `components.md`: Static vs dynamic components, wrappers, `<each>`, `<if>`, and template diagnostics.
- `component-mounting.md`: How TinyFX discovers and mounts components (compile-time discovery, generated mount calls, runtime execution).
- `signals.md`: `signal()` and `effect()` patterns used by runtime and generated glue.
- `dom-helpers.md`: `bindText`, `bindInnerHTML`, `bindAttr`, and `bindClass`.
- `http-client.md`: `createHttp()` usage and discriminated error types.
- `routing.md`: Hard routing model, route param helpers, and `init()` bootstrap.
- `dependency-injection.md`: Context pattern and service-factory approach.

## Source of Truth

When docs conflict, follow implementation in:

- `compiler/src/build/mod.rs` — build phase orchestration
- `compiler/src/build/glue.rs` — generated glue
- `compiler/src/build/wrapper.rs` — per-component mount wrappers
- `compiler/src/config.rs` — `tinyfx.toml` schema
- `runtime/src/index.ts` — public runtime exports

The generated `src/tinyfx.gen.ts` in an actual TinyFX app reflects real emitted behavior. It only exists while a build runs — `tinyfx build` deletes it after bundling. To inspect it, run `tinyfx build --phase-one-only`, which stops after glue generation and leaves the file in place.
