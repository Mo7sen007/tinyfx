# TinyFX Agent Guide

## What This Project Is

TinyFX is a hybrid framework with two parts:
- **Rust CLI compiler** (`compiler/`): scans files, builds dependency graphs, compiles components, processes pages and directives, generates `tinyfx.gen.ts`, and runs bundling and copy phases.
- **TypeScript runtime** (`@tinyfx/runtime`): provides explicit reactivity and browser helpers used by generated glue and app code.

TinyFX targets HTML-first multi-page applications where compile-time transformation handles most work and runtime code mounts focused behavior.

## Toolchain Requirements

- **Node.js 18+** — required for `npm install` and for esbuild, which bundles the TypeScript entry.
- **Rust 1.88+** — required only to build the compiler from source. End users install a prebuilt binary (see `docs/installation.md`).
- The compiler runs on Linux, macOS, and Windows. Windows-specific code paths (esbuild shim resolution, path handling, watcher path normalization) are covered by CI on `windows-latest` — keep them working.

## Repository Structure

```text
tinyfx/
├── AGENTS.md
├── README.md
├── tinyfx.toml
├── compiler/
│   ├── src/
│   │   ├── main.rs
│   │   ├── config.rs
│   │   ├── init.rs
│   │   ├── generate.rs
│   │   ├── build/
│   │   │   ├── mod.rs
│   │   │   ├── dependency_graph.rs
│   │   │   ├── component.rs
│   │   │   ├── pages.rs
│   │   │   ├── each.rs
│   │   │   ├── conditional.rs
│   │   │   ├── each_codegen.rs
│   │   │   ├── conditional_codegen.rs
│   │   │   ├── wrapper.rs
│   │   │   └── glue.rs
│   │   └── serve/
│   └── templates/
├── runtime/
│   └── src/
│       ├── index.ts
│       ├── signals.ts
│       ├── dom.ts
│       ├── each.ts
│       ├── http/
│       ├── router/
│       ├── context.ts
│       ├── init.ts
│       ├── registry.ts
│       ├── page-registry.ts
│       └── mount-state.ts
├── docs/
└── examples/
```

## Build Pipeline

| Phase | Description | Owning file |
|---|---|---|
| 0 | Build dependency graph from component/page templates | `compiler/src/build/dependency_graph.rs` |
| 1 | Compile component templates, expand nested usage, detect dynamic, parse component directive sites | `compiler/src/build/component.rs` |
| 2 | Parse and resolve pages, process page directives, write output HTML | `compiler/src/build/pages.rs` |
| 3 | Generate `src/tinyfx.gen.ts` (imports, directive helpers, wrappers, registry, routes, bootstrap) | `compiler/src/build/glue.rs` |
| 4 | Bundle TypeScript and copy static/style/assets output | `compiler/src/build/mod.rs` |

## Configuration (`tinyfx.toml`)

```toml
entry        = "src"
entry_ts     = "src/main.ts"
out_dir      = "dist"
components   = "src/components"
styles       = "src/styles"
static_dirs  = ["public"]
assets_dir   = "src/assets"
pages        = "src/pages"
phase_one_only = false
release      = false

[server]
port        = 3000
reload_port = 3001
```

| Field | Type | Default | Description |
|---|---|---|---|
| `entry` | string | `"src"` | Source directory; watched by `tinyfx serve` |
| `entry_ts` | string | `"src/main.ts"` | TypeScript entry point |
| `out_dir` | string | `"dist"` | Build output directory |
| `components` | string | `"src/components"` | Components directory |
| `styles` | string | `"src/styles"` | Styles directory |
| `static_dirs` | string[] | `[]` | Additional static directories to copy |
| `assets_dir` | string | `"src/assets"` | Assets directory to copy to output |
| `pages` | string | `"src/pages"` | Pages directory |
| `phase_one_only` | bool | `false` | Stop after Phase 3 (glue generation) and leave `tinyfx.gen.ts` on disk |
| `release` | bool | `false` | Enable production optimizations |
| `server.port` | int | `3000` | HTTP port for `tinyfx serve` |
| `server.reload_port` | int | `3001` | Live-reload WebSocket port |

There is no `[router]` section — only hard routing is implemented.

## CLI Commands

