---
title: Decision Tree
order: 10
summary: Where each cart operation belongs, based on whether someone on the business side would ask about it.
---

# Decision Tree

An architectural rule that does not help you make decisions ends up as decoration. This tree exists to answer a concrete question: does this operation contain a business decision, or does it only perform a technical task?

```mermaid
flowchart TD
    Q{"Would someone on the business side<br/>ask about this?"}
    F["<b>api/ → flows/</b><br/>Queries fx/db and applies rules"]
    S["<b>api/</b><br/>Saves through fx/db if there are changes"]
    T["<b>api/ → fx/</b><br/>Performs the technical task"]

    Q -->|Yes| F
    F --> S
    Q -->|No| T
```

And if another system needs to be contacted after the write, that stays in `api/` or `api/actions/`.

| Operation | Path | Why |
| --- | --- | --- |
| View the cart | `api/` → `fx/db/` | Read without a rule |
| List active products | `api/` → `fx/db/` | Technical filter |
| Add a product | `api/` → `flows/` → `api/` → `fx/db/` | The `flow` queries and applies domain rules; `api/` saves the cart |
| Apply a coupon | `api/` → `flows/` → `api/` → `fx/db/` | The `flow` applies the promotion; `api/` saves the result |
| Checkout | `api/` → `flows/` → `api/` → `fx/db/`, then actions | The `flow` builds the order; `api/` saves it and coordinates payment and notification |
| Touch `updated_at` | `api/` → `fx/db/` | Technical field |

## If there is still doubt: read vs. write

```mermaid
flowchart TD
    Q{"Read only?"}
    L{"Business filter<br/>or permission?"}
    W{"Validation<br/>or rule?"}
    F["<b>flows/</b><br/>Applies the rules"]
    T["<b>Direct fx/ call</b><br/>From api/, without a flow"]

    Q -->|Yes| L
    Q -->|No| W
    L -->|Yes| F
    L -->|No| T
    W -->|Yes| F
    W -->|No| T
```

This is adaptive architecture. The tree helps avoid creating an empty `flow` while also avoiding hiding a rule inside the handler. It is not about choosing the shortest path, but the place that makes the operation easiest to understand.

For operations involving changes, the `flow` can query `fx/db/`, but it does not write. `api/` receives its result and performs the write, keeping the same transaction when the rule requires it.
