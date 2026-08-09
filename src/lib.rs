//! Avoiding allocations on stable Rust made easy.
//!
//! This crate provides a very thin wrapper over a [memory arena](https://www.capturedlambda.dev/blog/zig-allocators-rust_ergo/), allowing unnecessary allocations to be avoided without manually managing pre-allocated collections.
//!
//! # Examples
//!
//! Create a [`Scratchpad`] once, then use a [`ScratchpadGuard`] to build temporary
//! collections backed by the arena. When the guard is dropped, the arena is cleared
//! and its memory is reused by later guards:
//!
//! ```
//! use scratchpads::Scratchpad;
//!
//! let mut pad = Scratchpad::new();
//!
//! for chunk in [[3_u32, 1, 2], [6, 5, 4]] {
//!     let guard = pad.guard();
//!
//!     let mut sorted = guard.vec();
//!     sorted.extend(chunk);
//!     sorted.sort_unstable();
//!
//!     assert!(sorted.is_sorted());
//! } // the guard is dropped here, clearing the arena for the next iteration
//! ```
//!
//! Multiple collections can share a single guard:
//!
//! ```
//! use scratchpads::Scratchpad;
//!
//! let mut pad = Scratchpad::with_capacity(1024);
//! let guard = pad.guard();
//!
//! let mut names = guard.vec();
//! names.extend(["alice", "bob"]);
//!
//! let boxed = guard.alloc(42_u32);
//!
//! assert_eq!(names.as_slice(), ["alice", "bob"]);
//! assert_eq!(*boxed, 42);
//! ```
//!
//! # Feature flags
//!
//! - `hashbrown` *(enabled by default)*: Provides `ScratchpadMap` and `ScratchpadSet`.
//! - `linked-list`: Provides `ScratchpadLinkedList`. **Requires `std`.**
//! - `pstd`: Provides `ScratchpadString`. **Requires `std`.**

#![no_std]
#![forbid(non_ascii_idents)]
#![warn(missing_docs)]
#![forbid(unsafe_code)]
#![warn(let_underscore)]
#![warn(clippy::pedantic)]
#![warn(clippy::cargo)]
#![allow(clippy::multiple_crate_versions, reason = "Unresolvable")]
#![warn(clippy::nursery)]
#![warn(clippy::restriction)]
#![allow(clippy::blanket_clippy_restriction_lints, reason = "Conflicting lint")]
#![allow(clippy::allow_attributes, reason = "Conflicting lint")]
#![allow(clippy::exhaustive_structs, reason = "API")]
#![allow(clippy::pub_use, reason = "API")]
#![allow(clippy::arbitrary_source_item_ordering, reason = "Style")]
#![allow(clippy::single_char_lifetime_names, reason = "Style")]
#![allow(clippy::implicit_return, reason = "Style")]

use core::alloc::Layout;

#[cfg(feature = "hashbrown")]
use core::hash::BuildHasher;

use allocator_api2::{boxed::Box, vec::Vec};
use bump_scope::{Bump, alloc::Global, settings::BumpSettings};

#[cfg(feature = "hashbrown")]
use hashbrown::{HashMap, HashSet};
#[cfg(feature = "linked-list")]
use linked_list::LinkedList;
#[cfg(feature = "pstd")]
use pstd::StringA;

pub use allocator_api2;
pub use bump_scope;

#[cfg(feature = "hashbrown")]
pub use hashbrown;
#[cfg(feature = "linked-list")]
pub use linked_list;
#[cfg(feature = "pstd")]
pub use pstd;

#[derive(Default, Debug)]
#[must_use]
/// A memory arena.
///
/// Collections backed by the arena can be created using [`ScratchpadGuard`], which automatically clears the arena when dropped.
pub struct Scratchpad {
    /// The inner memory arena.
    pub arena: ScratchpadArena,
}