```bash
# Initialize a new project
tinyfx init <name>

# Build the project
tinyfx build [--config tinyfx.toml] [--release] [--phase-one-only] [--assets-dir <path>]

# Dev server with live reload
tinyfx serve [--config tinyfx.toml]

# Generate scaffolding (alias: g)
tinyfx generate component <Name> [--dynamic] [--force]   # alias: c
tinyfx generate page <name> [--force]                     # alias: p
tinyfx generate service <Name> [--force]                  # alias: s
tinyfx generate model <Name> [--force]                    # alias: m
tinyfx generate dto <Name> [--force]                      # alias: d
tinyfx generate interface <Name> [--force]                # alias: i
```

## Project File Structure

```text
my-app/
├── tinyfx.toml
├── tsconfig.json
├── package.json
└── src/
    ├── main.ts                    # Entry point (bootstraps via tinyfx.gen.ts)
    ├── tinyfx.gen.ts              # Generated during build, deleted after bundling — DO NOT EDIT, DO NOT COMMIT
    ├── pages/
    │   ├── index.html             # Page HTML with <page> root
    │   └── index.ts               # Page init function
    ├── components/
    │   ├── FeatureCard/
    │   │   └── FeatureCard.html   # Static component (HTML-only)
    │   └── ThemeToggle/
    │       ├── ThemeToggle.html   # Dynamic component HTML
    │       └── ThemeToggle.ts     # Dynamic component logic
    ├── lib/
    │   ├── models/                # Frontend model classes
    │   ├── dto/                   # API DTO types
    │   ├── state/                 # Shared signals
    │   └── services/              # Service factory functions
    ├── styles/
    │   └── main.css
    └── assets/                    # Static assets copied to output
```

## Runtime Exports

All exports come from `@tinyfx/runtime`:

### Reactivity
| Export | Purpose |
|---|---|
| `signal<T>(v: T)` | Create a reactive signal; call to read, `.set()` to write |
| `effect(fn)` | Run `fn`, re-run on signal updates, and return a cleanup handle |

### DOM Bindings
| Export | Purpose |
|---|---|
| `bindText(el, get)` | Bind `textContent` to a reactive getter (HTML-safe, entities escaped) |
| `bindInnerHTML(el, get)` | Bind `innerHTML` to a reactive getter (renders markup — use only for trusted/sanitized HTML) |
| `bindAttr(el, attr, get)` | Bind an attribute to a reactive getter |
| `bindClass(el, cls, get)` | Toggle a CSS class based on a boolean getter |

### Component Lifecycle
| Export | Purpose |
|---|---|
| `registerInstance(el, instance)` | Register a mounted component instance |
| `destroyNode(el)` | Destroy a component and all nested components |
| `markMounted(el)` | Mark element as mounted (prevents double-mount) |
| `isMounted(el)` | Check if element has been marked as mounted |

### Component Registry
| Export | Purpose |
|---|---|
| `registerComponent(name, factory)` | Register a component factory by name |
| `getComponentFactory(name)` | Retrieve a registered component factory |
| `mountComponentByName(name, el, ctx)` | Mount a single component by name (escape hatch) |
| `mountComponentsIn(root, ctx, names?)` | Mount all components in a subtree (escape hatch) |
| `mountComponents(ctx, root?)` | **Deprecated** — use `mountComponentsIn()` instead |

### Page Registry
| Export | Purpose |
|---|---|
| `registerPage(path, module)` | Register a page module by route path |
| `getPageModule(path)` | Retrieve a registered page module |
| `runPageInit(path, ctx)` | Run the `init()` function for a page |

### Router
| Export | Purpose |
|---|---|
| `init(config)` | Bootstrap the application; returns `TinyFxContext \| null` (called by generated code) |
| `getParam(key)` | Get a single route param from the current URL |
| `getParams()` | Get all route params as an object |
| `navigate(path)` | Navigate to a path (full page load) |
| `goBack()` | Go back in browser history |
| `matchPath(def, segments)` | Match a route definition against path segments |
| `splitPath(pathname)` | Split a pathname into segments |

### Lifecycle Hooks
| Export | Purpose |
|---|---|
| `onMount(fn)` | Register callback for when page is mounted (DOM ready) |
| `onDestroy(fn)` | Register callback for when user navigates away |

