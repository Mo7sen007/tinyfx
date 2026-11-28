# Component Mounting

TinyFX mounts dynamic components using **compile-time discovery** and **direct mount calls**. The compiler knows every component name, where it appears, and generates targeted mount instructions. The runtime executes them — no blind DOM scanning.

---

## Overview

| Phase | What happens | Where |
|---|---|---|
| **Compile-time** | Compiler scans HTML, finds every dynamic component usage, builds a sorted, deduplicated list of names | `compiler/src/build/` |
| **Runtime** | Generated code calls one mount function per known component name | `src/tinyfx.gen.ts` |

This differs from frameworks that scan the DOM at runtime with `querySelectorAll("[data-component]")`. TinyFX generates one targeted query per known component name.

---

## Compile-Time Discovery

### Step 1: Dependency Graph

The build scans the components and pages directories and extracts each component's references to other components.

```
src/components/Chat/Chat.html              → references: ChatMessage
src/components/ChatMessage/ChatMessage.html → references: (none)
src/pages/index.html                        → references: Chat
```

### Step 2: Component Compilation

Components are compiled in dependency order. For each component the compiler determines:

- **Is it dynamic?** — does the root element have `tinyfx-dynamic`?
- **Directive sites** — where are the `<each>` and `<if>` blocks?
- **Dynamic component names** — which dynamic components appear inside `<each>` templates and `<if>` branches?

The result is a `CompiledComponent` struct:

```rust
pub struct CompiledComponent {
    pub name: String,              // "Chat"
    pub path: PathBuf,             // src/components/Chat/Chat.html
    pub html: String,              // fully expanded template
    pub is_dynamic: bool,          // true
    pub each_sites: Vec<EachSite>, // <each> blocks inside
    pub if_sites: Vec<IfSite>,     // <if> blocks inside
}
```

### Step 3: Stamping `data-component`

For every dynamic component usage, the compiler injects `data-component` into the rendered root element:

```html
<!-- Source -->
<button class="theme-toggle" tinyfx-dynamic>
  <i class="fa-solid fa-moon"></i>
</button>

<!-- Compiled output -->
<button class="theme-toggle" tinyfx-dynamic data-component="ThemeToggle">
  <i class="fa-solid fa-moon"></i>
</button>
```

This attribute is the **mount marker** and the query selector used by generated code. Do not write it by hand — the compiler adds it.

### Step 4: Collecting All Dynamic Names

The glue generator (`glue.rs`) collects every dynamic component name from three sources:

1. **Top-level components** — every component with `is_dynamic: true` in the registry
2. **`<each>` templates** — `EachSite.dynamic_component_names`
3. **`<if>` branches** — `IfBranch.dynamic_component_names`

The result is a sorted, deduplicated list, e.g. `["Chat", "ThemeToggle", "UserProfile"]`.

---

## Code Generation

### Imports

`tinyfx.gen.ts` imports only what the page actually needs:

```typescript
import { init, registerComponent, registerPage, markMounted, navigate } from "@tinyfx/runtime";
import type { TinyFxContext, RouteDef } from "@tinyfx/runtime";
```

`effect` is added only when a signal-based directive exists. `mountComponentByName` is added only when dynamic components exist.

### Locally emitted helpers

Some helpers are generated **into** the file rather than imported, so unused runtime code is never pulled into the bundle:

```typescript
const __componentInstances = new WeakMap<HTMLElement, { destroy?: () => void }>();

function __registerInstance(el: HTMLElement, instance: { destroy?: () => void }): void { ... }
function __destroyNode(el: HTMLElement): void { ... }

function mountComponent(module: ComponentModule, el: HTMLElement, ctx: TinyFxContext) {
  if (!markMounted(el)) return undefined;
  if (typeof module.mount === "function") {
    const inst = module.mount(el, ctx);
    __registerInstance(el, inst);
    return inst;
  }
  if (typeof module.init === "function") {
    module.init(el, ctx);
  }
  return undefined;
}
```

`mountComponent` is **not** a runtime export. The runtime does export `registerInstance` and `destroyNode` (`@tinyfx/runtime`), but the generated glue defines its own copies so it stays self-contained.

### Bootstrap Mount Calls

```typescript
const boot = () => {
  const ctx = init({ routes, setupDirectives });
  if (!ctx) return;

  document.querySelectorAll<HTMLElement>("[data-component='Chat']").forEach((el) => {
    __mount_Chat(el, ctx);
  });
  document.querySelectorAll<HTMLElement>("[data-component='ThemeToggle']").forEach((el) => {
    __mount_ThemeToggle(el, ctx);
  });
};
```

Key properties:

- **`querySelectorAll`, not `querySelector`** — handles multiple instances
- **Per-component query** — targeted, not a blind scan
- **Early return on null** — if no route matched, nothing mounts

### Per-Component Wrappers

```typescript
function __mount_Chat(el: HTMLElement, ctx: TinyFxContext): any {
  const inst = mountComponent(ChatModule, el, ctx);
  if (!inst) return null;

  // <each> site
  const __nodes_chat_each_0 = new Map<string, NodeRecord_chat_each_0>();
  const __each_chat_each_0 = el.querySelector<HTMLElement>("[data-each='chat_each_0']");
  if (__each_chat_each_0) {
    effect(() => __reconcile_chat_each_0(__each_chat_each_0, inst.messages(), ctx, __nodes_chat_each_0));
  }

  // <if> site
  effect(() => __toggle_chat_if_0(inst));

  return inst;
}
```

The wrapper:

