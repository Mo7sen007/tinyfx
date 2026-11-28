# Routing

TinyFX implements file-based **hard routing**. Every page is a real HTML document, and navigation is a real browser page load.

## Hard Routing Model

- Pages compile to real HTML files in the output directory.
- `navigate()` sets `window.location.href` — there is no DOM swap.
- Generated glue bootstraps everything through a single `init()` call.

Soft routing is planned and not implemented. There is no `[router]` config section.

## Pages

Pages live in `src/pages/` and use a `<page>` root element.

```html
<!-- src/pages/blog.html -->
<page route="/blog/:slug" title="Blog">
  <head>
    <meta name="description" content="My blog">
  </head>
  <main>
    <h1>Blog</h1>
  </main>
</page>
```

```ts
// src/pages/blog.ts
import { onMount } from "@tinyfx/runtime";
import type { TinyFxContext } from "@tinyfx/runtime";

export function init(_el: HTMLElement, ctx: TinyFxContext): void {
  onMount(() => {
    console.log("slug", ctx.params.slug);
  });
}
```

### Page Attributes

| Attribute | Required | Purpose |
|---|---|---|
| `route` | No | URL pattern. Derived from the file path when omitted. |
| `title` | No | Used in `<title>`. Falls back to the file name, title-cased. |
| `layout` | No | Name of a component to wrap the page body in. The layout's `<slot>` receives the page content. |

### Route Derivation

When `route` is omitted, it is derived from the path relative to the pages directory:

| Source file | Route |
|---|---|
| `src/pages/index.html` | `/` |
| `src/pages/about.html` | `/about` |
| `src/pages/blog/post.html` | `/blog/post` |

### Output Paths

Output paths are derived from the **file path**, not the `route` attribute:

| Source file | Output |
|---|---|
| `src/pages/index.html` | `dist/index.html` |
| `src/pages/about.html` | `dist/about/index.html` |
| `src/pages/blog.html` (route `/blog/:slug`) | `dist/blog/index.html` |

Because a parameterized page produces a single static file, a hard-router server must map every matching URL to that file. With a plain static file server, `/blog/hello` returns 404 while `/blog/` serves `dist/blog/index.html`.

### `<head>` Block

The compiler always adds:

- `<meta charset="UTF-8">`
- `<meta name="viewport" content="width=device-width,initial-scale=1">`
- `<title>` from the `title` attribute, or the file name title-cased
- `<link rel="stylesheet" href="/css/main.css">` (deduplicated if you declare it yourself)

Every other line of user `<head>` content is passed through as-is, and user stylesheet links are appended after the essentials.

> **Caveat:** because user lines are passed through verbatim, declaring your own `<meta charset>`, `<meta name="viewport">`, or `<title>` produces a duplicate tag. Set `title` on `<page>` instead.

### `<main>` Guard

If a page body has no `<main>` element, the compiler wraps the whole body in `<main>` and emits a warning. Add `<main>` yourself to control the structure.

### Leftover Placeholders

After directive processing, any remaining `{{...}}` tokens are stripped from the output.

## Runtime Routing Helpers

From `@tinyfx/runtime`:

| Helper | Purpose |
|---|---|
| `getParam(name)` | Single route parameter, URL-decoded |
| `getParams()` | Shallow copy of all route parameters |
| `navigate(path)` | Full browser navigation |
| `goBack()` | `window.history.go(-1)` |
| `onMount(fn)` | Register a mount callback |
| `onDestroy(fn)` | Register a callback for `pagehide` |

### Active Links

`init()` marks the `<a>` whose pathname matches the current URL with `data-active="true"`, and removes the attribute from all others. Trailing slashes are normalized, and query strings and fragments are ignored.

```css
a[data-active="true"] {
  font-weight: 600;
}
```

## Generated Glue Responsibilities

`tinyfx.gen.ts` generates and uses:

- A route table with pre-split static segments and param names (`RouteDef`)
- Page module registration via `registerPage()`
- Component registration via `registerComponent()`
- Bootstrap through `init({ routes, setupDirectives })`

## `init()` Behavior

```typescript
export function init(config: InitConfig): TinyFxContext | null;
```

1. Splits the current pathname into segments.
2. Matches it against the route table (first match wins).
3. Returns `null` if nothing matches, warning in dev builds.
4. Initializes lifecycle hooks.
5. Highlights active links.
6. Stores route params.
7. Runs `setupDirectives(ctx)` for page-level `<each>` and `<if>` sites.
8. Runs the matched page's `init()`.
9. Returns the `TinyFxContext`.

`init()` does **not** mount components. The generated bootstrap uses the returned context to run the mount calls — see [Component mounting](component-mounting.md).

`init()` is idempotent within a page: a second call returns `null` immediately.
