# Scratchpads

Avoiding allocations on stable Rust made easy.

This crate provides a very thin wrapper over a [memory arena](https://www.capturedlambda.dev/blog/zig-allocators-rust_ergo/), allowing unnecessary allocations to be avoided without manually managing pre-allocated collections.
