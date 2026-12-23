---
title: Manifesto
order: 1
summary: DFE is a way to implement and/or structure Rust backend services simply and naturally.
---
# Manifesto

**Domain–Flow–Effects (DFE)** is an architectural proposal for implementing backend services in Rust. It starts from the premise: **architecture should flow with the language, not fight it.**

## How I arrived at this proposal

When I started developing backend services in Rust, I tried to organize my projects and apply the same patterns I used in other OOP languages I already knew. Some fit very well, but with others I felt I was forcing the language. Instead of helping me, these patterns started to become an obstacle.

One of the patterns I found hardest to implement was dependency injection (DI). Passing a reference meant not only using a trait, but also taking ownership, borrowing, lifetimes, etc. into account. It ended up becoming cumbersome. I could use generics, dynamic dispatch, and other options, but I kept fighting the language, and it felt very unnatural.

I do not think those OOP design and architecture patterns are wrong; rather, many do not fit Rust, or they fade away and are not necessary because of how the language is designed.

That is how I arrived at DFE: a convention that reflects how I prefer to structure my services in Rust.

## What does DFE mean?

**DFE** is an acronym for **Domain** / **Flow** / **Effects**.

It defines four main layers, each with clearly defined responsibilities.

| Location | Responsibility |
| --- | --- |
| `domain` | Model data, states, and business rules in pure code, isolated from all infrastructure. |
| `flows` | Represent a business operation: query the data it needs through `fx/db/`, apply domain rules, and return the result without persisting it or triggering external actions. |
| `fx` | Implement primitive interactions with the outside world (database reads and writes, networking, cache, external services) using `domain/` types, without depending on `flows/`. |
| `api` | The system's entry point and orchestrator: receive requests or commands, open transactions, call the corresponding `flow`, persist changes through `fx/db/`, and coordinate post-commit actions (cache invalidation, events, notifications). |

> [NOTE]
> About **api/**: Although the name suggests HTTP or gRPC, in DFE *api/* represents any entry point into the system. Depending on the type of service, it can contain REST handlers, gRPC services, CLI commands, queue consumers, or scheduled tasks.

If you are familiar with *Clean Architecture* or *hexagonal architecture*, you will find similarities with *services*, *use cases*, *infrastructure*, or *repositories*. Yes, they are similar, but the concepts in **DFE** have a slightly different scope. That is why I deliberately chose not to use the same names: to avoid confusion and carrying over the mental habits of those paradigms.

## Why choose DFE?

*Clean Architecture* and *hexagonal architecture* have helped many teams separate responsibilities and control dependencies. I do not consider them wrong, nor do I think **DFE** solves every problem better than they do. Their principles can also be applied in Rust.

What I propose with **DFE** is a concrete convention for bringing those ideas into Rust code: **domain** expresses the rules, **flows** shows the operation, **fx** groups interactions with the outside world, and **api** exposes the system's entry point and orchestrates the work. This gives someone new to the project a clear place to start reading.

## Which projects is it for?

**DFE** is initially intended for implementing backend services in Rust; it does not claim to be a universal architecture. Kernels, drivers, embedded systems, libraries, compilers, and engines may have different design needs. For example, a simple structure may be enough for a small CLI or script.
