---
title: Principles
order: 2
summary: What each layer can do, what is forbidden, and why.
---

# Principles

DFE was created to avoid unnecessary ceremony and optimize for one thing:
**every change should be reasoned about locally**. A developer should understand
what changes, why it changes, and what breaks without going through the entire system.

If a new engineer cannot locate where a rule lives, follow the main flow,
and see where effects occur **within a reasonable time**, the system is hostile.

## Hard rules

| Principle | Rule |
| --- | --- |
| `domain` is 100% pure | No I/O, no infrastructure dependencies. Only types, states, and invariants. |
| `flows` queries and decides | It can read through `fx/db/`, applies rules, and returns the result without persisting it. |
| `flows` has no external effects | **Forbidden:** `INSERT`/`UPDATE`/`DELETE`, cache, events, or calls to external APIs. |
| `fx/db` is primitive | Only `SELECT`, `INSERT`, `UPDATE`, and `DELETE`. No layers or repositories on top. |
| `api` executes and orchestrates | Opens the transaction, calls the `flow`, saves through `fx/db/`, and triggers cache, events, or other effects. |
| Explicit coupling | The `flow` calls `fx/db/` by name. The compiler tells you what changes and what breaks. |
| No layers without value | If a layer introduces no rule, boundary, or clear semantics, it does not exist. |
| Abstraction with a real cost | No preventive `Repository` traits, `Ports & Adapters`, or `Box<dyn>`. A *trait* is introduced when there are two real implementations or a clear boundary. |

## On reads and effects

In DFE, we do not use the functional programming definition of side effects, nor
do we claim that a read is pure. In DFE, **an effect is something
that changes the state of the system or performs an outward-facing action**: persisting, invalidating
a cache, publishing an event, or sending an email.

Three practical rules follow from this:

- **Allowing `flows/` to call `fx/db/` queries** keeps the rules
  close to the data and avoids anemic services. SQL never lives in `flows/`.
- **Keeping writes and actions in `api/`** makes the real impact of
  an operation visible as soon as you open the entry point.
- **Keeping queries and writes in the same transaction** in `api/` when
  the business rule requires it.

## Why these names

In **DFE**, `flow` directs attention to the operation and `fx` to interactions with the outside world. They could have been called `service`, `usecase`, or `repository`, but those names carry mental habits and can lead to thinking about dependency injection, interfaces, or other patterns before thinking about the problem.
