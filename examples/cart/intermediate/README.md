# Intermediate Cart

We still add products, but quantities now range from 1 to 99 units. `Quantity` validates the input, and the cart checks the sum when adding a product already present. If it exceeds the limit, it returns an error without changing the previous quantity.

Another operation appears: applying a coupon. It is not added as another condition inside `add_product`; it has its own flow.

## Where each decision belongs

| Operation | Flow | Domain | API |
| --- | --- | --- | --- |
| Add a product | Queries the cart and product; passes stock to the domain | Validates the new and accumulated quantity and checks stock | Validates input, saves the cart, and commits |
| Apply a coupon | Queries the cart and coupon; reports missing data | Rejects an empty cart, inactive coupon, or discount outside 1–100% | Saves the cart with the coupon and commits |
| View the cart | Not needed | No additional rule | Queries `fx/db` directly |

Querying the coupon does not decide whether it can be applied: that rule belongs to the domain. The flow does not invent a discount either; it uses the retrieved percentage. In this sketch, `active` represents whether the coupon is enabled; dates, combinations, and customer-specific conditions are not modeled.

Both flows that prepare changes return the cart in memory. API remains the place for writes, even with more than one operation.

```text
src/
├── domain/
│   ├── cart.rs
│   └── quantity.rs
├── flows/
│   ├── add_product.rs
│   └── apply_coupon.rs
├── fx/db.rs
└── api/http.rs
```

The database functions and transaction are placeholders, not working implementations. The [example scope](../README.md) details these omissions. The [integrated example](../manifesto/README.md) provides an in-memory implementation and tests for these paths.

The next step is [preparing the order](../complex/README.md): the operation's result changes, and actions follow the write, but who queries, decides, and writes does not change.
