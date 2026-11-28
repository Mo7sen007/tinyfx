# Components

Components live in `src/components/<Name>/` and are used from pages or other components with either syntax:

```html
<FeatureCard icon="fa-star" title="Fast" />
<component name="FeatureCard" icon="fa-star" title="Fast"></component>
```

Both normalize to the same canonical form internally. PascalCase tags must start with an uppercase letter.

## Static Components (Default)

A component is static unless runtime behavior is explicitly enabled.

```html
<!-- src/components/FeatureCard/FeatureCard.html -->
<div class="feature-card">
  <h3 class="feature-title">{{title}}</h3>
  <p class="feature-description">{{description}}</p>
</div>
```

Static components are HTML-only. The compiler expands them at build time and they ship no JavaScript. **Do not create a `.ts` file for a static component.**

### How attributes reach a component

Attributes on the usage site are substituted into `{{token}}` placeholders in the component template:

```html
<!-- Usage -->
<FeatureCard title="Fast" description="Blazing speed" />

<!-- Rendered -->
<div class="feature-card">
  <h3 class="feature-title">Fast</h3>
  <p class="feature-description">Blazing speed</p>
</div>
```

Unresolved tokens are removed from the final output.

Attributes are **not** copied onto the rendered root element. A component cannot read its own usage attributes at runtime — pass data through tokens (build time) or shared signals (runtime).

A `name` attribute is safe to use: the resolved component name is stored in a reserved internal attribute, so `<Greeting name="World" />` both expands correctly and substitutes `{{name}}` with `World`.

### Slots

`<slot></slot>`, `<slot/>`, and `<slot />` are replaced with the component's inner content:

```html
<!-- src/components/Button/Button.html -->
<button class="btn btn-{{variant}}"><slot></slot></button>
```

```html
<Button variant="primary">Save</Button>
```

## Dynamic Components

Dynamic behavior requires **both**:

1. `tinyfx-dynamic` on the root element in the component HTML.
2. A sibling same-name `.ts` file.

```html
<!-- src/components/ThemeToggle/ThemeToggle.html -->
<button class="theme-toggle" tinyfx-dynamic>
  <i class="fa-solid fa-moon"></i>
</button>
```

```ts
// src/components/ThemeToggle/ThemeToggle.ts
import { effect } from "@tinyfx/runtime";
import type { TinyFxContext } from "@tinyfx/runtime";

export class ThemeToggle {
  private icon: HTMLElement | null = null;

  constructor(public el: HTMLElement, public ctx: TinyFxContext) {}

  init(): void {
    this.icon = this.el.querySelector("i");
    this.el.addEventListener("click", () => {
      // ...
    });
  }

  destroy(): void {
    // cleanup
  }
}

export function mount(el: HTMLElement, ctx: TinyFxContext) {
  const inst = new ThemeToggle(el, ctx);
  inst.init();
  return inst;
}
```

The compiler stamps `data-component="ThemeToggle"` onto the rendered root element. That attribute is the mount marker.

### Compiler enforcement

| Situation | Result |
|---|---|
| `tinyfx-dynamic` and no `.ts` | **Error** — build fails |
| `.ts` and no `tinyfx-dynamic` | **Warning** — the file is ignored and the component never mounts |
| `<each>`/`<if>` markup in a static component | **Warning** — directives are ignored |
| Directive source resolves to a non-`public` member | **Error** — build fails |

## Generated Wrapper System

For each dynamic component the compiler generates `__mount_ComponentName` in `tinyfx.gen.ts`.

Wrapper responsibilities:

- Calls the module's `mount()` (or `init()`) through a local `mountComponent` helper.
- Guards with `if (!inst) return null;`.
- Wires directive sites (`<each>`, `<if>`) to instance fields.
- Returns the instance.

Scope rule: wrappers use `el.querySelector(...)`, never `document.querySelector(...)`, so each instance wires only its own subtree.

## `<each>` Directive