impl Scratchpad {
    #[inline]
    /// Creates an arena without allocating.
    pub const fn new() -> Self {
        Self {
            arena: Bump::unallocated(),
        }
    }
    #[inline]
    /// Creates an arena with capacity for at least `size` bytes.
    ///
    /// # Panics
    ///
    /// Panics if the allocation fails or if `size` exceeds [`isize::MAX`] when rounded up to the arena's memory alignment.
    #[allow(clippy::expect_used, reason = "Documented panic")]
    pub fn with_capacity(size: usize) -> Self {
        Self {
            arena: Bump::with_capacity(
                Layout::from_size_align(size, ALIGN)
                    .expect("`size` should not exceed `isize::MAX`"),
            ),
        }
    }
    #[inline]
    /// Reserves capacity for `additional` more bytes to be stored in the arena.
    ///
    /// # Panics
    ///
    /// Panics if the allocation fails.
    pub fn reserve(&mut self, additional: usize) {
        self.arena.reserve(additional);
    }
    #[inline]
    /// Creates a [`ScratchpadGuard`] which clears the arena when dropped.
    ///
    /// This allows for the creation of temporary collections backed by the arena.
    pub const fn guard(&mut self) -> ScratchpadGuard<'_> {
        ScratchpadGuard {
            inner: &mut self.arena,
        }
    }
    #[must_use]
    #[inline]
    /// Returns a reference to the inner memory arena.
    pub const fn arena(&self) -> &ScratchpadArena {
        &self.arena
    }
    #[must_use]
    #[inline]
    /// Returns a mutable reference to the inner memory arena.
    pub const fn arena_mut(&mut self) -> &mut ScratchpadArena {
        &mut self.arena
    }
}

impl Clone for Scratchpad {
    /// Equivalent to [`Scratchpad::new`].
    #[inline]
    fn clone(&self) -> Self {
        Self::new()
    }
    /// Clears `self` without inheriting `source`'s contents or capacity.
    #[inline]
    fn clone_from(&mut self, _source: &Self) {
        self.arena.reset();
    }
}

/// Memory alignment (must be 1, 2, 4, 8, or 16).
const ALIGN: usize = 8;

/// The underling memory arena used by [`Scratchpad`].
pub type ScratchpadArena = Bump<Global, BumpSettings<ALIGN, true, false, false, true, true, 512>>;
/// A [`Scratchpad`] backed [`Box`].
pub type ScratchpadBox<'a, T> = Box<T, &'a ScratchpadArena>;
/// A [`Scratchpad`] backed [`Vec`].
pub type ScratchpadVec<'a, T> = Vec<T, &'a ScratchpadArena>;
#[cfg(feature = "pstd")]
/// A [`Scratchpad`] backed [`String`](StringA).
pub type ScratchpadString<'a> = StringA<&'a ScratchpadArena>;
#[cfg(feature = "hashbrown")]
/// A [`Scratchpad`] backed [`HashSet`].
pub type ScratchpadSet<'a, T, S> = HashSet<T, S, &'a ScratchpadArena>;
#[cfg(feature = "hashbrown")]
/// A [`Scratchpad`] backed [`HashMap`].
pub type ScratchpadMap<'a, K, V, S> = HashMap<K, V, S, &'a ScratchpadArena>;
#[cfg(feature = "linked-list")]
/// A [`Scratchpad`] backed [`LinkedList`].
pub type ScratchpadLinkedList<'a, T> = LinkedList<T, &'a ScratchpadArena>;

#[derive(Debug)]
#[must_use]
/// A guard which clears the underlying memory arena when dropped, allowing its memory to be reused by later guards.
///
/// Clearing the memory arena may free a subset of the arena's inner memory in order to improve spatial locality for subsequent iterations.
pub struct ScratchpadGuard<'a> {
    /// The inner memory arena.
    pub inner: &'a mut ScratchpadArena,
}

#[allow(clippy::missing_trait_methods, reason = "Unnecessary")]
impl Drop for ScratchpadGuard<'_> {
    #[inline]
    fn drop(&mut self) {
        self.reset();
    }
}

