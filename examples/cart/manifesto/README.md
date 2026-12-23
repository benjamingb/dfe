# Integrated manifesto examples

This crate makes the cases from `docs/en` runnable without external services. It uses an in-memory store with transactions and explicit failures. It is not a production service.

| Documentation | Example |
| --- | --- |
| Domain, Flows, Errors | `domain.rs` and `flows.rs`: `Quantity`, stock and coupon rules, domain/operation/database errors |
| Architecture, Structure, Decision Tree | `api.rs`: health, direct reads, technical write, pure calculation, eligible promotions, add, coupon, checkout |
| API, Effects | `api.rs` and `fx.rs`: writes in API, cache invalidation, event publication, charging and email after commit |
| Integration with Other Patterns | `api.rs`: request and tenant context, shared HTTP/gRPC adapters, outbox and duplicate publication |
| PostgreSQL primitives | `postgres.rs` and `schema.sql`: SQLx `get_product`, `get_cart`, `update_cart`, and `insert_order` |

The HTTP and gRPC modules show transport adapters calling the same operation; they do not start servers. Payments, events and notifications are in-memory clients with injectable failures, not external providers. The outbox intentionally demonstrates the duplicate that can occur when publication succeeds but marking the event as sent fails.

```bash
cargo test -p dfe-cart-manifesto
cargo check -p dfe-cart-manifesto --features postgres
```

The PostgreSQL adapter is compiled with `--features postgres`. The provided SQL is a starting schema, not a migration runner. The default tests do not require a PostgreSQL server.
