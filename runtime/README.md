# @tinyfx/runtime

The TinyFX browser runtime: signals, DOM helpers, a typed HTTP client, router lifecycle utilities, and component/page registration APIs.

Used together with the `tinyfx` compiler, but the modules are plain ESM and can be imported directly.

## Install

```sh
npm install @tinyfx/runtime
```

## Features

- Signals (`signal`, `effect`)
- DOM binding helpers (`bindText`, `bindInnerHTML`, `bindAttr`, `bindClass`)
- Instance management (`registerInstance`, `destroyNode`)
- Typed HTTP client (`createHttp`) with discriminated error types
- Router helpers (`getParam`, `getParams`, `navigate`, `goBack`)
- Lifecycle hooks (`onMount`, `onDestroy`)
- Lightweight `TinyFxContext` (`params`, `navigate`)
- Component registration (`registerComponent`, `getComponentFactory`, `mountComponentByName`, `mountComponentsIn`)
- Page registration (`registerPage`, `getPageModule`, `runPageInit`)
- Mount state tracking (`markMounted`, `isMounted`)
- Path matching (`matchPath`, `splitPath`, `RouteDef`)
- Unified initialization (`init`)

## Usage

### Signals

```ts
import { signal, effect } from "@tinyfx/runtime";

const count = signal(0);

effect(() => {
  console.log("count:", count());
});

count.set(count() + 1);
```

### DOM Bindings

```ts
import { signal, bindText, bindInnerHTML, bindClass, bindAttr } from "@tinyfx/runtime";

const count = signal(0);
const isActive = signal(false);
const html = signal("<strong>hi</strong>");

bindText(el, () => `Count: ${count()}`);      // escaped text
bindInnerHTML(div, () => html());             // renders markup — trusted input only
bindClass(btn, "active", () => isActive());
bindAttr(btn, "disabled", () => count() > 10);
```

Every helper returns an `EffectHandle`. Call it to stop the binding.

### HTTP Client

```ts
import { createHttp, isHttpError } from "@tinyfx/runtime";

const http = createHttp({ baseUrl: "/api", timeout: 5000, retries: 1 });

try {
  const users = await http.get<{ id: number; name: string }[]>("/users");
} catch (err) {
  if (isHttpError(err)) console.error(err.status, err.statusText);
}
```

### TinyFxContext

```ts
import type { TinyFxContext } from "@tinyfx/runtime";

export function init(_el: HTMLElement, ctx: TinyFxContext) {
  console.log(ctx.params);
  ctx.navigate("/about");
}
```

### Lifecycle Hooks

```ts
import { onMount, onDestroy } from "@tinyfx/runtime";

onMount(() => console.log("mounted"));
onDestroy(() => console.log("leaving"));
```

### Component Registration

```ts
import { registerComponent, mountComponentByName } from "@tinyfx/runtime";

registerComponent("MyButton", (el, ctx) => {
  el.addEventListener("click", () => console.log("clicked"));
  return { el };
});

const el = document.querySelector<HTMLElement>("[data-component='MyButton']");
if (el) mountComponentByName("MyButton", el, ctx);
```

The compiler generates this registration automatically for dynamic components. Call it by hand only when mounting HTML you inserted at runtime.

### Page Registration

```ts
import { registerPage } from "@tinyfx/runtime";

registerPage("/", {
  init(_el, _ctx) {
    console.log("home page loaded");
  },
});
```

### Initialization

`tinyfx.gen.ts` calls `init()` automatically. You normally do not call it yourself.

```ts
import { init } from "@tinyfx/runtime";

const ctx = init({ routes, setupDirectives });
```

## API Overview

### Reactivity

- `signal<T>(value)` — callable state; read with `sig()`, write with `sig.set(v)`
- `effect(fn)` — tracks signal reads, returns an `EffectHandle`
- `registerInstance(el, instance)` — register a mounted instance
- `destroyNode(el)` — destroy an instance and its nested components

### DOM Bindings

- `bindText(el, get)` — sets `textContent` (escaped)
- `bindInnerHTML(el, get)` — sets `innerHTML` (renders markup)
- `bindAttr(el, attr, get)` — sets an attribute
- `bindClass(el, cls, get)` — toggles a class

### HTTP

- `createHttp(config?)` — typed client with `get`, `post`, `put`, `patch`, `del`, `delete`
- `isHttpError(err)` / `isTimeoutError(err)` / `isParseError(err)` — error type guards
- Types: `HttpConfig`, `RequestOptions`, `HttpError`, `RequestInterceptor`, `ResponseInterceptor`

### Router

- `getParam(name)`, `getParams()`
- `navigate(path)`, `goBack()`
- `matchPath(def, segments)`, `splitPath(pathname)`

### Lifecycle

- `onMount(fn)`, `onDestroy(fn)`

### Component Registry

- `registerComponent(name, factory)`
- `getComponentFactory(name)`
- `mountComponentByName(name, el, ctx)`
- `mountComponentsIn(root, ctx, names?)`
- `mountComponents(ctx, root?)` — **deprecated**, use `mountComponentsIn()`

### Page Registry

- `registerPage(path, module)`
- `getPageModule(path)`
- `runPageInit(path, ctx)`

### Mount State

- `markMounted(el)` — returns `true` on first call, `false` if already mounted
- `isMounted(el)`

### Bootstrap

- `init(config)` — returns `TinyFxContext | null`

### Types

- `TinyFxContext`, `RouteMap`, `RouteMeta`, `RouteDef`, `InitConfig`, `EffectHandle`

## License

MIT