```html
<section class="chat" tinyfx-dynamic>
  <each of="messages()" as="message" key="id" class="chat-list">
    <ChatMessage content="{{message.content}}" />
  </each>
</section>
```

Supported `of` forms:

| Form | Example | Reactive |
|---|---|---|
| Signal call | `messages()` | ✅ re-renders on `.set()` |
| Plain expression | `messages` | ❌ renders once |
| Integer count | `10` | ❌ renders once (`0..10`) |
| Range | `1..5` | ❌ renders once |

Attributes and rules:

| Attribute | Required | Behavior |
|---|---|---|
| `of` | ✅ | Loop source |
| `as` | ✅ | Loop variable name |
| `key` | ❌ | Field used for identity. When missing, the compiler **warns** and falls back to index keys, which are not stable under reordering. |

`key` must name a real field on each item, typically a backend identity such as `id`.

Other attributes on `<each>` (such as `class`) are copied onto the generated `data-each` container.

### Text vs HTML bindings

| Syntax | Writes | Use for |
|---|---|---|
| `{{item.field}}` | `textContent` | **Default.** Escaped by the browser — safe for user data. |
| `{{{item.field}}}` | `innerHTML` | Opt-in markup. Only for trusted or sanitized HTML. |

```html
<each of="messages()" as="message" key="id">
  <p class="author">{{message.author}}</p>
  <div class="body">{{{message.bodyHtml}}}</div>
</each>
```

Attribute bindings (`class="{{item.kind}}"`) always go through `setAttribute` and are always escaped.

### Compiler output

- Replaces the site with a `<div data-each="SITE_ID">` container.
- Emits the item markup once into `<template id="fx-tmpl-SITE_ID">` at the end of `<body>`.
- Tags inside the template are stamped with `data-fx="N"` indices.
- Emits `__create_*`, `__update_*`, and `__reconcile_*` functions that clone the template with `content.cloneNode(true)` and write bindings by index.
- Signal sources are wired through `effect()`; plain and range sources are not.

### Template diagnostics

The compiler warns about these template mistakes:

| Warning | Cause |
|---|---|
| single braces `{expr}` | Almost always a typo for `{{expr}}` |
| `{expr}` in the `of` attribute | Same typo, reported as an error |
| duplicate field | The same field is bound on more than one element; only the first is updated |
| plain identifier source | `of="items"` renders once — use `of="items()"` for reactivity |

### Layout note

The generated `data-each` wrapper is a real element and can affect flex/grid layout. Neutralize it when needed:

```css
[data-each="chat_each_0"] {
  display: contents;
}
```

## `<if>` Directive

```html
<section class="auth" tinyfx-dynamic>
  <if condition="isLoggedIn()">
    <Dashboard />
  <else-if condition="isPending()">
    <Pending />
  <else>
    <Login />
  </if>
</section>
```

`<else-if>` chains are supported; `<else>` must come last.

- All branches are pre-rendered into the HTML, each wrapped in `<div data-branch="N" hidden>`.
- A generated `__toggle_*` function switches the visible branch.
- Signal-based conditions (`isLoggedIn()`) are wrapped in `effect()`; plain conditions are evaluated once.

## Public Field Requirement

When a component template references `messages()` or another instance-backed expression in a directive, the generated wiring reads `inst.messages()`.

Directive-bound fields **must** be declared `public`. The compiler reads the `.ts` file and fails the build otherwise:

```ts
// ✅ correct
export class Chat {
  public messages = signal<Message[]>([]);
}
```

```ts
// ❌ build error: not declared public
export class Chat {
  private messages = signal<Message[]>([]);
}
```

## Page Scripts

A `<script type="tinyfx">` block inside a page is stripped from the output and never emitted. If it defines functions or arrow-function variables, the compiler warns and suggests moving that code into `src/lib/`.

## Expansion Limits

Nested component expansion is capped at 500 iterations. Exceeding it raises an error that points at a likely circular component reference.