### Types
| Export | Purpose |
|---|---|
| `TinyFxContext` | Context with `params` and `navigate` |
| `RouteMap` | Full route map type (`Record<string, RouteMeta>`) |
| `RouteMeta` | Single route metadata (`{ page, path }`) |
| `RouteDef` | Route definition for matching (`{ staticSegments, paramNames }`) |
| `InitConfig` | Init configuration (`{ routes, setupDirectives? }`) |

### HTTP
| Export | Purpose |
|---|---|
| `createHttp(config)` | Create a typed HTTP client around `fetch` |
| `isHttpError(err)` | Type guard for HTTP errors (4xx / 5xx) |
| `isTimeoutError(err)` | Type guard for timeout errors |
| `isParseError(err)` | Type guard for JSON parse errors |

## Reactivity System

### Signals

Signals are explicit callable state holders — no proxies, no magic.

```typescript
// Creating a signal
const count = signal(0);

// Reading a signal (call it like a function)
console.log(count()); // 0

// Updating a signal
count.set(1);
```

Key mechanics:
- `signal<T>(v: T)` returns a callable function with a `.set()` method
- `Object.is` check prevents unnecessary re-runs on identical values
- Signals auto-register the active effect as a subscriber when read

### Effects

```typescript
const dispose = effect(() => {
  console.log(`count = ${count()}`); // Logs on creation and whenever count changes
});

// later
dispose();
```

- Every signal read while `fn` runs is tracked
- The effect re-runs when any of those signal values change
- Effects run immediately when created
- `effect()` returns an unsubscribe function; call it in `destroy()` when needed

### DOM Bindings

All three use `effect()` internally for reactivity:

```typescript
// bindText — updates textContent reactively (HTML entities escaped)
bindText(span, () => `Count: ${count()}`);

// bindInnerHTML — updates innerHTML reactively (renders markup — trusted HTML only)
bindInnerHTML(div, () => sanitize(content()));

// bindAttr — updates an attribute reactively
bindAttr(document.body, "data-theme", () => isDark() ? "dark" : "light");

// bindClass — toggles a CSS class based on a boolean signal
bindClass(panel, "is-open", () => open());

// all bind helpers return an unsubscribe handle
const stop = bindText(span, () => `Count: ${count()}`);
stop();
```

## Pages

Pages are HTML files in `src/pages/` with a `<page>` root element:

```html
<!-- src/pages/index.html -->
<page route="/" title="Home">
  <head>
    <meta name="description" content="My app homepage">
  </head>
  <main class="home">
    <h1>Welcome</h1>
    <Chat />
  </main>
</page>
```

```html
<!-- src/pages/blog-post.html -->
<page route="/blog/:slug" title="Blog Post">
  <head>
    <meta name="description" content="My blog post">
    <meta property="og:image" content="/assets/blog-og.png">
    <link rel="stylesheet" href="/css/blog.css">
  </head>
  <main class="blog-post">
    <h1>Blog Post</h1>
    <article>Content here</article>
  </main>
</page>
```

### Page Attributes

| Attribute | Purpose |
|---|---|
| `route` | URL path for the hard router. Derived from the file path when omitted. |
| `title` | Page title used in `<title>` tag (optional, falls back to filename) |
| `layout` | Wrap page body in a layout component (optional) |

### Page Output Paths

Output paths come from the source **file path**, not the `route` attribute:

| Source | Output |
|---|---|
| `src/pages/index.html` | `dist/index.html` |
| `src/pages/about.html` | `dist/about/index.html` |
| `src/pages/blog.html` (route `/blog/:slug`) | `dist/blog/index.html` |

A parameterized page produces one static file, so a plain static server returns 404 for `/blog/hello`.

### `<main>` Guard

If a page body has no `<main>` element, the compiler wraps the body in `<main>` and warns. Add `<main>` explicitly to control structure.

### `<head>` Block

Pages can include a `<head>` block inside `<page>`. The compiler merges it with required essentials:

- `<meta charset="UTF-8">` — always present
- `<meta name="viewport">` — always present
- `<title>` — from the `title` attr, or derived from the filename
- `<link rel="stylesheet" href="/css/main.css">` — always present
- User content — passed through as-is (meta tags, stylesheets, scripts, etc.)

