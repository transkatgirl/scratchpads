# Scratchpads

Avoiding allocations on stable Rust made easy.

[![crates.io](https://img.shields.io/crates/v/scratchpads.svg)](https://crates.io/crates/scratchpads) [![docs.rs](https://img.shields.io/docsrs/scratchpads.svg)](https://docs.rs/scratchpads) [![Unlicense license](https://img.shields.io/crates/l/scratchpads)](https://github.com/transkatgirl/scratchpads/blob/main/LICENSE)

This crate provides a very thin wrapper over a [memory arena](https://www.capturedlambda.dev/blog/zig-allocators-rust_ergo/), allowing unnecessary allocations to be avoided without manually managing pre-allocated collections.

## Examples

```rust
use scratchpads::Scratchpad;

let mut pad = Scratchpad::new();

for chunk in [[3_u32, 1, 2], [6, 5, 4]] {
    let guard = pad.guard();

    let mut sorted = guard.vec();
    sorted.extend(chunk);
    sorted.sort_unstable();

    assert!(sorted.is_sorted());
} // the guard is dropped here, clearing the arena for the next iteration
```

Multiple collections can share a single guard:

```rust
use scratchpads::Scratchpad;

let mut pad = Scratchpad::with_capacity(1024);
let guard = pad.guard();

let mut names = guard.vec();
names.extend(["alice", "bob"]);

let boxed = guard.alloc(42_u32);

assert_eq!(names.as_slice(), ["alice", "bob"]);
assert_eq!(*boxed, 42);
```

## License

Released into the public domain under the [Unlicense](LICENSE).
