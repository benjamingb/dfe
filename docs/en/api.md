---
title: API
order: 7
summary: The entry point and orchestrator: it translates, opens the transaction, and makes what happens afterward visible.
---

# API

In DFE, `api/` does not necessarily mean HTTP or REST: **it is any entry point into the system** and the place where **orchestration** lives. It can contain HTTP handlers, gRPC services, CLI commands, queue consumers, or scheduled tasks.

Its responsibilities are concrete: receive input, open the transaction, call the `flow`, persist the result through `fx/db/`, and coordinate follow-up actions (cache, events, notifications).

**Hard rule:** `api/` contains no business rules or direct SQL. When a handler starts validating rules or deciding invariants, it is taking work away from `flows/` and `domain/`.

## Orchestration in an operation with rules

In a simple operation, all orchestration fits directly in the handler, gRPC service, or CLI command:

```rust
let mut tx = state.db.begin().await?;

let cart = flows::cart::add_product(
    &mut tx,
    request.cart_id,
    request.product_id,
    request.quantity,
).await?;

fx::db::update_cart(&mut tx, &cart).await?;
tx.commit().await?;

// Actions after commit
fx::cache::invalidate_cart(&state.redis, cart.id).await?;
fx::events::publish_cart_updated(&state.bus, &cart).await?;
```

`api/` opens the transaction, lends it to the `flow` for queries, persists the result with `fx/db/`, and *commits*. If the write fails, it propagates the error and the transaction is not committed.

When a decision depends on what was queried, the query and write must stay in that same transaction (and if there is real concurrency, they should also use locks, constraints, or the appropriate isolation level).

For a technical read or write without business rules, `api/` can call `fx/` directly; these cases are shown in [Architecture](architecture.md).

## One operation, multiple entry points

The same function in `flows/` can be called from any entry point:

```mermaid
flowchart LR
    HTTP["<b>HTTP</b>"] --> Flow["<b>flows::cart::add_product</b>"]
    GRPC["<b>gRPC</b>"] --> Flow
    CLI["<b>CLI</b>"] --> Flow
    JOB["<b>Queue / Job</b>"] --> Flow
```

The entry point changes and adapts the format; the operation and its rules remain the same.

## When to extract orchestration to `api/actions/`

Orchestration always lives in `api/`. In small projects or short operations, it stays in the handler itself.

When the coordination script grows too much—or when two different entry points (for example, HTTP and a queue) need to execute exactly the same sequence of transaction, `flow`, persistence, and follow-up effects—it is extracted to `api/actions/`.

**`api/actions/` is not a fifth layer or a requirement from day one:** it is just a place to move that script out of the handler so the entry point remains readable at a glance.

In the complex cart's *checkout*, the `flow` calculates and returns the order; the *action* in `api/` coordinates persistence, *commit*, and subsequent consequences (charging, publishing events, notifying the customer). If any of these fails, the order already exists and the failure is recorded. They are not put inside `checkout` just to make the `flow` feel “complete.”

```rust
// api/actions/checkout.rs
pub async fn execute_checkout(
    state: &AppState,
    cart_id: CartId,
    customer_email: &str,
) -> Result<Order, CheckoutActionError> {
    let mut tx = state.db.begin().await?;

    // 1. The flow decides and calculates (without saving or charging)
    let order = flows::cart::checkout(&mut tx, cart_id).await?;

    // 2. api/ persists and commits the transaction
    fx::db::insert_order(&mut tx, &order).await?;
    tx.commit().await?;

    // 3. Follow-up actions (the order already exists)
    if let Err(err) = fx::payments::charge(&state.payments, &order).await {
        tracing::error!(order_id = %order.id, error = %err, "payment failed");
    }

    if let Err(err) = fx::events::publish_order_created(&state.bus, &order).await {
        tracing::error!(order_id = %order.id, error = %err, "event publication failed");
    }

    let _ = fx::notifications::send_order_email(&state.mailer, customer_email, &order).await;

    Ok(order)
}
```

And the handler (or CLI command / queue consumer) stays minimal:

```rust
// api/http/handlers/checkout.rs
pub async fn checkout_handler(
    State(state): State<AppState>,
    Path(cart_id): Path<CartId>,
    Json(req): Json<CheckoutRequest>,
) -> Result<Json<OrderResponse>, ApiError> {
    let order = api::actions::checkout::execute_checkout(
        &state,
        cart_id,
        &req.email,
    )
    .await?;

    Ok(Json(order.into()))
}
```