If no `<head>` block is provided, the compiler generates a minimal one with essentials.

Because user lines pass through verbatim, declaring your own `<meta charset>`, `<meta name="viewport">`, or `<title>` produces a duplicate tag. Use the `title` attribute instead.

Any `{{...}}` placeholders left over after directive processing are stripped from the output.

### Per-Page Stylesheets

Add `<link rel="stylesheet">` in the `<head>` block. The compiler appends them and always includes `/css/main.css` (duplicates are removed):

```html
<head>
  <link rel="stylesheet" href="/css/blog.css">
</head>
```

Page TypeScript files export an `init` function:

```typescript
// src/pages/blog-post.ts
import { onMount, onDestroy, getParam } from "@tinyfx/runtime";
import type { TinyFxContext } from "@tinyfx/runtime";

export function init(_el: HTMLElement, ctx: TinyFxContext): void {
  onMount(() => {
    const slug = getParam("slug"); // "hello-world" on /blog/hello-world
    console.log("Loading post:", slug);
  });

  onDestroy(() => {
    console.log("Leaving blog post page");
  });
}
```

### Routing

The router is a **hard router** — navigation always triggers a full browser page load:

```typescript
import { navigate, goBack } from "@tinyfx/runtime";

navigate("/blog/hello-world"); // Full page load
goBack(); // Browser back
```

Active link highlighting is automatic — `<a>` elements matching the current path get `data-active="true"`.

## Components

### Static Components (Default)

Static components are expanded at build time into plain HTML. No `.ts` file needed.

```html
<!-- src/components/FeatureCard/FeatureCard.html -->
<div class="feature-card">
  <div class="feature-icon">
    <i class="{{icon}}"></i>
  </div>
  <h3 class="feature-title">{{title}}</h3>
  <p class="feature-description">{{description}}</p>
</div>
```

Usage in a page (compiler substitutes `{{...}}` with attribute values):

```html
<page route="/" title="Home" layout="">
  <head>
    <meta name="description" content="My app homepage">
  </head>
  <FeatureCard icon="fa-star" title="Fast" description="Blazing speed" />
</page>
```

Rules for static components:

- NEVER create a `.ts` file for a static component.
- Attributes are **not** copied onto the rendered root element — a component cannot read its own usage attributes at runtime. Pass data through tokens (build time) or shared signals (runtime).
- A `name` attribute is safe: the resolved component name lives in a reserved internal attribute, so `<Greeting name="World" />` expands correctly and substitutes `{{name}}`.
- `<slot></slot>`, `<slot/>`, and `<slot />` are replaced with the usage-site inner content.
- Nested expansion is capped at 500 iterations; exceeding it errors on a likely circular reference.

### Dynamic Components

Dynamic components require **both** `tinyfx-dynamic` on the root element **and** a sibling same-name `.ts` file:

```html
<!-- src/components/ThemeToggle/ThemeToggle.html -->
<button class="theme-toggle" tinyfx-dynamic aria-label="Toggle theme">
  <i class="fa-solid fa-moon"></i>
</button>
```

```typescript
// src/components/ThemeToggle/ThemeToggle.ts
import { effect } from "@tinyfx/runtime";
import type { TinyFxContext } from "@tinyfx/runtime";
import { theme } from "@state/theme.state";

export class ThemeToggle {
  private icon: HTMLElement | null = null;

  constructor(public el: HTMLElement, public ctx: TinyFxContext) {}

  init(): void {
    this.icon = this.el.querySelector("i");

    effect(() => {
      const isDark = theme() === "dark";
      if (this.icon) {
        this.icon.className = isDark ? "fa-solid fa-sun" : "fa-solid fa-moon";
      }
    });

    this.el.addEventListener("click", () => {
      theme.set(theme() === "dark" ? "light" : "dark");
    });
  }

  destroy?(): void {
    // cleanup
  }
}

export function mount(el: HTMLElement, ctx: TinyFxContext) {
  const inst = new ThemeToggle(el, ctx);
  inst.init();
  return inst;
}
```

Dynamic component patterns:

