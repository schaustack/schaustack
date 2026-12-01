# Contributing

Thanks for contributing to SchauStack.
This workspace contains the guide source, so you can read the guides from a
checkout or a Git hosting platform without generating the shared copy first.
`pnpm install` still writes `.contrib` for tools that read the generated set.

## Source Guides

The source lives in [packages/contrib/contents](packages/contrib/contents).
These links work in a checkout and on Git hosting platforms:

- Routing: [index.md](packages/contrib/contents/index.md).
- Workflow: [contributing.md](packages/contrib/contents/contributing.md).
- Rules: [invariants.md](packages/contrib/contents/invariants.md).
- AI practice: [ai.md](packages/contrib/contents/ai.md).

## Generated Guides

`pnpm install` writes the same set into `.contrib`.
Use `.contrib/index.md` for routing and `.contrib/contributing.md` for the
workflow after install.
A project that only consumes the package keeps this file as a thin bootstrap
that points at the generated guides.
