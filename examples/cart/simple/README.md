# Simple Cart

Add a product. The domain rejects a zero quantity. The flow checks existence and stock by querying `fx/db`. API opens the transaction, receives the modified cart, saves it through `fx/db`, and commits.

One operation and a local rule are enough here. If quantity constraints or promotions appear, we can extend the domain and separate the operations, as shown in the [intermediate example](../intermediate/README.md).

```text
src/
├── domain/cart.rs
├── flows/add_product.rs
├── fx/db.rs
└── api/http.rs
```