**Class-based** (for components with state and lifecycle):
```typescript
export class ComponentName {
  // public signals for directive access
  public items = signal<Item[]>([]);
  // private signals for internal state
  private loading = signal(false);

  constructor(public el: HTMLElement, public ctx: TinyFxContext) {}

  init(): void {
    // setup event listeners, effects, etc.
  }

  destroy?(): void {
    // cleanup
  }
}

export function mount(el: HTMLElement, ctx: TinyFxContext) {
  const inst = new ComponentName(el, ctx);
  inst.init();
  return inst;
}
```

**Function-based** (for simple components without lifecycle):
```typescript
export function mount(el: HTMLElement) {
  const count = signal(0);

  el.querySelector("#increment")?.addEventListener("click", () => count.set(count() + 1));

  effect(() => {
    el.querySelector("#count")!.textContent = String(count());
  });
}
```

### Component Communication

1. **Shared signals** in `src/lib/state/`:
```typescript
// src/lib/state/app.state.ts
import { signal } from "@tinyfx/runtime";
export const currentUser = signal<string | null>(null);
```

2. **HTML attributes** for parent-to-child data (static components):
```html
<UserCard name="Alice" role="admin" />
```

3. **Custom DOM events** for child-to-parent notifications:
```typescript
// Child dispatches event
this.el.dispatchEvent(
  new CustomEvent("message:sent", {
    detail: { content: "hello" },
    bubbles: true,
  }),
);

// Parent listens
this.el.addEventListener("message:sent", (event: Event) => {
  const custom = event as CustomEvent<{ content: string }>;
  console.log(custom.detail.content);
});
```

### Component Wrapper System

For each dynamic component, the compiler generates a `__mount_ComponentName` wrapper in `tinyfx.gen.ts`:

```typescript
function __mount_Chat(el: HTMLElement, ctx: TinyFxContext): any {
  const inst = mountComponent(ChatModule, el, ctx);
  if (!inst) return null;

  const __nodes_chat_each_0 = new Map<string, NodeRecord_chat_each_0>();
  const __each_chat_each_0 = el.querySelector<HTMLElement>("[data-each='chat_each_0']");
  if (__each_chat_each_0) {
    effect(() => __reconcile_chat_each_0(__each_chat_each_0, inst.messages(), ctx, __nodes_chat_each_0));
  }

  return inst;
}
```

Critical scoping rule:
- Wrappers use `el.querySelector(...)`, **not** `document.querySelector(...)`, so each component instance wires its own subtree.

Note: `mountComponent`, `__registerInstance`, and `__destroyNode` are emitted **into** `tinyfx.gen.ts`, not imported from the runtime. The runtime does export `registerInstance`/`destroyNode`, but generated glue stays self-contained so unused runtime code is not bundled.

## Directives

### `<each>`

Supported `of` forms:
- Signal call: `items()` — reactive, re-renders on `.set()`
- Plain expression: `items` — renders once (compiler warns)
- Integer count: `10` — renders once, `0..10`
- Range: `1..5` — renders once

```html
<each of="messages()" as="message" key="id">
  <ChatMessage username="{{message.username}}" content="{{message.content}}" />
</each>
```

Required and optional attributes:
- `of` — required, loop source
- `as` — required, loop variable name
- `key` — optional. When missing the compiler **warns** and falls back to index keys, which are not stable under reordering. Always prefer a real backend identity field such as `id`.
- Any other attribute (e.g. `class`) is copied onto the generated `data-each` container.

Binding syntax:
- `{{item.field}}` → `textContent` (escaped). Safe default for user data.
- `{{{item.field}}}` → `innerHTML` (renders markup). Only for trusted or sanitized HTML.
- Attribute bindings such as `class="{{item.kind}}"` always go through `setAttribute` and are escaped.

Template diagnostics the compiler reports:
- single braces `{expr}` — likely a typo for `{{expr}}`
- `{expr}` in `of` — reported as an error
- duplicate field — the same field bound on multiple elements; only the first updates
- plain identifier source — renders once; use `items()` for reactivity

Compiler behavior:
- Replaces directive site with: `<div data-each="SITE_ID" ...></div>`
- Emits item markup once into `<template id="fx-tmpl-SITE_ID">` at the end of `<body>`
- Stamps tags inside the template with `data-fx="N"` indices
- Generates `__create_*`, `__update_*`, and `__reconcile_*` functions that clone the template via `content.cloneNode(true)`
- Signal sources use `effect()` for reconciliation; plain and range sources do not

