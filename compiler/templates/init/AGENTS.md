# TinyFX — Agent Guide

## What this project is

TinyFX is a hybrid framework: a Rust CLI handles compile-time component expansion
and routing, a TypeScript runtime handles signals, DOM binding, and lifecycle hooks.

## Requirements

- Node.js 18+ (for `npm install` and esbuild)
- The `tinyfx` binary (prebuilt binary or `cargo install`)

## Build pipeline

1. `tinyfx build` scans src/pages/, expands components, writes dist/, generates tinyfx.gen.ts
2. esbuild bundles src/main.ts → dist/js/main.js
3. Styles are copied from src/styles/ → dist/css/

`src/tinyfx.gen.ts` exists only while a build runs — it is deleted after bundling.
Never commit it. To inspect it, run `tinyfx build --phase-one-only`.

## Key conventions

### Pages
- Pages live in src/pages/ as .html files
- Every page uses a <page> root element with a route attribute
- Example: <page route="/about">...</page>
- Params use colon syntax: <page route="/blog/:slug">
- Include a <main> element — otherwise the compiler wraps the body in one and warns
- Output path follows the file path: about.html → dist/about/index.html

### Components
- Components live in src/components/<Name>/
- Each component has a <Name>.html and an optional <Name>.ts
- Components are used inside pages: <Button variant="primary">Label</Button>
- Components are never routes
- A component is STATIC by default: HTML only, expanded at build time, no .ts file
- A component is DYNAMIC only with both `tinyfx-dynamic` on the template root AND a matching .ts file
- Static components must never have a .ts file; dynamic components must never omit the marker
- Attributes reach a component through {{token}} substitution, not as runtime props

### Directives
- <each of="items()" as="item" key="id"> — key is optional but strongly preferred
- <if condition="isLoggedIn()"> with optional <else-if> and <else>
- Directive-bound fields must be declared `public` on the component class
- Use {{item.field}} for user data (escaped) and {{{item.field}}} only for trusted HTML

### Lib folders
- src/lib/models/   — frontend model classes built from DTOs
- src/lib/dto/      — raw API response types
- src/lib/state/    — signals and global state
- src/lib/services/ — HTTP client wrappers and business logic
- src/lib/utils/    — shared helper functions

### Import aliases — always use these, never use relative paths to lib files
| Alias         | Folder              |
|---------------|---------------------|
| @models/*     | src/lib/models/     |
| @dto/*        | src/lib/dto/        |
| @state/*      | src/lib/state/      |
| @services/*   | src/lib/services/   |
| @utils/*      | src/lib/utils/      |

Example:
  import { User } from "@models/user.model";
  import type { UserDto } from "@dto/user.dto";
  import { createUserService } from "@services/user.service";
  import { formatBytes } from "@utils/formatBytes";

There are no index.ts barrel files. Always import the specific file directly.

## Files you must never edit
- src/tinyfx.gen.ts — generated during build, deleted after bundling
- dist/             — entire folder is build output, never edit manually

## generate command
Use tinyfx generate to create new files in the right locations:
  tinyfx generate component Card              → src/components/Card/
  tinyfx generate component Card --dynamic    → src/components/Card/ + Card.ts
  tinyfx generate page   about                → src/pages/about.html + about.ts
  tinyfx generate service AuthService         → src/lib/services/auth.service.ts
  tinyfx generate model  Post                 → src/lib/models/post.model.ts
  tinyfx generate dto    Post                 → src/lib/dto/post.dto.ts

Services use factory functions, not classes. Components with --dynamic require tinyfx-dynamic on the HTML root element.
