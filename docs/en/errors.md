---
title: Errors
order: 8
summary: Rules, operations, and transports do not fail in the same way.
---

# Errors

Adding a product can fail because the quantity is zero, because we cannot find the cart, or because the database does not respond. These are not three ways of saying the same thing. In one case a rule is violated, in another we cannot complete the operation, and in the third data access fails. If we turn everything into “could not add the product,” we lose information needed to respond and find the problem.

## The domain explains which rule was not met

`Cart` can reject a zero quantity or insufficient stock without knowing a database exists. Its error belongs to the domain because it describes a cart rule. The same applies when `Quantity` rejects an out-of-range number: *value objects* are one case, not the only reason to have domain errors.

```rust
#[derive(Debug)]
pub enum CartError {
    InvalidQuantity,
    InsufficientStock,
}
```

The domain does not return an HTTP status, a `tonic::Status`, or a `sqlx::Error`. If tomorrow we call `Cart::add_product` from a background task, the error will still make sense.

## The flow explains why it could not complete the operation

The `flow` needs more information than the cart: it queries whether it exists, retrieves the product, and passes the available stock to the domain. It can fail before reaching a `Cart` rule or receive an error while applying it. That is why its error is not just another name for `CartError`.

```rust
#[derive(Debug)]
pub enum AddProductError {
    CartNotFound,
    ProductNotFound,
    Domain(CartError),
    Db(sqlx::Error),
}
```

`CartNotFound` occurs when a query returns `None`: the database did not fail, but something the operation needs is missing. `Db` preserves a query failure. `Domain` preserves the cart's rejection without turning it into a generic message or repeating its variants in two places.

The `flow` performs that conversion when applying the rule:

```rust
cart.add_product(product.id(), quantity, product.stock)
    .map_err(AddProductError::Domain)?;
```

If in some case you need to distinguish a `CartError` variant because it has its own meaning within the operation, you can convert it explicitly. What matters is not losing the reason just to give all errors the same type.

## `fx` preserves the technical failure

An `fx/db` function can return `Result<Option<Cart>, sqlx::Error>`. `Ok(None)` means it did not find the data; `Err` means it could not complete the query. The `flow` decides that the absence is `CartNotFound`, but the SQLx error remains the technical cause of a data access failure.

There is no need to create a separate error for every `fx` function. For a simple query, the driver's error may be enough. When an integration needs to distinguish useful situations, such as an unavailable service or an invalid response, an integration-specific error can name them without spreading SDK details throughout the project.

It is worth preserving the technical cause rather than immediately reducing it to a `String`. In Rust, we can implement `std::error::Error` and expose it through `source()`, or use `thiserror` to generate those implementations. This lets us log the detail without making the domain know about SQLx or the provider's SDK.

## API decides how to respond

`api/` can receive an error from the `flow`, but it can also fail on its own: the JSON may be malformed, the write may fail, or *commit* may not complete. That is why `ApiError::Database` does not need to go through `AddProductError`: the `flow` did not execute that write.

```rust
#[derive(Debug)]
pub enum ApiError {
    BadRequest,
    AddProduct(AddProductError),
    Database(sqlx::Error),
}
```

The distinction is visible when calling the operation and saving its result:

```rust
let cart = flows::cart::add_product(
    &mut tx,
    request.cart_id,
    request.product_id,
    request.quantity,
)
.await
.map_err(ApiError::AddProduct)?;

fx::db::update_cart(&mut tx, &cart)
    .await
    .map_err(ApiError::Database)?;

tx.commit().await.map_err(ApiError::Database)?;
```

If the `flow` fails, `api/` does not execute the write. If the write fails, it does not try to commit. If *commit* returns an error, it does not respond as though the operation succeeded; after a lost connection, it may be necessary to check the result before retrying.

Only the transport adapter decides which response to send. The same `flow` error can be translated to HTTP or gRPC without changing the domain or the operation. This table shows one possible choice, not codes that DFE imposes:

| Situation | HTTP | gRPC |
| --- | --- | --- |
| Invalid quantity | 422 | `INVALID_ARGUMENT` |
| Cart or product not found | 404 | `NOT_FOUND` |
| Insufficient stock | 409 | `FAILED_PRECONDITION` |
| Unexpected query, write, or commit failure | 500 | `INTERNAL` |

The detail of a technical failure is logged with the operation's context; there is no need to return the SQL query or the provider's internal message to the client. For a known rejection, `api/` can respond with a code and message that allow the caller to correct the request.

This is not about creating four versions of every error. `CartError` explains which rule failed; `AddProductError`, what prevented the operation from completing; `fx`, the technical cause; `api/` decides how to communicate it. We create a type or conversion when it adds that information, not just because there is another folder.
