# 2. Compare checks and allocators apart from the language

## Question

Rust and Rattle differ in more than the language: in the checks while running and in the memory allocator.

## Decision

Three Rust versions (default, with mimalloc, with overflow checks) and two Rattle ones (the Rust dialect and
plain Rattle), all built for AVX2, which Rattle always uses.

## Why

Each difference can be read from two columns that differ in one thing.

## Rejected

One Rust and one Rattle version.