Layout note:
- `data-each` wrapper can affect flex/grid layout
- Use `display: contents` on the generated wrapper selector when needed:
```css
[data-each="chat_each_0"] {
  display: contents;
}
```

### `<if>`

```html
<if condition="isLoggedIn()">
  <Dashboard />
<else>
  <Login />
</if>
```

Chains are supported:

```html
<if condition="isAdmin()">
  <AdminPanel />
<else-if condition="isLoggedIn()">
  <Dashboard />
<else>
  <Login />
</if>
```

Compiler behavior:
- Pre-renders all branches into HTML
- Wraps each branch with `data-branch` and initial `hidden` state
- Generates a `__toggle_*` function
- Signal-based conditions use `effect()`; plain conditions do not

## HTTP Client

```typescript
import { createHttp } from "@tinyfx/runtime";

const http = createHttp({
  baseUrl: "/api",
  timeout: 5000,
  retries: 1,
  retryDelay: 1000,
  headers: { "X-Custom-Header": "value" },
  requestInterceptors: [
    (url, options) => ({
      url,
      options: { ...options, headers: { ...options.headers, Authorization: "Bearer token" } },
    }),
  ],
  responseInterceptors: [
    // Receive a CLONE of the response — read-only observers only.
    // Return value is not used; interceptors cannot transform the response.
    (response) => {
      console.log(response.status);
    },
  ],
});

// Usage
const users = await http.get<UserDto[]>("/users");
const created = await http.post<UserDto>("/users", body);
const updated = await http.put<UserDto>(`/users/${id}`, body);
const patched = await http.patch<UserDto>(`/users/${id}`, body);
await http.delete(`/users/${id}`);
// or
await http.del(`/users/${id}`);

// With per-request options
const result = await http.get<UserDto>(`/users/${id}`, {
  params: { include: "profile" },
  timeout: 10000,
  signal: abortController.signal,
});

// Raw body (no JSON serialization)
const formData = new FormData();
formData.append("file", file);
await http.post("/upload", formData, { json: false });
```

HTTP error types (discriminated union):
```typescript
type HttpError =
  | { kind: "http"; status: number; statusText: string; url: string; method: string; response?: Response }
  | { kind: "timeout"; url: string; timeout: number }
  | { kind: "parse"; message: string; url: string };

// Type guards (import from "@tinyfx/runtime")
isHttpError(err);     // HTTP error (4xx, 5xx)
isTimeoutError(err);  // Request timeout
isParseError(err);    // JSON parse failure
```

Retries apply to non-HTTP failures (network, timeout, parse) and `5xx` responses. `4xx` responses are never retried, and a cancelled request is never retried.

Response parsing is driven by `Content-Type`: `application/json` → parsed JSON (empty body → `undefined`), `text/*` → raw text, anything else → text when readable.

## Lib Folder and Alias Rules

```text
src/lib/
├── models/     # Frontend model classes (built from DTOs)
├── dto/        # Raw API response types
├── state/      # Shared signals and global state
├── services/   # HTTP client wrappers and business logic
└── utils/      # Shared utility functions (formatBytes, truncateName, etc.)
```

Alias requirements (declared in `tsconfig.json` and passed to esbuild as `--alias`):
- `@models/*` -> `src/lib/models/*`
- `@dto/*` -> `src/lib/dto/*`
- `@state/*` -> `src/lib/state/*`
- `@services/*` -> `src/lib/services/*`
- `@utils/*` -> `src/lib/utils/*`

```typescript
import { User } from "@models/user.model";
import type { UserDto } from "@dto/user.dto";
import { currentUser } from "@state/app.state";
import { createUserService } from "@services/user.service";
import { formatBytes } from "@utils/formatBytes";
```

### Shared Utilities Rule

Utility functions that are used in more than one component **must** live in `src/lib/utils/` and be imported via the `@utils/*` alias. Do not copy-paste helper functions into multiple component `.ts` files — the bundler includes each file independently, so duplicated functions appear in the output bundle multiple times.

