---
title: Domain
order: 4
summary: The cart and its rules, without knowing that a database exists.
---

# Domain

Here we are talking about domain in the usual sense: business concepts and the rules that govern them. In a store, a cart contains products and does not accept zero quantities. That remains true whether the request arrives over HTTP or by another means, and it does not depend on the database we use.

DFE preserves the separation between business and infrastructure also found in DDD, Clean Architecture, and hexagonal architecture. It does not propose a new meaning for domain; the name `domain/` describes exactly what belongs there.

In Rust, these rules are expressed with structs, enums, functions, and impl blocks. There is no need to add every piece of DDD to get started; each one should address a project need.

## What belongs and what does not

**Hard rule:** `domain/` remains isolated from all infrastructure: no database, network, cache, or I/O. We must keep it pure, but without falling into dogmatism. If a concrete need justifies relaxing that boundary—such as generating a UUID or accessing the system clock—it can be done, always as a conscious exception and never as the rule.

For example, the cart knows nothing about the ORM, Redis, HTTP, or Kafka:

```rust
pub struct Cart {
    id: CartId,
    customer_id: CustomerId,
    items: Vec<CartItem>,
}

pub struct CartItem {
    product_id: ProductId,
    quantity: u32,
}
```

The zero-quantity rule lives directly in the type:

```rust
impl Cart {
    pub fn add_product(
        &mut self,
        product_id: ProductId,
        quantity: u32,
    ) -> Result<(), CartError> {
        if quantity == 0 {
            return Err(CartError::InvalidQuantity);
        }
        // the rest of the cart's rules
        Ok(())
    }
}
```

## Rules that depend on external data

Checking whether a product exists or how much stock remains requires database access. The `flow` obtains this information through `fx/db/`; a read-only query does not, by itself, change business state.

Deciding whether the requested quantity exceeds available stock **is still a business rule**: needing external data does not turn it into a technical rule. The domain receives it as an argument without knowing which table it came from:

```rust
impl Cart {
    pub fn add_product(
        &mut self,
        product_id: ProductId,
        quantity: Quantity,
        available_stock: u32,
    ) -> Result<(), CartError> {
        if quantity.as_inner() > available_stock {
            return Err(CartError::InsufficientStock);
        }
        // the rest of the cart's rules
        Ok(())
    }
}
```

This way, retrieving information and deciding what to do with it remain separate concerns.

## Tests

The domain is tested without a database. To check a stock rule, it is enough to provide an available quantity and a requested quantity; we do not need to execute a `SELECT`.

- **`domain/`**: pure, instantaneous unit tests.
- **`flows/`**: tested against the real database to check the queries and the result.
- **`api/`**: complete test of the operation, including the write and follow-up effects.

## When a rule deserves a type

In the simple cart we use a `u32` and check the quantity when adding the product. When a quantity appears in several operations and the same validations are repeated, giving it its own type is worth considering.

`Quantity` expresses that we are not working with just any number, but with a quantity that satisfies the domain's rules. It is the *value object* familiar from other design approaches; DFE gives it no different meaning. It is identified by its value, not by an identity of its own.

In the intermediate example, the quantity must be between 1 and 99. The constructor checks that condition, and the private field prevents another module from creating a quantity without going through validation:

```rust
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Quantity(u32);

#[derive(Debug)]
pub enum QuantityError {
    Invalid,
}

impl Quantity {
    pub fn try_new(raw: u32) -> Result<Self, QuantityError> {
        if raw == 0 || raw > 99 {
            return Err(QuantityError::Invalid);
        }
        Ok(Self(raw))
    }

    pub fn as_inner(&self) -> u32 {
        self.0
    }
}
```

Once created, the value can be used without repeating the range check. `as_inner` lets callers read the number, but not change it from outside the type.

> [NOTE]
> Any other way of constructing the type—including JSON deserialization—must respect the same validation. Deriving `Deserialize` without checking it would allow callers to bypass the constructor and slip in invalid values.

There is no need to create a type for every field. It is worthwhile when it expresses a rule or prevents confusing distinct values, not just to wrap a `String` or a number. The `Quantity` example is in `examples/cart/intermediate/src/domain/quantity.rs`.
