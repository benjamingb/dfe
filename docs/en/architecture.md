---
title: Architecture
order: 3
summary: Four layers, strict dependency direction, and how a project grows without losing readability.
---

# Architecture

DFE divides a backend service into four places with hard boundaries. The rule that connects them is simple: **you should be able to follow an operation end to end without jumping between hidden abstractions.**

## 1. Base structure

```text
src/
├── domain/     # Pure types, states, and invariants (no I/O)
├── flows/      # Business rules and decisions (no writes or SQL)
├── fx/         # Primitives for accessing the outside world (db, cache, events, clients)
└── api/        # Entry points (HTTP, gRPC, CLI, jobs) and orchestration
```

As the project grows, each layer is subdivided by domain or resource—never by new technical layers:

* **Small:** one file per entity (`flows/order.rs`, `fx/db/orders.rs`).
* **Medium:** one folder per entity and one file per operation (`flows/order/create.rs`, `flows/order/cancel.rs`).
* **Large:** grouping by business module (`flows/commerce/order/commands/`, `flows/commerce/order/queries/`).

## 2. Who can call whom

| Location | Nature | May call | Forbidden |
| --- | --- | --- | --- |
| `domain/` | Pure | Only itself | I/O, drivers, networking, `fx/`, `flows/`, `api/` |
| `flows/` | Decision | `domain/` and queries in `fx/db/` | Direct SQL, writes, cache, events, `api/` |
| `fx/db/` | Primitive | The driver (`sqlx`, etc.) and types from `domain/` | Business rules, `flows/`, `api/` |
| `fx/cache/`, `fx/events/`, others | Primitive | The external client and types from `domain/` | Business rules, `flows/`, `api/` |
| `api/` | Orchestration | `domain/`, `flows/`, and all of `fx/` | Duplicating business rules |

If a dependency is not in the *May call* column, it is misplaced.

## 3. The two valid paths

Not every operation needs to go through `flows/`. Sending a trivial `GET` through a `flow` only creates anemic files.

### Operation with rules (filtered read or write with invariants)

```mermaid
flowchart TD
    A["<b>api</b><br/>Receives the request and opens a transaction"]
    F["<b>flows</b><br/>Applies rules and returns a result without persisting it"]
    D["<b>domain</b><br/>Types and invariants"]
    DBR["<b>fx/db</b><br/>Queries"]
    DBW["<b>fx/db</b><br/>Write (INSERT/UPDATE/DELETE)"]
    FX["<b>fx/cache · fx/events</b><br/>Follow-up actions"]

    A --> F
    F -.-> D
    F -.-> DBR
    F -->|Result| A
    A --> DBW
    A --> FX
```

The `flow` decides and returns the result; `api/` persists it, *commits*, and triggers side effects. If the operation requires a transaction, `api/` keeps it open from the `flow`'s queries through the final write.

### Operation without rules (directly to `fx/`)
```mermaid
flowchart TD
    A["<b>api</b><br/>Receives the request (no business rules)"]
    DB["<b>fx/db</b><br/>Simple SELECT / UPDATE / DELETE"]
    C["<b>fx/cache</b><br/>Direct read or write"]

    A --> DB
    A --> C
```

This applies to simple `GET`s, technical `UPDATE`s (timestamps, counters), or `DELETE`s without business validation.

> **Quick rule:** if a business stakeholder would ask questions about how this operation works, it belongs in `flows/`. If it is purely technical, go directly to `fx/`.

## 4. `api/actions/` when the handler grows

When a handler is no longer readable at a glance because it coordinates too many follow-up steps (persistence, cache, events, notifications), that sequence is extracted to `api/actions/`.

It is not a generic fifth layer: **it is only the orchestration script that no longer fit in the handler.**

## 5. Transport does not duplicate the business

The same `flow` can be called from an HTTP handler, a gRPC service, a CLI command, or a queue consumer. The entry point changes and adapts the format; the operation and its rules remain the same.