1. Mounts the module through `mountComponent`
2. Registers the instance for lifecycle tracking
3. Wires directive sites to instance fields

### `<each>` Template Mounts

Item markup is emitted once into a `<template>` element at the end of `<body>`:

```html
<template id="fx-tmpl-chat_each_0"><div class="msg" data-fx="0">...</div></template>
```

Reconciliation clones it instead of parsing HTML at runtime:

```typescript
const frag = __tmpl.content.cloneNode(true) as DocumentFragment;
```

Components inside the template are mounted per inserted item:

```typescript
record.el.querySelectorAll<HTMLElement>("[data-component='ChatMessage']").forEach((node) => {
  __mount_ChatMessage(node, ctx);
});
```

### `<if>` Branch Mounts

When a branch becomes visible, its components mount:

```typescript
activeBranch.querySelectorAll<HTMLElement>("[data-component='UserProfile']").forEach((node) => {
  __mount_UserProfile(node, ctx);
});
```

---

## Runtime Execution

```
DOMContentLoaded
    ↓
boot()
    ↓
init({ routes, setupDirectives })
    ├── Match URL against routes
    ├── Init lifecycle hooks (onMount/onDestroy)
    ├── Highlight active <a> links
    ├── Set route params
    ├── Run setupDirectives(ctx) — page-level <each>/<if> wiring
    └── Run page init()
    ↓
Returns TinyFxContext | null
    ↓ (if not null)
Generated mount calls
    ├── querySelectorAll("[data-component='Chat']") → __mount_Chat(el, ctx)
    └── ...
```

`init()` does **not** mount components. It returns the context; the generated `boot()` uses it to run the mount calls.

### Mount Protection

`markMounted()` uses a `WeakSet<HTMLElement>`:

```typescript
if (!markMounted(el)) return undefined; // already mounted, skip
```

This is the only guard against re-mounting. There is no `data-tinyfx-mounted` attribute — the `WeakSet` is invisible to the DOM and is garbage collected with the element.

### Instance Lifecycle

Instances are tracked in a `WeakMap<HTMLElement, Instance>`. When a node is removed by `<each>` reconciliation, its `destroy()` runs automatically:

```typescript
function __destroyNode(el: HTMLElement): void {
  const inst = __componentInstances.get(el);
  inst?.destroy?.();
  __componentInstances.delete(el);
  el.querySelectorAll("[data-component]").forEach((child) => { /* ... */ });
}
```

---

## Mount Ordering

Components mount in **alphabetical order by name**, sorted during code generation:

```typescript
document.querySelectorAll<HTMLElement>("[data-component='Button']").forEach(...);
document.querySelectorAll<HTMLElement>("[data-component='Chat']").forEach(...);
document.querySelectorAll<HTMLElement>("[data-component='ThemeToggle']").forEach(...);
```

Within one instance:

1. `mount()` / `init()` runs
2. `<each>` sites are wired (effects created)
3. `<if>` sites are wired
4. The instance is returned

---

## Edge Cases

### Multiple Instances of the Same Component

```html
<Chat />
<Chat />
<Chat />
```

Each `__mount_Chat` call receives a different `el` and creates an independent instance with its own directive wiring and node map.

### Nested Components

A static nested component is already expanded into the HTML, so it mounts as part of its parent's query. A dynamic nested component gets its own `data-component` attribute and is mounted by its own generated call. Alphabetical ordering means `Chat` mounts before `ChatMessage`.

### Components Inside `<each>` Loops

Not present at initial mount. They are mounted during reconciliation as items are inserted.

### Components Inside `<if>` Branches

Rendered but `hidden` at mount time. They mount when the branch becomes visible.

---

## Runtime API

### Used by generated code

| Export | Purpose |
|---|---|
| `init(config)` | Route matching, lifecycle, params, page init |
| `registerComponent(name, factory)` | Register a mount factory by name |
| `registerPage(path, module)` | Register a page module by route |
| `markMounted(el)` | Prevent double-mounting |
| `navigate(path)` | Navigation helper |
| `effect(fn)` | Reactive wiring for signal-based directives |
| `mountComponentByName(name, el, ctx)` | Mount one component by name |

### Escape hatches (for runtime-inserted HTML)

| Export | Purpose |
|---|---|
| `mountComponentByName(name, el, ctx)` | Mount a single component on a specific element |
| `mountComponentsIn(root, ctx, names?)` | Mount all components in a subtree, optionally filtered |
| `registerInstance(el, instance)` | Register an instance for lifecycle tracking |
| `destroyNode(el)` | Destroy a node and its nested components |

### Deprecated

| Export | Replacement |
|---|---|
| `mountComponents(ctx, root?)` | `mountComponentsIn()` or generated mount calls |

### When to Use Escape Hatches

```typescript
// HTML fetched from the server and inserted at runtime
const response = await fetch("/fragment");
container.innerHTML = await response.text();

mountComponentsIn(container, ctx, ["Chat", "UserProfile"]);
```

`mountComponentsIn` invokes the registered factories directly. Factories generated by
the compiler call `markMounted`, so elements that are already mounted are skipped.

---

## Migration Notes

### `init()` return type

`init()` returns `TinyFxContext | null`. The old `InitResult` with an `instances` field was removed, because generated code handles mounting directly.

### Page-level `<if>` toggles

Toggle functions for page-level `<if>` sites accept `ctx: TinyFxContext`, because they mount components inside branches.

### No `registry` variable

Generated code calls `__mount_ComponentName` directly. The old generated `registry` lookup was undefined and broken.