```typescript
// GOOD — shared, imported once, bundled once
// src/lib/utils/formatBytes.ts
export function formatBytes(bytes: number): string { /* ... */ }

// src/components/Chat/Chat.ts
import { formatBytes } from "@utils/formatBytes";

// src/components/FileList/FileList.ts
import { formatBytes } from "@utils/formatBytes";

// BAD — duplicated in bundle
// src/components/Chat/Chat.ts
function formatBytes(bytes: number): string { /* ... */ }

// src/components/FileList/FileList.ts
function formatBytes(bytes: number): string { /* ... */ }
```

## Service Pattern

Services are factory functions in `src/lib/services/`:

```typescript
// src/lib/services/user.service.ts
import { createHttp } from "@tinyfx/runtime";
import type { UserDto } from "@dto/user.dto";
import { User } from "@models/user.model";

const http = createHttp({ baseUrl: "/api" });

export function createUserService() {
  return {
    async getUser(id: number): Promise<User> {
      const dto = await http.get<UserDto>(`/users/${id}`);
      return User.from(dto);
    },
    async createUser(data: Partial<UserDto>): Promise<User> {
      const dto = await http.post<UserDto>("/users", data);
      return User.from(dto);
    },
  };
}

export type UserService = ReturnType<typeof createUserService>;
```

Usage in components:
```typescript
import { createUserService } from "@services/user.service";

export class UserList {
  private userService = createUserService();
  public users = signal<User[]>([]);

  constructor(public el: HTMLElement, public ctx: TinyFxContext) {}

  async init(): void {
    this.users.set(await this.userService.getUser(1));
  }
}
```

## TinyFxContext

Lightweight context passed to page and component behavior:

```typescript
interface TinyFxContext {
  params: Record<string, string>;    // Route params
  navigate: (path: string) => void;   // Navigation helper
}
```

```typescript
// In a component
export class UserProfile {
  constructor(public el: HTMLElement, public ctx: TinyFxContext) {}

  init(): void {
    const userId = this.ctx.params["id"];
    this.ctx.navigate("/dashboard");
  }
}
```

## Initialization

The `init()` function is the single bootstrap entry point, called automatically by generated code in `tinyfx.gen.ts`:

```typescript
const ctx = init({ routes, setupDirectives });
if (!ctx) return;
// Generated mount calls follow...
```

What `init()` does:
1. Matches current URL path against registered routes
2. Initializes lifecycle hooks
3. Highlights active navigation links
4. Sets route params
5. Runs `setupDirectives(ctx)` if provided
6. Runs page-level `init()`
7. Returns `TinyFxContext | null` (null if no route matched)

Component mounting is handled by the generated code — `init()` returns a context that the generated bootstrap uses to call per-component mount functions directly. See [docs/component-mounting.md](../docs/component-mounting.md) for the full mounting architecture.

## CLI Generate Naming Rules

- Component names normalize to **PascalCase**: `tinyfx generate component userCard` -> `UserCard/`
- Generated page filenames normalize to **kebab-case**: `tinyfx generate page UserProfile` -> `user-profile.html`
- Service names normalize to **kebab-case** with `.service.ts` suffix: `tinyfx generate service AuthService` -> `auth.service.ts`

Generated file locations:
- `tinyfx generate component <Name>` -> `src/components/<Name>/<Name>.html`
- `tinyfx generate component <Name> --dynamic` -> `src/components/<Name>/<Name>.html` + `<Name>.ts`
- `tinyfx generate page <name>` -> `src/pages/<name>.html` + `<name>.ts`
- `tinyfx generate service <Name>` -> `src/lib/services/<name>.service.ts`
- `tinyfx generate model <Name>` -> `src/lib/models/<name>.model.ts`
- `tinyfx generate dto <Name>` -> `src/lib/dto/<name>.dto.ts`
- `tinyfx generate interface <Name>` -> `src/lib/<name>.interface.ts`

## Files Agents Must Not Edit

- `src/tinyfx.gen.ts` (generated during build, deleted after bundling)
- `dist/` (build output)
- `target/` (Rust build output)
- `node_modules/` (dependency output)

## Agent Rules Summary

### Components
- NEVER add `tinyfx-static` to component markup — static is the default
- NEVER create a static component with a `.ts` file
- ALWAYS include `tinyfx-dynamic` when runtime behavior is required
- ALWAYS create matching `.ts` file for dynamic components
- `.ts` file must export `mount(el, ctx)` function
- Use `constructor(public el: HTMLElement, public ctx: TinyFxContext)` for class-based components

