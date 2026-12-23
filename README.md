# Domain–Flow–Effects (DFE)

DFE is a proposal for organizing Rust backend services so business rules, operations, and external interactions are easy to find and follow.

This repository contains the English documentation and the shopping-cart examples. DFE is intended for backend services; it is not a universal structure for every Rust program.

Read the published documentation at [dfe.gnbit.com](https://dfe.gnbit.com/).

## Start here

Read the [Manifesto](docs/en/manifest.md) for the proposal and its scope. The documentation then covers its [principles](docs/en/principles.md), [architecture](docs/en/architecture.md), [domain](docs/en/domain.md), [flows](docs/en/flows.md), [effects](docs/en/effects.md), and [API](docs/en/api.md).

The [shopping-cart examples](examples/cart/README.md) show the same domain at three sizes:

- [Simple](examples/cart/simple/README.md)
- [Intermediate](examples/cart/intermediate/README.md)
- [Complex](examples/cart/complex/README.md)

These are explanatory sketches, not complete, ready-to-run services. Their READMEs describe what is and is not implemented.

## Licenses

- Original documentation and diagrams: [CC BY 4.0](LICENSE-CC-BY-4.0.md).
- Rust examples and code: [MIT](LICENSE-MIT).

See the [changelog](CHANGELOG.md) for the current version status.

## Discussions

Questions, feedback, and suggestions are welcome in [GitHub Discussions](https://github.com/gnbitdev/dfe/discussions).
