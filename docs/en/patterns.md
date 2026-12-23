---
title: Integration with Other Patterns
order: 12
summary: How context, cache, events, and transports fit when the project needs them.
---

# Integration with Other Patterns

A system can use DFE without cache, events, or multiple services. DFE organizes code responsibilities; it does not decide for us how to deploy the system or communicate with others.

These are some decisions that may arise in a project and where they fit. They are application examples, not requirements for saying a system uses DFE. They are not new DFE patterns either: execution context, cache invalidation, and outbox solve familiar problems.

## Execution context

If an operation needs to know who executes the request or how to trace it, that information can be grouped and passed as an argument.

In this example, the entry point in `api/` obtains the user from the authenticated identity and generates an identifier for tracing execution:

```rust
pub struct RequestContext {
    pub user_id: UserId,
    pub request_id: Uuid,
    pub locale: String,
    pub trace_id: Option<String>,
}
```

The context contains execution data, not services or a dependency container. In a multi-tenant system, this same pattern is often extended to a `TenantContext` with the customer identifier, currency, and time zone.

There is no need to pass the entire structure to every function. If the `flow` only needs `user_id`, it can receive that value. If a rule uses language or currency, `api/` also provides that information. The domain does not need to know HTTP or the authentication mechanism.

Having a context does not guarantee data isolation. Queries and writes must respect that scope through filters, constraints, or database policies; accepting an identifier sent by the client is not enough.

In DFE, `api/` prepares the context, the `flow` receives what it needs to apply the rules, and `fx/db/` executes queries or writes within that scope. If a simple operation does not need this context, there is no need to add it.

## A cache after the write

Suppose querying the cart is expensive and we decide to cache a copy. That decision requires defining how long we can show stale data and what we do if the cache stops responding. DFE does not choose that tolerance for us.

One option is to invalidate the entry after the write is committed:

```mermaid
flowchart TD
    F["<b>flow</b><br/>Queries and applies rules"]
    S["<b>api → fx/db</b><br/>Saves the result"]
    C["<b>api</b><br/>Commits"]
    I["<b>api → fx/cache</b><br/>Invalidates the entry"]

    F -->|Result without persistence| S
    S --> C
    C --> I
```

Coordination stays in `api/`, and the cache call in `fx/cache/`. The `flow` still returns its result without invalidating anything. If the same script is used from HTTP and gRPC, it can be shared in `api/actions/`.

Waiting for invalidation to finish before responding does not guarantee consistency across the system. There is an interval between *commit* and invalidation, and a concurrent read can cache stale data again. If each instance has its own cache, invalidating this process's cache does not clear the others either.

Depending on the problem, expiration, data versions, or coordination between instances may be needed. If invalidation fails after *commit*, the change is already saved: the failure is logged and a recovery policy is applied, without pretending the write was rolled back. The response should distinguish a persisted change from a pending consequence so retries do not duplicate the operation.

## Events and the interval after commit

An event can notify other services that the order changed. Consumers can update projections, refresh caches, or start other work. Using it is a system decision, not a condition of DFE.

Publishing directly after *commit* is simple, but leaves a problem: the process can exit when the order is already saved and the message has not yet been published. Logging the error helps investigate it, but does not guarantee the notification arrives.

If losing that notification is acceptable and consumers can recover the data another way, direct publication may be enough. If delivery is required, a mechanism must preserve the pending work.

### When outbox is needed

With outbox, `api/` saves the change and a pending event record in the same database transaction. It does not publish to the bus inside that transaction:

**Saving the change and the pending event**

```mermaid
flowchart TD
    A["<b>api</b><br/>Opens the transaction"]
    F["<b>flow</b><br/>Queries and applies rules"]
    S["<b>api → fx/db</b><br/>Saves the result and the pending event<br/>in the same transaction"]
    C["<b>api</b><br/>Commits"]

    A --> F
    F -->|Result without persistence| S
    S --> C
```

**Publishing pending events**

The publisher runs separately:

```mermaid
flowchart TD
    R["<b>Publisher → fx/db</b><br/>Queries pending events"]
    P["<b>Publisher → fx/events</b><br/>Publishes the event"]
    S["<b>Publisher → fx/db</b><br/>Records delivery"]

    R --> P
    P --> S
```

The `flow` does not write the order or the outbox record. It can return facts resulting from the business decision; `api/` coordinates their persistence. The publisher is another execution entry point, not an HTTP request: its coordination can live in an `api/` module and use the same `fx/` functions. It does not need a `flow` if it only delivers pending messages without applying business rules.

Outbox avoids separating the change's *commit* from recording the pending notification, provided both are saved in the same transaction. It does not guarantee exactly-once delivery by itself: the publisher can send a message and fail before marking it as sent. After recovering, it may publish it again.

### Retries and duplicate messages

If the transport allows duplicates, the consumer needs to recognize already-processed messages or perform an idempotent operation: repeating it must not duplicate its result. For a payment, for example, simply repeating the call is not enough; it is worth using the idempotency key supported by the provider.

The retry policy must distinguish a transient failure from one that requires intervention. Attempts can be limited, retries spaced out, and messages that could not be processed retained for review. Timing, the number of attempts, and the acknowledgment mechanism depend on the system.

DFE lets you place coordination and external clients, but it does not replace that delivery design. If the provider offers no way to know whether an action completed, moving the call to another folder does not remove the uncertainty.

## HTTP and gRPC can share the operation

A project can use HTTP, gRPC, both, or neither. DFE does not require an internal or public transport.

If several entry points expose the same operation, each adapts its request to the data the `flow` needs and translates errors to its protocol (as shown in [API](api.md)). Writes and follow-up actions remain coordinated by `api/` and can be extracted to `api/actions/` so they are neither duplicated nor moved to the `flow`.

These integrations can grow without becoming new DFE rules. First we decide what the system needs; then we use the separation of responsibilities so that decision can be found and maintained.
