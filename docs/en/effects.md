---
title: Effects
order: 6
summary: What leaves the program and touches the world, in primitive pieces with names of their own.
---

# Effects

Every useful program eventually reaches beyond itself: it reads a database, queries a service, checks the clock, or publishes a message. The problem is not that these operations exist; it appears when we cannot distinguish them from the rule that decided to execute them.

`fx/` groups everything that interacts with the outside world into primitive, direct functions.

```text
fx/
├── db/
├── cache/
└── events/
```

**Hard rule:** `fx/` contains zero business rules. It does not decide whether there is enough stock or whether a user can cancel; it only executes the primitive operation (`SELECT`, `INSERT`, `UPDATE`, `DELETE`, `SET`, `PUBLISH`) and returns the result or the driver's error. It is not hidden behind ports or repositories either.

```rust
pub async fn get_product(
    tx: &mut Transaction<'_, Postgres>,
    product_id: ProductId,
) -> Result<Option<Product>, sqlx::Error> {
    // SELECT
}

pub async fn update_cart(
    tx: &mut Transaction<'_, Postgres>,
    cart: &Cart,
) -> Result<(), sqlx::Error> {
    // UPDATE
}
```

> [NOTE]
> In the example, both functions receive `tx: &mut Transaction<'_, Postgres>` to maintain consistency within the same transaction. If a read or write is not part of a transaction, the function can receive `&mut PgConnection` or `&PgPool`, depending on what the operation needs.

## Querying data and producing changes

Here we are not talking about side effects in the functional programming sense, nor claiming that a read is pure: a query can fail, return different data, or acquire locks. In DFE, we talk about effects on the system's state.

What we separate is **obtaining information** from **modifying the system**:

* Checking stock does not, by itself, change business state.
* Saving the cart, invalidating a cache, sending an email, or publishing an event does produce a change or an outward-facing action.
* Reading the clock does not change business state either, but it depends on the environment and generally lives in `fx/`.

## Who calls what inside `fx/`

Although reads and writes live together in `fx/db/`, they are not called by the same layer:

| Location | What it does | Who calls it |
| --- | --- | --- |
| `fx/db/` (reads) | Primitive `SELECT` | `flows/` (and `api/` for simple reads) |
| `fx/db/` (writes) | `INSERT`, `UPDATE`, `DELETE` | Only `api/` |
| `fx/cache/`, `fx/events/`, others | Invalidate cache, publish events, call external APIs | Only `api/` |

The `flow` calls `fx/db/` queries, applies the rules, and returns the in-memory result. `api/` executes the write through `fx/db/`, commits the transaction, and then coordinates the rest of `fx/`. This way, all changes to the system are visible at the entry point.