### Signals and Directives
- NEVER use `private` for component fields referenced from template directives
- ALWAYS use `public` for directive-bound instance fields (e.g., `<each of="messages()">` requires `public messages = signal(...)`)
- ALWAYS set `<each key="...">` to an existing field from real data
- NEVER invent a synthetic key field that does not exist
- For backend records, use backend identity fields (`id`, `uuid`, etc.)
- ALWAYS use `{{item.field}}` for user-controlled text and `{{{item.field}}}` only for trusted HTML

### DOM Scoping
- NEVER use `document.querySelector(...)` inside component class logic
- ALWAYS use `this.el.querySelector(...)` scoped to component root

### Imports
- NEVER create barrel `index.ts` files in `src/lib/*` subfolders
- ALWAYS import concrete files via alias paths
- NEVER use relative imports to reach `src/lib/*` from components/pages
- Import `TinyFxContext` from `@tinyfx/runtime`, not from nonexistent DI paths

### Services
- ALWAYS implement services as factory functions
- NEVER use runtime DI container patterns
- NEVER use global singleton service objects as default architecture

### Identity
- NEVER create client-side IDs before backend write when backend owns identity
- Send backend-required fields and consume backend-provided IDs

## Common Mistakes

| WRONG | RIGHT |
|---|---|
| `tinyfx-static` on a component element | Static is default — no marker needed |
| `private messages = signal([])` when used in `<each of="messages()">` | `public messages = signal([])` |
| `<each key="i">` when items do not have `i` | `<each key="id">` (real field from data) |
| `document.querySelector(...)` in component logic | `this.el.querySelector(...)` scoped to root |
| Creating client-side IDs before backend write | Consume backend-provided IDs |
| Adding `.ts` file to a static component | Keep static HTML-only; use dynamic marker when behavior needed |
| Importing `TinyFxContext` from nonexistent paths | `import type { TinyFxContext } from "@tinyfx/runtime"` |
| Using relative imports to reach `src/lib/*` | Use `@models/*`, `@services/*`, etc. |

## Testing

### E2E Headless Browser Tests

TinyFX uses Playwright for headless browser testing. Test code lives in `tests/e2e/`.

```bash
cd tests/e2e
npm install
npx playwright install chromium
npx playwright test
```

The Playwright config (`playwright.config.ts`) automatically runs `tinyfx build` before serving, so the fixture app is always fresh.

#### Fixture App

Test components live in `tests/e2e/fixture-app/src/components/`. Each uses a `data-mounted` attribute pattern so tests can assert mount state independently of framework internals:

```html
<!-- Component template -->
<span class="my-badge" tinyfx-dynamic>
  <span class="my-badge-mounted" data-mounted="false">pending</span>
</span>
```

```ts
// Component class
init(): void {
  const marker = this.el.querySelector<HTMLElement>(".my-badge-mounted");
  if (!marker) return;
  marker.dataset.mounted = "true";
  marker.textContent = "mounted";
}
```

#### Test Scenarios (in `tests/e2e/specs/directive-dynamic-mounting.spec.ts`)

| Test | Pattern | Validates |
|---|---|---|
| `mounts dynamic children added by <each>` | `<each>` + dynamic child | Mount count tracks items at every step |
| `mounts dynamic child in active <if> branch only once` | `<if>` + dynamic child | No duplicate mount on branch re-entry |
| `handles nested <each> with inner <if>` | nested `<each>` + `<if>` | Multi-level directive mounting |
| `mounts multiple dynamic components inside <if> -> <each>` | `<if>` wrapping `<each>` | Multiple components per directive site |
| `updates <if> inside <each>` | `<each>` with `<if>` per row | Branches nested inside list items |

Adding a new test fixture:
1. Create component files under `tests/e2e/fixture-app/src/components/<Name>/`
2. Register the component in `tests/e2e/fixture-app/src/pages/index.html`
3. Add or extend specs in `tests/e2e/specs/`

## Working Discipline for Agents

- Prefer implementation details from source files over secondary docs
- Describe only implemented behavior as implemented
- Mark planned features as planned
- Keep code suggestions aligned with current runtime and compiler exports
