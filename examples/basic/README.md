# TinyFX Basic Example

A minimal working example of the TinyFX framework.

This example demonstrates:
- A page with a `<page>` root and a `<head>` block (`src/pages/index.html`)
- A **static** component expanded to plain HTML at build time (`Greeting`)
- A **dynamic** component with signals and lifecycle (`Counter`)

## Getting Started

```bash
npm install
tinyfx build
```

Then open `dist/index.html` in a browser, or run:

```bash
tinyfx serve
```

## Static vs dynamic

| Component | Marker | Files | Behavior |
|---|---|---|---|
| `Greeting` | none | `Greeting.html` | `{{name}}` is substituted at build time. No JavaScript ships for it. |
| `Counter` | `tinyfx-dynamic` | `Counter.html` + `Counter.ts` | `mount()` runs in the browser and wires signals to the DOM. |

Static components must not have a `.ts` file. Dynamic components must have both
the `tinyfx-dynamic` marker on the template root and a matching `.ts` file —
the compiler errors if either half is missing.
