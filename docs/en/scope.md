---
title: What Stays Out
order: 11
summary: What DFE leaves out unless it adds a rule, a meaningful separation, or clear semantics.
---

# What Stays Out

Over time, many architectures accumulate pieces nobody dares to remove. Not because they still solve a problem, but because they were once considered good practice. DFE prefers to ask first which concrete need each piece addresses.

These pieces are not part of the convention unless they solve an existing problem:

- An intermediate layer that adds no rule, meaningful separation, or semantics.
- A `Repository` trait for every table.
- Ports and adapters for a database that will not be replaced.
- A `usecase` that only forwards a call.
- DTOs and `From`/`Into` conversions for passing data between parts of the system when the input type or command is already enough.
- A `JOIN` used as the home of a business rule.
- Events used to tell the same service what it just wrote.
- Database mocks for testing a flow. Pure rules are tested in the domain. Flows are tested against the real database.

A `trait` may be appropriate if the project needs to express an abstraction and that approach fits the problem. For example, it can define common operations for different payment gateways: it is introduced when the multiple implementations already exist, not *just in case*.

DFE uses Rust's properties to organize the system: explicit data, functions with one job, and the compiler as a list of what still needs attention. The folder names differ from those of other architectures to avoid bringing their habits along too soon. This is not about rejecting a Rust construct because of its name, but introducing it when it meets a concrete need.
