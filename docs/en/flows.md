---
title: Flows
order: 5
summary: Query data and apply rules. Return the result; API saves it.
---
# Flows

In many projects, an operation ends up spread across a handler, a service, a repository, and several adapters. Each piece may be well written, yet it can still be hard to reconstruct what happens when someone adds a product.

A `flow` is DFE's answer to that problem: a concrete operation with a recognizable beginning and goal. Adding a product does not need to be an object with `execute()`: in DFE, it is a function.

```text
flows/
└── cart/
    ├── add_product.rs
    ├── remove_product.rs
    └── checkout.rs
```

`add_product` calls the queries in `fx/db/` to get the cart and product, and delegates validation to the domain. It returns the cart modified in memory, without saving it to the database. It receives the transaction opened by `api/` to perform the queries; API then uses that same transaction to save the result and commit.

```rust
pub async fn add_product(
    tx: &mut Transaction<'_, Postgres>,
    cart_id: CartId,
    product_id: ProductId,
    quantity: Quantity,
) -> Result<Cart, AddProductError> {
    let mut cart = db::get_cart(tx, cart_id)
        .await
        .map_err(AddProductError::Db)?
        .ok_or(AddProductError::CartNotFound)?;

    let product = db::get_product(tx, product_id)
        .await
        .map_err(AddProductError::Db)?
        .ok_or(AddProductError::ProductNotFound)?;

    cart.add_product(product.id(), quantity, product.stock)
        .map_err(AddProductError::Domain)?;
    Ok(cart)
}
```

## Coupling is a decision

In this example, `add_product` calls `db::get_cart` and `db::get_product` directly and receives a PostgreSQL transaction. If you come from Clean Architecture or hexagonal architecture, you would probably expect an interface between the operation and data access. There is none here. The flow knows those query functions and accepts that dependency.

A repository trait could be created and an implementation passed to the flow. But this cart does not yet need interchangeable data access or isolation from PostgreSQL. That would add pieces so the code follows a structure chosen before it was needed. Adding a product can remain a function where it is easy to read what it retrieves, checks, and returns.

Separating business rules from infrastructure still makes sense: `Cart` does not know SQL or receive the transaction. That does not require implementing the operation with the same classes, interfaces, and injection used in Java or C#. In Rust, that domain separation can be preserved while implementing the operation with functions, types, and direct calls.

Also, writing the trait does not, by itself, solve how to connect the pieces in Rust. It is still necessary to decide who owns the repository, how the flow borrows it, and how the transaction is used during asynchronous calls. DFE does not forbid `dyn` or `Arc`; it simply avoids paying their complexity cost before they are needed.

## What Rust checks and what we need to test

The compiler helps maintain direct calls. If an argument type or the return type of `get_cart` changes in a way that is incompatible with its callers, `cargo check` points out where the code needs fixing before it runs. Ownership, borrowing, and lifetimes also check how references are used: for example, that a borrow of the transaction is no longer in use after the transaction is consumed by commit.

That does not mean the compiler checks everything. A query can return the wrong data without changing its type, and a rule can be wrong even when it compiles. Flow tests use a real database to check the queries and the calculated result; `Cart` rules are still tested on their own. Tests for the complete operation include the write from API. Lifetimes help with reference validity; they do not decide whether a transaction should commit or roll back.

There is also a cost: if data access changes and no longer fits these functions, the flows that use them will have to be adapted. The compiler helps find incompatibilities, but it does not replace the isolation an interface would provide. If the project needs that isolation or several real implementations, a trait may be a good choice.

In DFE, the starting point is the operation the project needs, not the pieces that would have to be added to resemble another architecture. If another separation becomes necessary later, it can be introduced for what it solves.

## External consequences

**Forbidden in `flows/`:** writing direct SQL, executing writes (`INSERT`, `UPDATE`, `DELETE`), touching the cache, publishing events, or calling external APIs. The flow only calls read queries in `fx/db/`, applies rules, and returns the in-memory result.

`api/` receives that result, saves it through `fx/db/`, and commits the transaction. It then coordinates external consequences, such as invalidating a cache, sending an email, calling a payment gateway, or publishing an event. If the notification fails, the cart has already been saved. The [API page](api.md) shows the write, and the [Effects page](effects.md) explains the distinction between querying and producing changes.

The code for all three sizes is in `examples/cart/`. As the structure grows, it should remain easy to find the complete operation and the domain rules it uses.

## Rust references

- [Trait objects and dynamic dispatch](https://doc.rust-lang.org/book/ch18-02-trait-objects.html)
- [A trait's compatibility with `dyn`](https://doc.rust-lang.org/reference/items/traits.html#dyn-compatibility)
- [`Arc` and shared ownership](https://doc.rust-lang.org/std/sync/struct.Arc.html)
