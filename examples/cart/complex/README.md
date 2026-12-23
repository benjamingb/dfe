# Complex Cart

Now we want to complete checkout. Checkout no longer returns the modified cart: it prepares an order with its total. That does not make it responsible for saving the order or notifying other systems.

## How the operation grows

1. API gives the flow the cart identifier and a previously obtained order identifier. Generating it is outside the example's scope; the flow does not use a fixed value.
2. The flow queries the cart through `fx/db`, including quantities, prices, and the accepted discount.
3. `Order::from_cart` rejects an empty cart, quantities outside 1–99, and discounts outside 0–100%. It calculates the total with overflow checks and returns the order. The discount is rounded down to cents; a 100% discount can leave a zero total.
4. API saves the order and commits the transaction.
5. After commit, API attempts to charge, publish the order's creation, and send the customer a confirmation through `api/actions/complete_checkout`.

The domain calculates from the data it receives; it does not look up prices, save data, or publish events. The flow keeps the query-and-preparation path. The subsequent sequence belongs to API, even though its concrete calls live in `fx/`.

## Why extract an action?

These calls are grouped here to show coordination that a gRPC entry point could also use: charge, publish, then notify, always after commit. If only one handler uses it and it reads well there, it can stay in that handler.

The sequence attempts every action even when an earlier action fails. `AfterCommit` preserves the order identifier and failed stages: the order is already saved, and the entire checkout must not be repeated as if nothing happened.

This shows where the coordination belongs; it does not guarantee event, email, or payment delivery. The clients and retries are not implemented here. The [integrated example](../manifesto/README.md) provides in-memory versions and tests for failures and idempotent charging.

```text
src/
├── domain/order.rs
├── flows/checkout.rs
├── fx/
│   ├── db.rs
│   ├── events.rs
│   ├── notifications.rs
│   └── payments.rs
└── api/
    ├── http.rs
    └── actions/complete_checkout.rs
```

The code focuses on preparing the order; it does not repeat files from earlier operations. `Cart` contains the data needed for this calculation, and `Order` shows only identity and total, not all the lines or states of a real order. The driver, commit, and external clients remain unimplemented, as explained in the [example scope](../README.md).
