---
title: Structure
order: 9
summary: Which folders an operation needs and how to split them as the project grows.
---

# Structure

A folder structure cannot solve a system's problems on its own, but it can make them easier to find. The test is whether someone who understood the small example recognizes the layout when the project grows.

The structure does not start with creating four empty folders, but with the operations the project actually needs. The names `domain/`, `flows/`, `fx/`, and `api/` retain their responsibilities wherever they appear, but **they are not four mandatory steps**: direct operations and operations with a `flow` can coexist in the same service.

## Which folders each operation needs

Depending on what the operation does, you only create what you need:

* **Only `api/`** — A response without data or rules (for example, a health endpoint). It needs neither a `flow` nor `fx/`.
* **`api/` → `fx/db/`** — A simple read or technical write without business rules (such as viewing a cart or updating a synchronization timestamp).
* **`api/` → `flows/` (without `fx/`)** — A pure calculation using `domain/` rules with data already received in the input.
* **`api/` → `flows/` → `fx/db/` (read only)** — A query with rules or filters (for example, applicable promotions) that responds without persisting anything.
* **`api/` → `flows/` → `api/` → `fx/db/` (write)** — An operation that prepares changes: the `flow` queries and decides in memory; `api/` saves in the same transaction and *commits*.

The paths are detailed in [Architecture](architecture.md), and the criteria for choosing one are in the [decision tree](decision-tree.md).

## How the structure grows

These structures show possible ways to divide the same project. They are not mandatory templates or stages defined by a number of entities or developers: **a file is split when its responsibilities are already hard to find**, not because the project has reached a certain size.

The trees omit some module declaration files to focus on organization. In Rust, `cart.rs` can declare submodules in `cart/`; `cart/mod.rs` can also be used.

### Small: several operations in one module

A store with a cart and catalog can keep the rules in a few files and group cart operations in `flows/cart.rs`. It does not need a file per function from day one.

```text
src/
├── domain/
│   ├── cart.rs
│   └── product.rs
├── flows/
│   └── cart.rs
├── fx/
│   └── db.rs
└── api/
    └── http.rs
```

In `api/http.rs`, a `GET` that calls `fx/db/` directly can coexist with a `POST` that calls the `flow` and then saves its result. The presence of `flows/cart.rs` does not require every request to go through it.

### Intermediate: separate what is already hard to find

When the cart has several operations and promotions appear, flows can be split by operation. In the domain, the cart and its types can be grouped; in `fx/db/`, queries and writes can be grouped by the data they handle. If gRPC is added, it gets an entry point in `api/`, but not a copy of the rules.

```text
src/
├── domain/
│   ├── cart/
│   │   ├── cart.rs
│   │   └── quantity.rs
│   ├── product.rs
│   └── promotion.rs
├── flows/
│   └── cart/
│       ├── add_product.rs
│       ├── remove_product.rs
│       ├── apply_coupon.rs
│       ├── eligible_promotions.rs
│       └── mod.rs
├── fx/
│   └── db/
│       ├── cart.rs
│       ├── product.rs
│       ├── promotion.rs
│       └── mod.rs
└── api/
    ├── http/
    │   ├── cart.rs
    │   └── product.rs
    └── grpc/
        └── cart/
            ├── service.rs
            └── adapters.rs
```

`adapters.rs` appears if conversions are needed between the gRPC contract and the types the operation receives. It is not a place to repeat the rule or a mandatory file for every message.

### Complex: group by business area

When commerce and catalog have enough operations, their names help group code within each responsibility. Who queries, decides, or saves does not change; what changes is the depth needed to find it.

```text
src/
├── domain/
│   ├── commerce/
│   │   ├── cart/
│   │   └── order/
│   ├── catalog/
│   │   ├── product/
│   │   └── category/
│   └── shared/
│       └── money.rs
├── flows/
│   ├── commerce/
│   │   ├── cart/
│   │   └── order/
│   │       ├── commands/
│   │       │   ├── checkout.rs
│   │       │   └── cancel.rs
│   │       └── queries/
│   │           ├── get_detail.rs
│   │           └── eligible_returns.rs
│   └── catalog/
│       └── product/
├── fx/
│   ├── db/
│   │   ├── commerce/
│   │   │   ├── carts.rs
│   │   │   └── orders.rs
│   │   └── catalog/
│   │       └── products.rs
│   ├── payments/
│   ├── cache/
│   ├── events/
│   └── notifications/
│       └── email.rs
└── api/
    ├── http/
    │   ├── commerce/
    │   └── catalog/
    ├── grpc/
    │   └── services/
    │       ├── commerce/
    │       └── catalog/
    └── actions/
        └── commerce/
            └── checkout.rs
```

`commands/` and `queries/` help organize a list of operations that is already long. A *command* prepares a change but still does not persist it: `api/` saves its result. A *query* calculates or selects information using rules, without a subsequent write. These names do not require separate databases or messaging.

`shared/` is not a folder for everything we do not know where to put either. A `Money` type can be shared if it has the same meaning and rules for those who use it. If two areas need different rules, unifying their types just because of their name ends up coupling them.

## The same cart, with more rules

The three sizes in `examples/cart/` show that evolution:

* **Adding products.** The domain rejects invalid quantities, and the `flow` queries existence and stock. `api/` saves the returned cart. One operation fits in a single `flow` file.
* **Applying a coupon.** Quantity gets its own type, and another operation appears. `apply_coupon` queries the coupon; the domain decides whether it can be applied to the cart. It gets its own `flow`, not just another condition inside `add_product`. The `GET` still queries `fx/db/` directly: having more rules in the project does not require using a `flow` everywhere.
* **Preparing the order.** `checkout` queries the cart, and the domain calculates the total with its discount. The result is now an order, not a modified cart. `api/` saves it and, after *commit*, coordinates follow-up actions.

Growth appears in new rules, operations, and results. There is no need to add a layer for every need, or to move writes into the `flow` when the operation gets longer.

## What to preserve when splitting files

There is no need to create the same depth in all four folders. Catalog may still have a single query file while commerce already has several operations. If a module groups things that change for different reasons, it is worth separating them; if a folder only adds another step to finding a function, it may not be needed yet. The idea is to grow organically.
