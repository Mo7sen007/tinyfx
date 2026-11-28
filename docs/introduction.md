# Introduction

TinyFX is a hybrid web framework with two implemented parts:

- **Rust compiler CLI** (`tinyfx`): handles component and page processing at build time.
- **TypeScript runtime** (`@tinyfx/runtime`): provides browser-side primitives for reactivity, DOM updates, navigation helpers, and HTTP.

## Build-Time First Model

The compiler performs most of the work before the browser runs application code:

1. Build a dependency graph from `src/components/` and `src/pages/`.
2. Compile components in dependency order.
3. Parse and write resolved pages.
4. Generate `src/tinyfx.gen.ts` glue.
5. Run esbuild and copy styles/assets.

`src/tinyfx.gen.ts` exists only during the build. Phase 4 bundles it into `dist/js/main.js`, then the file is deleted. Nothing generated needs to be committed.

## Runtime Scope

The runtime exports:

**Reactivity and DOM**

- `signal`, `effect`, `EffectHandle`
- `bindText`, `bindInnerHTML`, `bindAttr`, `bindClass`

**Instance lifecycle**

- `registerInstance`, `destroyNode`
- `markMounted`, `isMounted`

**Component and page registries**

- `registerComponent`, `getComponentFactory`, `mountComponentByName`, `mountComponentsIn`
- `mountComponents` (deprecated — use `mountComponentsIn`)
- `registerPage`, `getPageModule`, `runPageInit`

**Routing**

- `init`, `InitConfig`
- `getParam`, `getParams`, `navigate`, `goBack`
- `onMount`, `onDestroy`
- `matchPath`, `splitPath`, `RouteDef`
- `TinyFxContext`, `RouteMap`, `RouteMeta`

**HTTP**

- `createHttp`, `HttpConfig`, `RequestOptions`
- `isHttpError`, `isTimeoutError`, `isParseError`, `HttpError`

## What TinyFX Is Optimized For

- HTML-first multi-page applications.
- Compile-time expansion of component templates.
- Explicit state and DOM wiring.
- Opt-in runtime behavior through dynamic components.

## Not Implemented

- **Soft routing.** Navigation is always a full browser page load.
- **Lazy component loading.** Every dynamic component referenced by a page is bundled.
- **Runtime dependency injection.** Use the context object and service factories instead.

`tinyfx.toml` has no `[router]` section, because routing mode is not configurable.
