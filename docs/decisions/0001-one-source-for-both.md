# 1. Each task is written once

## Question

Two programs in two languages can differ in their algorithm, and the time then compares the algorithm.

## Decision

One file holds the tasks. It is Rust, Rattle's Rust dialect and plain Rattle at once, with the mark
`//@rattle ` on the lines that only plain Rattle reads.

## Why

The same bodies, so only the language, the checks and the allocator differ.

## Rejected

A file for each language, kept alike by hand.
