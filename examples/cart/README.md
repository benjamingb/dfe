# Shopping Cart

The code in these examples is licensed under [MIT](../../LICENSE-MIT).
The explanatory text is licensed under [CC BY 4.0](../../LICENSE-CC-BY-4.0.md).

One domain in three sizes, showing how the same operation grows. The integrated `manifesto` crate also provides runnable examples of the cases described in the documentation.

| Size | What it shows |
| --- | --- |
| [Simple](simple/README.md) | Add a product: a local rule and a stock query |
| [Intermediate](intermediate/README.md) | Quantity gets its own type, a coupon appears, and each operation has its own flow |
| [Complex](complex/README.md) | Prepare an order with a total and discount; coordinate charging, publication, and notification after saving it |
| [Manifesto](manifesto/README.md) | Runnable in-memory examples of the documented paths, errors, context, cache, checkout, and outbox; optional PostgreSQL adapter |

Run the examples and their tests from this directory:

```bash
cargo test --workspace
cargo check -p dfe-cart-manifesto --features postgres
```

## What grows

First, we add products. Then we need to limit the accumulated quantity and apply a coupon. At checkout, returning the cart is no longer enough: we need to prepare an order and, once it is saved, publish its creation and notify the customer.

Growth adds rules and operations, not a longer chain of layers. The domain still does not query external systems; flows query and prepare the result; API writes and coordinates; `fx/` contains external access functions. The intermediate example's GET still goes directly to `fx/db`, even alongside operations that use flows.

## What the examples leave out

The three sizes are reference sketches, not complete stores. Each size shows the pieces needed for its explanation; you do not need to create all those folders from day one. The `manifesto` crate is runnable without external services and uses an in-memory store to make the documented behavior testable.

The HTTP server, SQL, external clients, and real transactions are not implemented. `&mut ()` marks where a connection or transaction is borrowed, and commit comments indicate a step that must be executed and checked with the chosen driver. Unimplemented external functions return explicit errors, not simulated success.

Error types preserve the separation between domain, operation, and external access. Translation into HTTP responses is outside the sketch's scope.