impl ScratchpadGuard<'_> {
    #[must_use]
    #[inline]
    /// Returns a reference to the inner memory arena.
    pub const fn arena(&self) -> &ScratchpadArena {
        self.inner
    }
    #[must_use]
    #[inline]
    /// Returns a mutable reference to the inner memory arena.
    pub const fn arena_mut(&mut self) -> &mut ScratchpadArena {
        self.inner
    }
    #[must_use]
    #[inline]
    /// Returns a [`ScratchpadBox`] backed by the arena.
    ///
    /// # Panics
    ///
    /// Panics if the allocation fails.
    pub fn alloc<T>(&self, value: T) -> ScratchpadBox<'_, T> {
        self.inner.alloc(value).into_box(&*self.inner)
    }
    #[must_use]
    #[inline]
    /// Returns a [`ScratchpadVec`] backed by the arena.
    pub const fn vec<T>(&self) -> ScratchpadVec<'_, T> {
        Vec::new_in(self.inner)
    }
    #[must_use]
    #[inline]
    /// Returns a [`ScratchpadVec`] with at least the specified capacity backed by the arena.
    ///
    /// # Panics
    ///
    /// Panics if the allocation fails.
    pub fn vec_with_capacity<T>(&self, capacity: usize) -> ScratchpadVec<'_, T> {
        Vec::with_capacity_in(capacity, self.inner)
    }
    #[cfg(feature = "pstd")]
    #[must_use]
    #[inline]
    /// Returns a [`ScratchpadString`] backed by the arena.
    pub const fn string(&self) -> ScratchpadString<'_> {
        StringA::new_in(self.inner)
    }
    #[cfg(feature = "hashbrown")]
    #[must_use]
    #[inline]
    /// Returns a [`ScratchpadSet`] with the given hasher backed by the arena.
    pub const fn set<T, S>(&self, hasher: S) -> ScratchpadSet<'_, T, S>
    where
        S: BuildHasher,
    {
        HashSet::with_hasher_in(hasher, self.inner)
    }
    #[cfg(feature = "hashbrown")]
    #[must_use]
    #[inline]
    /// Returns a [`ScratchpadSet`] with the given hasher and at least the specified capacity backed by the arena.
    ///
    /// # Panics
    ///
    /// Panics if the allocation fails.
    pub fn set_with_capacity<T, S>(&self, capacity: usize, hasher: S) -> ScratchpadSet<'_, T, S>
    where
        S: BuildHasher,
    {
        HashSet::with_capacity_and_hasher_in(capacity, hasher, self.inner)
    }
    #[cfg(feature = "hashbrown")]
    #[must_use]
    #[inline]
    /// Returns a [`ScratchpadMap`] with the given hasher backed by the arena.
    pub const fn map<K, V, S>(&self, hasher: S) -> ScratchpadMap<'_, K, V, S>
    where
        S: BuildHasher,
    {
        HashMap::with_hasher_in(hasher, self.inner)
    }
    #[cfg(feature = "hashbrown")]
    #[must_use]
    #[inline]
    /// Returns a [`ScratchpadMap`] with the given hasher and at least the specified capacity backed by the arena.
    ///
    /// # Panics
    ///
    /// Panics if the allocation fails.
    pub fn map_with_capacity<K, V, S>(
        &self,
        capacity: usize,
        hasher: S,
    ) -> ScratchpadMap<'_, K, V, S>
    where
        S: BuildHasher,
    {
        HashMap::with_capacity_and_hasher_in(capacity, hasher, self.inner)
    }
    #[cfg(feature = "linked-list")]
    #[must_use]
    #[inline]
    /// Returns a [`ScratchpadLinkedList`] backed by the arena.
    pub fn linked_list<T>(&self) -> ScratchpadLinkedList<'_, T> {
        LinkedList::new_in(self.inner)
    }
    #[inline]
    /// Resets the memory arena.
    ///
    /// This may free a subset of the arena's inner memory in order to improve spatial locality for subsequent iterations. Use [`Self::reset_retaining_capacity`] to retain all of the arena's capacity instead.
    pub fn reset(&mut self) {
        self.inner.reset();
    }
    /// Resets the memory arena while retaining all of its capacity.
    ///
    /// Unlike [`Self::reset`], this does not free any of the arena's inner memory.
    #[inline]
    pub fn reset_retaining_capacity(&mut self) {
        self.inner.reset_to_start();
    }
}
