/*
 * The MIT License (MIT)
 * Copyright (c) 2018-2026 Joern Huxhorn
 *
 * Permission is hereby granted, free of charge, to any person obtaining a copy
 * of this software and associated documentation files (the “Software”), to deal
 * in the Software without restriction, including without limitation the rights
 * to use, copy, modify, merge, publish, distribute, sublicense, and/or sell
 * copies of the Software, and to permit persons to whom the Software is
 * furnished to do so, subject to the following conditions:
 *
 * The above copyright notice and this permission notice shall be included in
 * all copies or substantial portions of the Software.
 *
 * THE SOFTWARE IS PROVIDED “AS IS”, WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
 * IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
 * FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE
 * AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
 * LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM,
 * OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN
 * THE SOFTWARE.
 */

/*
 * Copyright 2018-2026 Joern Huxhorn
 *
 * Licensed under the Apache License, Version 2.0 (the "License");
 * you may not use this file except in compliance with the License.
 * You may obtain a copy of the License at
 *
 *     https://www.apache.org/licenses/LICENSE-2.0
 *
 * Unless required by applicable law or agreed to in writing, software
 * distributed under the License is distributed on an "AS IS" BASIS,
 * WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied.
 * See the License for the specific language governing permissions and
 * limitations under the License.
 */

#![doc(html_root_url = "https://docs.rs/rusty_ulid/3.0.0")]
#![deny(
    anonymous_parameters,
    bare_trait_objects,
    missing_copy_implementations,
    missing_debug_implementations,
    missing_docs,
    rust_2018_idioms,
    trivial_casts,
    trivial_numeric_casts,
    unreachable_pub,
    unused_import_braces,
    unused_qualifications,
    unused_results,
    variant_size_differences
)]
#![warn(clippy::all)]
//#![deny(clippy::pedantic)]
#![forbid(unsafe_code)]
#![cfg_attr(not(feature = "std"), no_std)]
#![allow(unknown_lints)]

//! # ULID - Universally Unique Lexicographically Sortable Identifier
//!
//! UUID can be suboptimal for many uses-cases because:
//!
//! - It isn't the most character efficient way of encoding 128 bits of randomness
//! - UUID v1/v2 is impractical in many environments, as it requires access to a unique, stable MAC address
//! - UUID v3/v5 requires a unique seed and produces randomly distributed IDs, which can cause fragmentation in many data structures
//! - UUID v4 provides no other information than randomness which can cause fragmentation in many data structures
//!
//! Instead, herein is proposed [ULID][ulidspec]:
//!
//! `01ARZ3NDEKTSV4RRFFQ69G5FAV`
//!
//! - 128-bit compatibility with UUID
//! - 1.21e+24 unique ULIDs per millisecond
//! - Lexicographically sortable!
//! - Canonically encoded as a 26 character string, as opposed to the 36 character UUID
//! - Uses [Crockford's base32][crockford] for better efficiency and readability (5 bits per character)
//! - Case insensitive
//! - No special characters (URL safe)
//! - Optional monotonic generation within a millisecond
//!
//! ## Compile-time operations
//!
//! [`Ulid::parse`], [`crockford::parse_crockford_u128`] and
//! [`crockford::parse_crockford_u64_tuple`] accept string literals in constant
//! expressions without any features.
//!
//! Use [`Ulid::from_u128`] and [`Ulid::to_u128`] for integers or
//! [`Ulid::from_bytes`] and [`Ulid::to_bytes`] for 16-byte big-endian arrays
//! in constant expressions. These conversions require no features.
//!
//! [`Ulid::timestamp`], [`Ulid::wrapping_increment`], [`Ulid::checked_increment`],
//! [`Ulid::with_random_msb_cleared`], [`Ulid::to_ascii`] and both
//! [Crockford encoders](crate::crockford) work in constant expressions without
//! any features. `Ulid::datetime()` and `Ulid::offsetdatetime()` also work in
//! constant expressions with `chrono` and `time`, respectively.
//!
//! ```
//! use rusty_ulid::Ulid;
//!
//! const MAX_TIMESTAMP: u64 = Ulid::MAX.timestamp();
//! const FIRST_AFTER_MIN: Ulid = Ulid::MIN.wrapping_increment();
//! assert_eq!(MAX_TIMESTAMP, (1_u64 << 48) - 1);
//! assert_eq!(FIRST_AFTER_MIN, Ulid::from(1));
//! ```
//!
//! ## Generating ULIDs
//!
//! With the default features (`std` and `rand`), `Ulid::generate()` reads the
//! system clock and draws 80 fresh random bits. Calls within one millisecond
//! have no guaranteed order. For an ordered sequence, start with
//! `Ulid::generate_monotonic_seed()` and pass the latest ULID to
//! `Ulid::next_strictly_monotonic()`. To keep the starting timestamp for an
//! entire batch, call [`Ulid::wrapping_increment`] on each successive ULID instead.
//!
//! ## Cargo features
//!
//! Set `default-features = false` for a heap-free `no_std` build. Parsing,
//! comparison, binary conversions, [`Ulid::timestamp`], [`Ulid::to_ascii`],
//! [`Ulid::wrapping_increment`] and [`core::fmt::Display`] work with `core` alone.
//!
//! | Feature | What it enables |
//! | --- | --- |
//! | `std` (default) | Includes `alloc` and enables the CLI. With `rand`, enables generation using `std::time::SystemTime` and the thread-local RNG. |
//! | `rand` (default) | Generation with a caller-supplied timestamp and RNG, even without `std` or `alloc`. |
//! | `alloc` | The inherent `Ulid::to_string()` and both `crockford::append_crockford_*` functions. |
//! | `serde` | Human-readable strings and binary bytes. The ULID implementation needs neither `std` nor `alloc`. |
//! | `jiff` | `Ulid::jiff_timestamp()` with Jiff 1.x, even without `std` or `alloc`. |
//! | `time` | `Ulid::offsetdatetime()`. Enables `std`. |
//! | `chrono` | `Ulid::datetime()`. Enables `std`. |
//! | `rocket` | Path and query parameters and form fields. Enables `std`. |
//! | `schemars` | A `JsonSchema` implementation for [`Ulid`]. Enables `std`. |
//!
//! On targets without pointer-sized atomic compare-and-swap, applications using
//! `jiff` must configure a suitable [portable-atomic fallback](https://docs.rs/portable-atomic/latest/portable_atomic/#optional-featurescfgs).
//!
//! ## Specification
//!
//! Below is the current specification of [ULID][ulidspec] as implemented in this crate.
//!
//!
//! ```text
//!  01AN4Z07BY      79KA1307SR9X4MV3
//!
//! |----------|    |----------------|
//!  Timestamp          Randomness
//!    48bits             80bits
//! ```
//!
//! ### Components
//!
//! #### Timestamp
//! - 48 bit integer
//! - UNIX-time in milliseconds
//! - Won't run out of space until `+10889-08-02T05:31:50.655Z`.
//!
//! #### Randomness
//! - 80 bits
//! - Cryptographically secure source of randomness, if possible
//!
//! ### Sorting
//!
//! The left-most character must be sorted first, and the right-most character
//! sorted last (lexical order). The default ASCII character set must be used.
//! Within the same millisecond, independent random ULIDs have no guaranteed creation order.
//!
//! ### Canonical String Representation
//!
//! ```text
//! ttttttttttrrrrrrrrrrrrrrrr
//!
//! where
//! t is Timestamp (10 characters)
//! r is Randomness (16 characters)
//! ```
//!
//! ### Encoding
//!
//! [Crockford's Base32][crockford] is used as shown.
//! This alphabet excludes the letters I, L, O, and U to avoid confusion and abuse.
//!
//! `0123456789ABCDEFGHJKMNPQRSTVWXYZ`
//!
//! ### Monotonicity
//!
//! When generating a ULID within the same millisecond, we can provide some
//! guarantees regarding sort order. Namely, if the same millisecond is detected,
//! the `random` component is incremented by 1 bit in the least significant bit position
//! (with carrying).
//!
//! If, in the extremely unlikely event that, you manage to generate more than 2<sup>80</sup>
//! ULIDs within the same millisecond, or cause the random component to overflow with less,
//! the generation will fail.
//!
//! #### Monotonicity in this crate
//!
//! `Ulid::next_strictly_monotonic()` returns `None` if the random part
//! overflows or the clock moves backwards. `Ulid::increment_or_generate()`
//! wraps the random part to zero on overflow and generates a smaller ULID
//! if the clock moves backwards.
//!
//! For a fixed timestamp, [`Ulid::wrapping_increment`] wraps the random part
//! to zero on overflow and [`Ulid::checked_increment`] returns `None`.
//! Neither method reads the clock.
//!
//! `Ulid::generate_monotonic_seed()` clears the highest random bit, leaving
//! 79 random bits and room for at least 2^79 increments before overflow.
//! Both clock-based methods use the same strategy on timestamp changes.
//!
//! ### Overflow Errors when Parsing Base32 Strings
//!
//! Technically, a 26-character Base32 encoded string can contain 130 bits of
//! information, whereas a ULID must only contain 128 bits. Therefore, the largest
//! valid ULID encoded in Base32 is `7ZZZZZZZZZZZZZZZZZZZZZZZZZ`, which corresponds to
//! an epoch time of `281474976710655` or `2 ^ 48 - 1`.
//!
//! Any attempt to decode or encode a ULID larger than this should be rejected by all
//! implementations, to prevent overflow bugs.
//!
//! ### Binary Layout and Byte Order
//!
//! The components are encoded as 16 octets. Each component is encoded with the
//! Most Significant Byte first (network byte order).
//!
//! ```text
//! 0                   1                   2                   3
//!  0 1 2 3 4 5 6 7 8 9 0 1 2 3 4 5 6 7 8 9 0 1 2 3 4 5 6 7 8 9 0 1
//! +-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+
//! |                      32_bit_uint_time_high                    |
//! +-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+
//! |     16_bit_uint_time_low      |       16_bit_uint_random      |
//! +-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+
//! |                       32_bit_uint_random                      |
//! +-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+
//! |                       32_bit_uint_random                      |
//! +-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+
//! ```
//!
//! [ulidspec]: https://github.com/ulid/spec
//! [crockford]: https://www.crockford.com/base32.html

#[cfg(feature = "alloc")]
extern crate alloc;
#[cfg(all(test, not(feature = "std")))]
extern crate std;

#[cfg(feature = "alloc")]
use alloc::string::String;
#[cfg(feature = "time")]
use time::OffsetDateTime;

#[cfg(feature = "chrono")]
use chrono::prelude::{DateTime, Utc};

use core::fmt;
use core::str::FromStr;

#[cfg(feature = "serde")]
use serde::{Deserialize, Deserializer, Serialize, Serializer, de};
#[cfg(feature = "rocket")]
mod rocket_;
#[cfg(feature = "schemars")]
mod schemars;

/// Contains functions for encoding and decoding of
/// [crockford Base32][crockford] strings.
///
/// [crockford]: https://www.crockford.com/base32.html
pub mod crockford;
pub use crate::crockford::DecodingError;

/// Returns the number of non-leap milliseconds since 1970-01-01T00:00:00Z
/// (aka "UNIX timestamp").
#[cfg(all(feature = "std", feature = "rand"))]
fn unix_epoch_ms() -> u64 {
    use std::time::{SystemTime, UNIX_EPOCH};

    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .expect("System time predates the Unix epoch")
        .as_millis()
        .try_into()
        .expect("System time exceeds u64 milliseconds since the Unix epoch")
}

/// Returns a new ULID string.
///
/// Requires the `std` and `rand` features (both enabled by default).
/// This function is a shortcut for `Ulid::generate().to_string()`.
///
/// # Example
/// ```
/// # use rusty_ulid::generate_ulid_string;
/// let ulid_string = generate_ulid_string();
///
/// // every ulid has exactly 26 characters
/// assert_eq!(ulid_string.len(), 26);
/// ```
#[cfg(all(feature = "std", feature = "rand"))]
#[must_use]
pub fn generate_ulid_string() -> String {
    Ulid::generate().to_string()
}

/// Returns new ULID bytes.
///
/// Requires the `std` and `rand` features (both enabled by default).
/// This function is a shortcut for `Ulid::generate().into()`.
///
/// # Example
/// ```
/// # use rusty_ulid::generate_ulid_bytes;
/// let ulid_bytes = generate_ulid_bytes();
///
/// // a binary ulid has exactly 16 bytes
/// assert_eq!(ulid_bytes.len(), 16);
/// ```
#[cfg(all(feature = "std", feature = "rand"))]
#[must_use]
pub fn generate_ulid_bytes() -> [u8; 16] {
    Ulid::generate().into()
}

#[derive(Debug, PartialOrd, Ord, PartialEq, Eq, Clone, Copy, Hash)]
/// The ULID data type.
pub struct Ulid {
    value: (u64, u64),
}

impl Ulid {
    /// The smallest ULID, with all 128 bits set to zero.
    pub const MIN: Self = Self { value: (0, 0) };

    /// The largest ULID, with all 128 bits set to one.
    pub const MAX: Self = Self {
        value: (u64::MAX, u64::MAX),
    };

    /// Parses a Crockford Base32 ULID, including in constant expressions.
    ///
    /// Like `input.parse::<Ulid>()`, this accepts both cases, treats `O` as
    /// `0` and treats `I` and `L` as `1`. No features are required.
    ///
    /// # Errors
    ///
    /// Returns [`DecodingError::InvalidLength`] unless the input is 26 bytes
    /// long. A valid first digit greater than 7 causes
    /// [`DecodingError::DataTypeOverflow`]. An unrecognized character produces
    /// [`DecodingError::InvalidChar`] with the original character.
    ///
    /// # Examples
    ///
    /// ```
    /// use rusty_ulid::Ulid;
    ///
    /// const ID: Ulid = match Ulid::parse("01CAT3X5Y5G9A62FH1FA6T9GVR") {
    ///     Ok(id) => id,
    ///     Err(_) => panic!("Invalid ULID literal"),
    /// };
    /// assert_eq!(ID.to_ascii(), *b"01CAT3X5Y5G9A62FH1FA6T9GVR");
    /// ```
    pub const fn parse(input: &str) -> Result<Self, DecodingError> {
        match crockford::parse_crockford_u64_tuple(input) {
            Ok(value) => Ok(Self { value }),
            Err(error) => Err(error),
        }
    }

    /// Creates a ULID from its unsigned 128-bit representation.
    ///
    /// The upper 48 bits hold the timestamp and the lower 80 bits hold the random part.
    ///
    /// ```
    /// use rusty_ulid::Ulid;
    ///
    /// const ID: Ulid = Ulid::from_u128((42_u128 << 80) | 7);
    /// assert_eq!(ID.timestamp(), 42);
    /// ```
    #[must_use]
    #[inline]
    pub const fn from_u128(value: u128) -> Self {
        Self {
            value: ((value >> 64) as u64, value as u64),
        }
    }

    /// Returns the unsigned 128-bit representation of this ULID.
    ///
    /// This is the inverse of [`Self::from_u128`].
    #[must_use]
    #[inline]
    pub const fn to_u128(self) -> u128 {
        ((self.value.0 as u128) << 64) | self.value.1 as u128
    }

    /// Creates a ULID from 16 bytes in network byte order (big-endian).
    ///
    /// For a slice of unknown length, use `Ulid::try_from(slice)`.
    ///
    /// ```
    /// use rusty_ulid::Ulid;
    ///
    /// const ID: Ulid = Ulid::from_bytes(*b"0123456789abcdef");
    /// const VALUE: u128 = ID.to_u128();
    /// assert_eq!(VALUE, 0x3031_3233_3435_3637_3839_6162_6364_6566);
    /// ```
    #[must_use]
    #[inline]
    pub const fn from_bytes(bytes: [u8; 16]) -> Self {
        // A 16-byte array always contains both 8-byte chunks.
        let high = u64::from_be_bytes(*bytes.first_chunk().unwrap());
        let low = u64::from_be_bytes(*bytes.last_chunk().unwrap());
        Self { value: (high, low) }
    }

    /// Returns the 16 bytes of this ULID in network byte order (big-endian).
    ///
    /// This is the inverse of [`Self::from_bytes`]. For the 26-byte text
    /// representation, use [`Self::to_ascii`].
    #[must_use]
    #[inline]
    pub const fn to_bytes(self) -> [u8; 16] {
        self.to_u128().to_be_bytes()
    }

    /// Generates a ULID using the system clock and 80 fresh random bits.
    ///
    /// Requires the `std` and `rand` features (both enabled by default).
    ///
    /// Calls within one millisecond have no guaranteed order. For a monotonic
    /// sequence, start with [`Self::generate_monotonic_seed`].
    ///
    /// # Examples
    ///
    /// ```
    /// use rusty_ulid::Ulid;
    ///
    /// let ulid = Ulid::generate();
    ///
    /// assert_ne!(0, ulid.timestamp());
    ///
    /// let ulid_string = ulid.to_string();
    /// // every ulid has exactly 26 characters
    /// assert_eq!(ulid_string.len(), 26);
    /// ```
    ///
    /// # Panics
    ///
    /// Panics if the system clock is before the Unix epoch or after
    /// `+10889-08-02T05:31:50.655Z`.
    #[cfg(all(feature = "std", feature = "rand"))]
    #[must_use]
    pub fn generate() -> Self {
        Self::from_timestamp_with_rng(unix_epoch_ms(), &mut rand::rng())
    }

    /// Generates a starting ULID for a monotonic sequence using 79 random bits.
    ///
    /// Requires the `std` and `rand` features (both enabled by default).
    ///
    /// The most significant bit of the random part is zero, so the sequence can
    /// advance by at least 2^79 increments at the same timestamp without overflow.
    ///
    /// [`Self::increment_or_generate`] and [`Self::next_strictly_monotonic`] reserve
    /// the same space whenever the timestamp changes.
    ///
    /// # Generating a sequence with a fixed timestamp
    ///
    /// If monotonic order matters more than the exact creation time of each ULID,
    /// call [`Self::wrapping_increment`] repeatedly, using each result as the next input.
    /// For example, every ULID in a batch can share the batch's start time,
    /// even if processing takes longer than a millisecond. This avoids further
    /// clock reads and random number generation.
    ///
    /// The sequence is strictly increasing until the random part overflows.
    /// The guaranteed 2^79 increments make overflow unlikely in practice.
    /// Use [`Self::checked_increment`] to detect overflow.
    /// There is no ordering guarantee between independently seeded sequences.
    ///
    /// ```
    /// use rusty_ulid::Ulid;
    ///
    /// let mut ulid = Ulid::generate_monotonic_seed();
    /// let start = ulid.timestamp();
    ///
    /// for _ in 0..1_000 {
    ///     let next = ulid.wrapping_increment();
    ///     assert!(next > ulid);
    ///     assert_eq!(next.timestamp(), start);
    ///     ulid = next;
    /// }
    /// ```
    ///
    /// # Panics
    ///
    /// Panics if the system clock is before the Unix epoch or after
    /// `+10889-08-02T05:31:50.655Z`.
    #[cfg(all(feature = "std", feature = "rand"))]
    #[must_use]
    #[inline]
    pub fn generate_monotonic_seed() -> Self {
        Self::generate().with_random_msb_cleared()
    }

    /// Returns this ULID with the most significant bit of its random part cleared.
    ///
    /// The timestamp and the other 79 bits are unchanged. Apply this to fresh
    /// starting values only. Clearing the bit after an increment can move the
    /// sequence backwards.
    ///
    /// # Examples
    ///
    /// ```
    /// use rusty_ulid::Ulid;
    ///
    /// let seed = Ulid::from(u128::MAX).with_random_msb_cleared();
    /// assert_eq!(u128::MAX - u128::from(seed), 1_u128 << 79);
    /// ```
    #[must_use]
    #[inline]
    pub const fn with_random_msb_cleared(mut self) -> Self {
        self.value.0 &= !0x8000;
        self
    }

    /// Increments `previous_ulid` if the system clock still reads the same
    /// millisecond, or generates a new ULID with the current timestamp.
    ///
    /// Requires the `std` and `rand` features (both enabled by default).
    ///
    /// When the timestamp changes, the new ULID has 79 random bits and a cleared
    /// most significant random bit, leaving room for at least 2^79 increments.
    /// At the same timestamp, increments use all 80 bits of the random part.
    ///
    /// The random part wraps to zero on overflow. If the timestamp moves
    /// backwards, the returned ULID is smaller than `previous_ulid`.
    ///
    /// # Examples
    ///
    /// ```
    /// use rusty_ulid::Ulid;
    ///
    /// let previous_ulid = Ulid::from(0);
    /// let ulid = Ulid::increment_or_generate(previous_ulid);
    ///
    /// assert_ne!(0, ulid.timestamp());
    /// ```
    ///
    /// # Panics
    ///
    /// Panics if the system clock is before the Unix epoch or after
    /// `+10889-08-02T05:31:50.655Z`.
    #[cfg(all(feature = "std", feature = "rand"))]
    #[must_use]
    pub fn increment_or_generate(previous_ulid: Self) -> Self {
        Self::increment_or_generate_from_timestamp_with_rng(
            previous_ulid,
            unix_epoch_ms(),
            &mut rand::rng(),
        )
    }

    /// Creates the next strictly monotonic ULID for the given `previous_ulid`.
    ///
    /// Requires the `std` and `rand` features (both enabled by default).
    ///
    /// When the timestamp changes, the new ULID has 79 random bits and a cleared
    /// most significant random bit, leaving room for at least 2^79 increments.
    /// At the same timestamp, increments use all 80 bits of the random part.
    ///
    /// Returns `None` if the random part overflows or the timestamp moves backwards.
    ///
    /// # Examples
    ///
    /// ```
    /// use rusty_ulid::Ulid;
    ///
    /// let previous_ulid = Ulid::from(0);
    /// let ulid = Ulid::next_strictly_monotonic(previous_ulid);
    ///
    /// if let Some(ulid) = ulid {
    ///     assert_ne!(0, ulid.timestamp());
    /// }
    /// ```
    ///
    /// # Panics
    ///
    /// Panics if the system clock is before the Unix epoch or after
    /// `+10889-08-02T05:31:50.655Z`.
    #[cfg(all(feature = "std", feature = "rand"))]
    #[must_use]
    pub fn next_strictly_monotonic(previous_ulid: Self) -> Option<Self> {
        Self::next_strictly_monotonic_from_timestamp_with_rng(
            previous_ulid,
            unix_epoch_ms(),
            &mut rand::rng(),
        )
    }

    /// Creates a new ULID with the given `timestamp` obtaining randomness from
    /// `rng`.
    ///
    /// Requires the `rand` feature. Works without `std` or `alloc`.
    ///
    /// # Examples
    ///
    /// ```
    /// use rand::{SeedableRng, rngs::SmallRng};
    /// use rusty_ulid::Ulid;
    ///
    /// let mut rng = SmallRng::seed_from_u64(42);
    ///
    /// let ulid = Ulid::from_timestamp_with_rng(0, &mut rng);
    ///
    /// let timestamp = ulid.timestamp();
    ///
    /// assert_eq!(timestamp, 0);
    /// ```
    ///
    /// # Panics
    ///
    /// Panics if `timestamp` is larger than `0xFFFF_FFFF_FFFF`.
    #[cfg(feature = "rand")]
    pub fn from_timestamp_with_rng<R>(timestamp: u64, rng: &mut R) -> Self
    where
        R: rand::Rng,
    {
        use rand::RngExt;
        if (timestamp & 0xFFFF_0000_0000_0000) != 0 {
            panic!("ULID does not support timestamps after +10889-08-02T05:31:50.655Z");
        }

        let high = (timestamp << 16) | u64::from(rng.random::<u16>());
        let low = rng.random::<u64>();
        let value = (high, low);

        Self { value }
    }

    /// Increments `previous_ulid` if its timestamp matches `timestamp`, or
    /// generates a new ULID with `timestamp` and randomness from `rng`.
    ///
    /// Requires the `rand` feature. Works without `std` or `alloc`.
    ///
    /// When the timestamp changes, the new ULID has 79 random bits and a cleared
    /// most significant random bit, leaving room for at least 2^79 increments.
    /// At the same timestamp, increments use all 80 bits of the random part.
    ///
    /// The random part wraps to zero on overflow. If the timestamp moves
    /// backwards, the returned ULID is smaller than `previous_ulid`.
    ///
    /// # Examples
    ///
    /// ```
    /// use rand::{SeedableRng, rngs::SmallRng};
    /// use rusty_ulid::Ulid;
    ///
    /// let mut rng = SmallRng::seed_from_u64(42);
    ///
    /// let previous_ulid = Ulid::from(0);
    /// let ulid = Ulid::increment_or_generate_from_timestamp_with_rng(previous_ulid, 0, &mut rng);
    ///
    /// assert_eq!(ulid, Ulid::from(1));
    /// ```
    ///
    /// ```
    /// use rand::{SeedableRng, rngs::SmallRng};
    /// use rusty_ulid::Ulid;
    ///
    /// let mut rng = SmallRng::seed_from_u64(42);
    ///
    /// let previous_ulid = Ulid::from(0x0000_0000_0000_FFFF_FFFF_FFFF_FFFF_FFFE);
    /// let ulid = Ulid::increment_or_generate_from_timestamp_with_rng(previous_ulid, 0, &mut rng);
    ///
    /// assert_eq!(ulid, Ulid::from(0x0000_0000_0000_FFFF_FFFF_FFFF_FFFF_FFFF));
    /// ```
    ///
    /// ```
    /// use rand::{SeedableRng, rngs::SmallRng};
    /// use rusty_ulid::Ulid;
    ///
    /// let mut rng = SmallRng::seed_from_u64(42);
    ///
    /// let previous_ulid = Ulid::from(0x0000_0000_0000_FFFF_FFFF_FFFF_FFFF_FFFF);
    /// let ulid = Ulid::increment_or_generate_from_timestamp_with_rng(previous_ulid, 0, &mut rng);
    ///
    /// // overflow results in zero random part
    /// assert_eq!(ulid, Ulid::from(0));
    /// ```
    ///
    /// # Panics
    ///
    /// Panics if `timestamp` is larger than `0xFFFF_FFFF_FFFF`.
    #[cfg(feature = "rand")]
    pub fn increment_or_generate_from_timestamp_with_rng<R>(
        previous_ulid: Self,
        timestamp: u64,
        rng: &mut R,
    ) -> Self
    where
        R: rand::Rng,
    {
        Self::increment_or_generate_inner(
            Some(previous_ulid),
            timestamp,
            rng,
            Self::with_random_msb_cleared,
        )
    }

    /// Increments a previous ULID with the same timestamp, or generates a new
    /// ULID using `rng` and applies the optional postprocessor.
    ///
    /// Requires the `rand` feature. Works without `std` or `alloc`.
    ///
    /// At the same timestamp, this increments the previous ULID without calling
    /// the postprocessor. The random part wraps to zero on overflow.
    /// With no previous ULID or a different timestamp, this draws 80 random
    /// bits and applies the optional postprocessor. An earlier timestamp yields
    /// a smaller ULID unless the postprocessor changes the timestamp.
    ///
    /// # Examples
    ///
    /// ```
    /// use rand::{SeedableRng, rngs::SmallRng};
    /// use rusty_ulid::Ulid;
    ///
    /// let mut rng = SmallRng::seed_from_u64(42);
    ///
    /// let previous_ulid = Ulid::from(0);
    /// let ulid = Ulid::increment_or_generate_from_timestamp_with_rng_and_postprocessor(
    ///     Some(previous_ulid),
    ///     0,
    ///     &mut rng,
    ///     None,
    /// );
    ///
    /// assert_eq!(ulid, Ulid::from(1));
    /// ```
    ///
    /// ```
    /// use rand::{SeedableRng, rngs::SmallRng};
    /// use rusty_ulid::Ulid;
    ///
    /// let mut rng = SmallRng::seed_from_u64(42);
    ///
    /// let previous_ulid = Ulid::from(0x0000_0000_0000_FFFF_FFFF_FFFF_FFFF_FFFE);
    /// let ulid = Ulid::increment_or_generate_from_timestamp_with_rng_and_postprocessor(
    ///     Some(previous_ulid),
    ///     0,
    ///     &mut rng,
    ///     None,
    /// );
    ///
    /// assert_eq!(ulid, Ulid::from(0x0000_0000_0000_FFFF_FFFF_FFFF_FFFF_FFFF));
    /// ```
    ///
    /// ```
    /// use rand::{SeedableRng, rngs::SmallRng};
    /// use rusty_ulid::Ulid;
    ///
    /// let mut rng = SmallRng::seed_from_u64(42);
    ///
    /// let previous_ulid = Ulid::from(0x0000_0000_0000_FFFF_FFFF_FFFF_FFFF_FFFF);
    /// let ulid = Ulid::increment_or_generate_from_timestamp_with_rng_and_postprocessor(
    ///     Some(previous_ulid),
    ///     0,
    ///     &mut rng,
    ///     None,
    /// );
    ///
    /// // overflow results in zero random part
    /// assert_eq!(ulid, Ulid::from(0));
    /// ```
    ///
    /// ```
    /// use rand::{SeedableRng, rngs::SmallRng};
    /// use rusty_ulid::Ulid;
    ///
    /// let mut rng = SmallRng::seed_from_u64(42);
    ///
    /// fn postprocessor_fn(ulid: Ulid) -> Ulid {
    ///     // zero out lowest 32 bits
    ///     Ulid::from(u128::from(ulid) & 0xFFFF_FFFF_FFFF_FFFF_FFFF_FFFF_0000_0000)
    /// }
    ///
    /// let previous_ulid = Ulid::from(0);
    /// let ulid = Ulid::increment_or_generate_from_timestamp_with_rng_and_postprocessor(
    ///     Some(previous_ulid),
    ///     1,
    ///     &mut rng,
    ///     Some(&postprocessor_fn),
    /// );
    ///
    /// assert_eq!(0, u128::from(ulid) & 0xFFFF_FFFF);
    ///
    /// let ulid = Ulid::increment_or_generate_from_timestamp_with_rng_and_postprocessor(
    ///     None,
    ///     1,
    ///     &mut rng,
    ///     Some(&postprocessor_fn),
    /// );
    ///
    /// assert_eq!(0, u128::from(ulid) & 0xFFFF_FFFF);
    /// assert_ne!(0, u128::from(ulid));
    /// ```
    ///
    /// # Panics
    ///
    /// Panics if `timestamp` is larger than `0xFFFF_FFFF_FFFF`.
    #[cfg(feature = "rand")]
    pub fn increment_or_generate_from_timestamp_with_rng_and_postprocessor<R>(
        previous_ulid: Option<Self>,
        timestamp: u64,
        rng: &mut R,
        postprocessor: Option<&dyn Fn(Self) -> Self>,
    ) -> Self
    where
        R: rand::Rng,
    {
        Self::increment_or_generate_inner(previous_ulid, timestamp, rng, |ulid| {
            postprocessor.map_or(ulid, |process| process(ulid))
        })
    }

    // Keep the default postprocessor statically dispatched even when callers
    // also use the public API with dynamic callbacks for the same RNG type.
    #[cfg(feature = "rand")]
    #[inline]
    fn increment_or_generate_inner<R: rand::Rng>(
        previous_ulid: Option<Self>,
        timestamp: u64,
        rng: &mut R,
        postprocessor: impl FnOnce(Self) -> Self,
    ) -> Self {
        if let Some(previous_ulid) = previous_ulid
            && previous_ulid.timestamp() == timestamp
        {
            return previous_ulid.wrapping_increment();
        }

        postprocessor(Self::from_timestamp_with_rng(timestamp, rng))
    }

    /// Creates the next strictly monotonic ULID with the given `previous_ulid`, `timestamp`
    /// obtaining randomness from `rng`.
    ///
    /// Requires the `rand` feature. Works without `std` or `alloc`.
    ///
    /// When the timestamp changes, the new ULID has 79 random bits and a cleared
    /// most significant random bit, leaving room for at least 2^79 increments.
    /// At the same timestamp, increments use all 80 bits of the random part.
    ///
    /// Returns `None` if the random part overflows or the timestamp moves backwards.
    ///
    /// # Examples
    ///
    /// ```
    /// use rand::{SeedableRng, rngs::SmallRng};
    /// use rusty_ulid::Ulid;
    ///
    /// let mut rng = SmallRng::seed_from_u64(42);
    ///
    /// let previous_ulid = Ulid::from(0);
    /// let ulid = Ulid::next_strictly_monotonic_from_timestamp_with_rng(previous_ulid, 0, &mut rng);
    ///
    /// assert_eq!(ulid, Some(Ulid::from(1)));
    /// ```
    ///
    /// ```
    /// use rand::{SeedableRng, rngs::SmallRng};
    /// use rusty_ulid::Ulid;
    ///
    /// let mut rng = SmallRng::seed_from_u64(42);
    ///
    /// let previous_ulid = Ulid::from(0x0000_0000_0000_FFFF_FFFF_FFFF_FFFF_FFFE);
    /// let ulid = Ulid::next_strictly_monotonic_from_timestamp_with_rng(previous_ulid, 0, &mut rng);
    ///
    /// assert_eq!(ulid, Some(Ulid::from(0x0000_0000_0000_FFFF_FFFF_FFFF_FFFF_FFFF)));
    /// ```
    ///
    /// ```
    /// use rand::{SeedableRng, rngs::SmallRng};
    /// use rusty_ulid::Ulid;
    ///
    /// let mut rng = SmallRng::seed_from_u64(42);
    ///
    /// let previous_ulid = Ulid::from(0x0000_0000_0000_FFFF_FFFF_FFFF_FFFF_FFFF);
    /// let ulid = Ulid::next_strictly_monotonic_from_timestamp_with_rng(previous_ulid, 0, &mut rng);
    ///
    /// // overflow results in None
    /// assert_eq!(ulid, None);
    /// ```
    ///
    /// # Panics
    ///
    /// Panics if `timestamp` is larger than `0xFFFF_FFFF_FFFF`.
    #[cfg(feature = "rand")]
    pub fn next_strictly_monotonic_from_timestamp_with_rng<R>(
        previous_ulid: Self,
        timestamp: u64,
        rng: &mut R,
    ) -> Option<Self>
    where
        R: rand::Rng,
    {
        let result =
            Self::increment_or_generate_from_timestamp_with_rng(previous_ulid, timestamp, rng);

        if previous_ulid < result {
            Some(result)
        } else {
            None
        }
    }

    /// Creates the next strictly monotonic ULID with the given `previous_ulid`, `timestamp`
    /// obtaining randomness from `rng`.
    ///
    /// Requires the `rand` feature. Works without `std` or `alloc`.
    ///
    /// Uses [`Self::increment_or_generate_from_timestamp_with_rng_and_postprocessor`]
    /// to generate the candidate. With no previous ULID, returns `Some(candidate)`.
    /// Otherwise, returns `None` whenever the candidate after any postprocessing
    /// is less than or equal to the previous ULID. This includes overflow and,
    /// if the postprocessor preserves the timestamp, a backwards clock adjustment.
    ///
    /// # Examples
    ///
    /// ```
    /// use rand::{SeedableRng, rngs::SmallRng};
    /// use rusty_ulid::Ulid;
    ///
    /// let mut rng = SmallRng::seed_from_u64(42);
    ///
    /// let previous_ulid = Ulid::from(0);
    /// let ulid = Ulid::next_strictly_monotonic_from_timestamp_with_rng_and_postprocessor(
    ///     Some(previous_ulid),
    ///     0,
    ///     &mut rng,
    ///     None,
    /// );
    ///
    /// assert_eq!(ulid, Some(Ulid::from(1)));
    /// ```
    ///
    /// ```
    /// use rand::{SeedableRng, rngs::SmallRng};
    /// use rusty_ulid::Ulid;
    ///
    /// let mut rng = SmallRng::seed_from_u64(42);
    ///
    /// let previous_ulid = Ulid::from(0x0000_0000_0000_FFFF_FFFF_FFFF_FFFF_FFFE);
    /// let ulid = Ulid::next_strictly_monotonic_from_timestamp_with_rng_and_postprocessor(
    ///     Some(previous_ulid),
    ///     0,
    ///     &mut rng,
    ///     None,
    /// );
    ///
    /// assert_eq!(
    ///     ulid,
    ///     Some(Ulid::from(0x0000_0000_0000_FFFF_FFFF_FFFF_FFFF_FFFF))
    /// );
    /// ```
    ///
    /// ```
    /// use rand::{SeedableRng, rngs::SmallRng};
    /// use rusty_ulid::Ulid;
    ///
    /// let mut rng = SmallRng::seed_from_u64(42);
    ///
    /// let previous_ulid = Ulid::from(0x0000_0000_0000_FFFF_FFFF_FFFF_FFFF_FFFF);
    /// let ulid = Ulid::next_strictly_monotonic_from_timestamp_with_rng_and_postprocessor(
    ///     Some(previous_ulid),
    ///     0,
    ///     &mut rng,
    ///     None,
    /// );
    ///
    /// // overflow results in None
    /// assert_eq!(ulid, None);
    /// ```
    ///
    /// ```
    /// use rand::{SeedableRng, rngs::SmallRng};
    /// use rusty_ulid::Ulid;
    ///
    /// let mut rng = SmallRng::seed_from_u64(42);
    ///
    /// fn postprocessor_fn(ulid: Ulid) -> Ulid {
    ///     // zero out lowest 32 bits
    ///     Ulid::from(u128::from(ulid) & 0xFFFF_FFFF_FFFF_FFFF_FFFF_FFFF_0000_0000)
    /// }
    ///
    /// let previous_ulid = Ulid::from(0);
    /// let ulid = Ulid::next_strictly_monotonic_from_timestamp_with_rng_and_postprocessor(
    ///     Some(previous_ulid),
    ///     1,
    ///     &mut rng,
    ///     Some(&postprocessor_fn),
    /// );
    /// let ulid = ulid.unwrap();
    ///
    /// assert_eq!(0, u128::from(ulid) & 0xFFFF_FFFF);
    ///
    /// let ulid = Ulid::next_strictly_monotonic_from_timestamp_with_rng_and_postprocessor(
    ///     None,
    ///     1,
    ///     &mut rng,
    ///     Some(&postprocessor_fn),
    /// );
    /// let ulid = ulid.unwrap();
    ///
    /// assert_eq!(0, u128::from(ulid) & 0xFFFF_FFFF);
    /// assert_ne!(0, u128::from(ulid));
    /// ```
    ///
    /// # Panics
    ///
    /// Panics if `timestamp` is larger than `0xFFFF_FFFF_FFFF`.
    #[cfg(feature = "rand")]
    pub fn next_strictly_monotonic_from_timestamp_with_rng_and_postprocessor<R>(
        previous_ulid: Option<Self>,
        timestamp: u64,
        rng: &mut R,
        postprocessor: Option<&dyn Fn(Self) -> Self>,
    ) -> Option<Self>
    where
        R: rand::Rng,
    {
        let result = Self::increment_or_generate_from_timestamp_with_rng_and_postprocessor(
            previous_ulid,
            timestamp,
            rng,
            postprocessor,
        );

        previous_ulid.map_or(Some(result), |previous_ulid| {
            if previous_ulid < result {
                Some(result)
            } else {
                None
            }
        })
    }

    /// Returns the timestamp of this ULID as number
    /// of non-leap milliseconds since January 1, 1970 0:00:00 UTC (aka "UNIX timestamp").
    ///
    /// # Examples
    ///
    /// ```
    /// use rusty_ulid::Ulid;
    /// use core::str::FromStr;
    ///
    /// let ulid = Ulid::from_str("01CAH7NXGRDJNE9B1NY7PQGYV7")?;
    /// let timestamp = ulid.timestamp();
    ///
    /// assert_eq!(timestamp, 1523144390168);
    /// # Ok::<(), rusty_ulid::DecodingError>(())
    /// ```
    #[must_use]
    pub const fn timestamp(&self) -> u64 {
        self.value.0 >> 16
    }

    /// Returns the timestamp of this ULID as a `DateTime<Utc>`.
    ///
    /// Requires the `chrono` feature.
    ///
    /// # Examples
    ///
    /// ```
    /// use rusty_ulid::Ulid;
    /// use core::str::FromStr;
    ///
    /// let ulid = Ulid::from_str("01CAH7NXGRDJNE9B1NY7PQGYV7")?;
    /// let datetime = ulid.datetime();
    ///
    /// assert_eq!(datetime.to_string(), "2018-04-07 23:39:50.168 UTC");
    /// # Ok::<(), rusty_ulid::DecodingError>(())
    /// ```
    #[cfg(feature = "chrono")]
    #[must_use]
    pub const fn datetime(&self) -> DateTime<Utc> {
        DateTime::from_timestamp_millis(self.timestamp() as i64)
            .expect("Incorrect timestamp_millis")
    }

    /// Converts this ULID's Unix timestamp to a [`time::OffsetDateTime`].
    ///
    /// Requires the `time` feature.
    ///
    /// # Errors
    ///
    /// Returns [`time::error::ComponentRange`] if the timestamp exceeds the range
    /// supported by `time`. Without its `large-dates` feature, `time` supports
    /// years up to 9999, while ULIDs can represent dates in the year 10889.
    ///
    /// # Examples
    ///
    /// ```
    /// use rusty_ulid::Ulid;
    /// use core::str::FromStr;
    ///
    /// let ulid = Ulid::from_str("01CAH7NXGRDJNE9B1NY7PQGYV7")?;
    /// let datetime = ulid.offsetdatetime()?;
    ///
    /// assert_eq!(datetime.to_string(), "2018-04-07 23:39:50.168 +00:00:00");
    /// # Ok::<(), Box<dyn std::error::Error>>(())
    /// ```
    #[cfg(feature = "time")]
    pub const fn offsetdatetime(&self) -> Result<OffsetDateTime, time::error::ComponentRange> {
        OffsetDateTime::from_unix_timestamp_nanos(self.timestamp() as i128 * 1_000_000)
    }

    /// Converts this ULID's Unix timestamp to a [`jiff::Timestamp`].
    ///
    /// Requires the `jiff` feature and works without `std` or `alloc`.
    ///
    /// # Errors
    ///
    /// Returns [`jiff::Error`] if the timestamp exceeds [`jiff::Timestamp::MAX`].
    /// ULIDs can represent dates beyond Jiff's upper limit in the year 9999.
    ///
    /// # Examples
    ///
    /// ```
    /// use rusty_ulid::Ulid;
    ///
    /// let ulid: Ulid = "01CAH7NXGRDJNE9B1NY7PQGYV7".parse().unwrap();
    /// let timestamp = ulid.jiff_timestamp()?;
    /// assert_eq!(timestamp.as_millisecond(), 1_523_144_390_168);
    /// # Ok::<(), jiff::Error>(())
    /// ```
    #[cfg(feature = "jiff")]
    pub fn jiff_timestamp(&self) -> Result<jiff::Timestamp, jiff::Error> {
        jiff::Timestamp::from_millisecond(self.timestamp() as i64)
    }

    /// Returns a new ULID with the random part incremented by one.
    ///
    /// This keeps the timestamp fixed without reading the clock or generating
    /// random numbers, which is useful when a batch shares a single start time.
    /// The sequence increases strictly until the random part wraps to zero.
    /// Use [`Self::checked_increment`] to return `None` on overflow.
    /// There is no ordering guarantee between independently seeded sequences.
    ///
    /// Applying [`Self::with_random_msb_cleared`] to the starting ULID guarantees
    /// at least 2^79 increments without overflow.
    #[cfg_attr(
        all(feature = "std", feature = "rand"),
        doc = "See [`Self::generate_monotonic_seed`] for a batch example."
    )]
    ///
    /// # Examples
    ///
    /// ```
    /// use rusty_ulid::Ulid;
    ///
    /// let ulid = Ulid::from(0);
    /// let incremented = ulid.wrapping_increment();
    ///
    /// assert_eq!(incremented, Ulid::from(1));
    /// ```
    ///
    /// ```
    /// use rusty_ulid::Ulid;
    ///
    /// let ulid = Ulid::from(0x0000_0000_0000_FFFF_FFFF_FFFF_FFFF_FFFE);
    /// let incremented = ulid.wrapping_increment();
    ///
    /// assert_eq!(incremented, Ulid::from(0x0000_0000_0000_FFFF_FFFF_FFFF_FFFF_FFFF));
    /// ```
    ///
    /// ```
    /// use rusty_ulid::Ulid;
    ///
    /// let ulid = Ulid::from(0x0000_0000_0000_FFFF_FFFF_FFFF_FFFF_FFFF);
    /// let incremented = ulid.wrapping_increment();
    ///
    /// assert_eq!(incremented, Ulid::from(0));
    /// ```
    #[must_use]
    #[inline]
    pub const fn wrapping_increment(self) -> Self {
        let (high, low) = self.value;
        let (low, carry) = low.overflowing_add(1);
        let random_high = (high as u16).wrapping_add(carry as u16);
        let high = (high & !0xFFFF) | random_high as u64;

        Self { value: (high, low) }
    }

    /// Increments the 80-bit random part while keeping the timestamp fixed.
    ///
    /// Returns `None` if all 80 random bits are set, even if the timestamp
    /// could advance. [`Self::wrapping_increment`] wraps the random part to zero instead.
    ///
    /// ```
    /// use rusty_ulid::Ulid;
    ///
    /// assert_eq!(Ulid::MIN.checked_increment(), Some(Ulid::from(1)));
    /// let last_at_epoch = Ulid::from((1_u128 << 80) - 1);
    /// assert_eq!(last_at_epoch.checked_increment(), None);
    /// assert_eq!(Ulid::MAX.checked_increment(), None);
    /// ```
    #[inline]
    pub const fn checked_increment(self) -> Option<Self> {
        let (high, low) = self.value;
        if low == u64::MAX && high as u16 == u16::MAX {
            None
        } else {
            Some(self.wrapping_increment())
        }
    }

    /// Returns the 26 ASCII bytes of the canonical ULID without allocating.
    ///
    /// ```
    /// use rusty_ulid::Ulid;
    ///
    /// let ulid = Ulid::from(u128::MAX);
    /// assert_eq!(ulid.to_ascii(), *b"7ZZZZZZZZZZZZZZZZZZZZZZZZZ");
    /// ```
    #[must_use]
    pub const fn to_ascii(&self) -> [u8; 26] {
        crockford::encode_crockford_u64_tuple(self.value)
    }

    /// Returns the string representation of this ULID.
    ///
    /// Requires the `alloc` feature.
    ///
    /// # Examples
    ///
    /// ```
    /// use rusty_ulid::Ulid;
    ///
    /// let ulid = Ulid::from(0);
    ///
    /// assert_eq!(ulid.to_string(), "00000000000000000000000000");
    /// ```
    ///
    /// ```
    /// use rusty_ulid::Ulid;
    ///
    /// let ulid = Ulid::from(0xFFFF_FFFF_FFFF_FFFF_FFFF_FFFF_FFFF_FFFF);
    ///
    /// assert_eq!(ulid.to_string(), "7ZZZZZZZZZZZZZZZZZZZZZZZZZ");
    /// ```
    #[cfg(feature = "alloc")]
    // The inherent method avoids the measured formatting overhead of ToString via Display.
    #[allow(clippy::inherent_to_string_shadow_display)]
    #[must_use]
    pub fn to_string(&self) -> String {
        String::from(crockford::as_str(&self.to_ascii()))
    }
}

impl fmt::Display for Ulid {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> Result<(), fmt::Error> {
        f.write_str(crockford::as_str(&self.to_ascii()))
    }
}

impl FromStr for Ulid {
    type Err = DecodingError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Self::parse(s)
    }
}

impl From<[u8; 16]> for Ulid {
    /// # Examples
    ///
    /// ```
    /// use rusty_ulid::Ulid;
    ///
    /// let bytes: [u8; 16] = [
    ///     0x11, 0x22, 0x33, 0x44, 0x55, 0x66, 0x77, 0x88,
    ///     0x99, 0xAA, 0xBB, 0xCC, 0xDD, 0xEE, 0xF0, 0x0F,
    /// ];
    ///
    /// let ulid = Ulid::from(bytes);
    ///
    /// let expected_ulid = Ulid::from(0x1122_3344_5566_7788_99AA_BBCC_DDEE_F00F);
    ///
    /// assert_eq!(ulid, expected_ulid);
    /// ```
    ///
    /// ```
    /// use rusty_ulid::Ulid;
    ///
    /// let bytes: [u8; 16] = [
    ///     0x11, 0x22, 0x33, 0x44, 0x55, 0x66, 0x77, 0x88,
    ///     0x99, 0xAA, 0xBB, 0xCC, 0xDD, 0xEE, 0xF0, 0x0F,
    /// ];
    ///
    /// let ulid : Ulid = bytes.into();
    ///
    /// let expected_ulid = Ulid::from(0x1122_3344_5566_7788_99AA_BBCC_DDEE_F00F);
    ///
    /// assert_eq!(ulid, expected_ulid);
    /// ```
    #[inline]
    fn from(bytes: [u8; 16]) -> Self {
        Self::from_bytes(bytes)
    }
}

impl From<Ulid> for [u8; 16] {
    /// # Examples
    ///
    /// ```
    /// use rusty_ulid::Ulid;
    ///
    /// let ulid = Ulid::from(0x1122_3344_5566_7788_99AA_BBCC_DDEE_F00F);
    ///
    /// let bytes = <[u8; 16]>::from(ulid);
    ///
    /// let expected_bytes: [u8; 16] = [
    ///     0x11, 0x22, 0x33, 0x44, 0x55, 0x66, 0x77, 0x88,
    ///     0x99, 0xAA, 0xBB, 0xCC, 0xDD, 0xEE, 0xF0, 0x0F,
    /// ];
    ///
    /// assert_eq!(bytes, expected_bytes);
    /// ```
    ///
    /// ```
    /// use rusty_ulid::Ulid;
    ///
    /// let ulid = Ulid::from(0x1122_3344_5566_7788_99AA_BBCC_DDEE_F00F);
    ///
    /// let bytes: [u8; 16] = ulid.into();
    ///
    /// let expected_bytes: [u8; 16] = [
    ///     0x11, 0x22, 0x33, 0x44, 0x55, 0x66, 0x77, 0x88,
    ///     0x99, 0xAA, 0xBB, 0xCC, 0xDD, 0xEE, 0xF0, 0x0F,
    /// ];
    ///
    /// assert_eq!(bytes, expected_bytes);
    /// ```
    #[inline]
    fn from(ulid: Ulid) -> Self {
        ulid.to_bytes()
    }
}

impl From<(u64, u64)> for Ulid {
    /// # Examples
    ///
    /// ```
    /// use rusty_ulid::Ulid;
    ///
    /// let tuple = (0x1122_3344_5566_7788, 0x99AA_BBCC_DDEE_F00F);
    ///
    /// let ulid = Ulid::from(tuple);
    ///
    /// let expected_ulid = Ulid::from(0x1122_3344_5566_7788_99AA_BBCC_DDEE_F00F);
    ///
    /// assert_eq!(ulid, expected_ulid);
    /// ```
    ///
    /// ```
    /// use rusty_ulid::Ulid;
    ///
    /// let tuple = (0x1122_3344_5566_7788, 0x99AA_BBCC_DDEE_F00F);
    ///
    /// let ulid : Ulid = tuple.into();
    ///
    /// let expected_ulid = Ulid::from(0x1122_3344_5566_7788_99AA_BBCC_DDEE_F00F);
    ///
    /// assert_eq!(ulid, expected_ulid);
    /// ```
    fn from(value: (u64, u64)) -> Self {
        Self { value }
    }
}

impl From<Ulid> for (u64, u64) {
    /// # Examples
    ///
    /// ```
    /// use rusty_ulid::Ulid;
    ///
    /// let ulid = Ulid::from(0x1122_3344_5566_7788_99AA_BBCC_DDEE_F00F);
    ///
    /// let tuple = <(u64, u64)>::from(ulid);
    ///
    /// let expected_tuple = (0x1122_3344_5566_7788, 0x99AA_BBCC_DDEE_F00F);
    ///
    /// assert_eq!(tuple, expected_tuple);
    /// ```
    ///
    /// ```
    /// use rusty_ulid::Ulid;
    ///
    /// let ulid = Ulid::from(0x1122_3344_5566_7788_99AA_BBCC_DDEE_F00F);
    ///
    /// let tuple : (u64, u64) = ulid.into();
    ///
    /// let expected_tuple = (0x1122_3344_5566_7788, 0x99AA_BBCC_DDEE_F00F);
    ///
    /// assert_eq!(tuple, expected_tuple);
    /// ```
    fn from(ulid: Ulid) -> Self {
        ulid.value
    }
}

impl From<u128> for Ulid {
    /// # Examples
    ///
    /// ```
    /// use rusty_ulid::Ulid;
    ///
    /// let value = 0x1122_3344_5566_7788_99AA_BBCC_DDEE_F00F;
    ///
    /// let ulid = Ulid::from(value);
    ///
    /// let expected_ulid = Ulid::from((0x1122_3344_5566_7788, 0x99AA_BBCC_DDEE_F00F));
    ///
    /// assert_eq!(ulid, expected_ulid);
    /// ```
    ///
    /// ```
    /// use rusty_ulid::Ulid;
    ///
    /// let value = 0x1122_3344_5566_7788_99AA_BBCC_DDEE_F00F;
    ///
    /// let ulid : Ulid = value.into();
    ///
    /// let expected_ulid = Ulid::from((0x1122_3344_5566_7788, 0x99AA_BBCC_DDEE_F00F));
    ///
    /// assert_eq!(ulid, expected_ulid);
    /// ```
    #[inline]
    fn from(value: u128) -> Self {
        Self::from_u128(value)
    }
}

impl From<Ulid> for u128 {
    /// # Examples
    ///
    /// ```
    /// use rusty_ulid::Ulid;
    ///
    /// let ulid = Ulid::from((0x1122_3344_5566_7788, 0x99AA_BBCC_DDEE_F00F));
    ///
    /// let value = <u128>::from(ulid);
    ///
    /// let expected_value = 0x1122_3344_5566_7788_99AA_BBCC_DDEE_F00F;
    ///
    /// assert_eq!(value, expected_value);
    /// ```
    ///
    /// ```
    /// use rusty_ulid::Ulid;
    ///
    /// let ulid = Ulid::from((0x1122_3344_5566_7788, 0x99AA_BBCC_DDEE_F00F));
    ///
    /// let value : u128 = ulid.into();
    ///
    /// let expected_value = 0x1122_3344_5566_7788_99AA_BBCC_DDEE_F00F;
    ///
    /// assert_eq!(value, expected_value);
    /// ```
    #[inline]
    fn from(ulid: Ulid) -> Self {
        ulid.to_u128()
    }
}

impl TryFrom<&[u8]> for Ulid {
    type Error = DecodingError;

    /// Returns a ULID for the given slice of bytes or `DecodingError::InvalidLength`
    /// if the slice does not contain exactly 16 bytes.
    ///
    /// # Examples
    ///
    /// ```
    /// use rusty_ulid::Ulid;
    ///
    /// let bytes: [u8; 18] = [
    ///     0x00,
    ///     0x11, 0x22, 0x33, 0x44, 0x55, 0x66, 0x77, 0x88,
    ///     0x99, 0xAA, 0xBB, 0xCC, 0xDD, 0xEE, 0xF0, 0x0F,
    ///     0x00,
    /// ];
    ///
    /// let ulid : Ulid = Ulid::try_from(&bytes[1..17])?;
    ///
    /// let expected_ulid = Ulid::from(0x1122_3344_5566_7788_99AA_BBCC_DDEE_F00F);
    ///
    /// assert_eq!(ulid, expected_ulid);
    ///
    /// let ulid : Ulid = (&bytes[1..17]).try_into()?;
    ///
    /// let expected_ulid = Ulid::from(0x1122_3344_5566_7788_99AA_BBCC_DDEE_F00F);
    ///
    /// assert_eq!(ulid, expected_ulid);
    /// # Ok::<(), rusty_ulid::DecodingError>(())
    /// ```
    ///
    /// ```
    /// use rusty_ulid::Ulid;
    /// use rusty_ulid::DecodingError;
    ///
    /// let mut bytes: [u8; 17] = [0; 17];
    /// let result = Ulid::try_from(&bytes[0..]);
    ///
    /// assert_eq!(result, Err(DecodingError::InvalidLength))
    /// ```
    ///
    /// ```
    /// use rusty_ulid::Ulid;
    /// use rusty_ulid::DecodingError;
    ///
    /// let mut bytes: [u8; 15] = [0; 15];
    /// let result = Ulid::try_from(&bytes[0..]);
    ///
    /// assert_eq!(result, Err(DecodingError::InvalidLength))
    /// ```
    #[inline]
    fn try_from(bytes: &[u8]) -> Result<Self, DecodingError> {
        <[u8; 16]>::try_from(bytes)
            .map(Self::from_bytes)
            .map_err(|_| DecodingError::InvalidLength)
    }
}

#[cfg(feature = "serde")]
/// Requires the `serde` feature. Works without `std` or `alloc`.
impl Serialize for Ulid {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        if serializer.is_human_readable() {
            serializer.serialize_str(crockford::as_str(&self.to_ascii()))
        } else {
            let bytes: [u8; 16] = (*self).into();
            serializer.serialize_bytes(&bytes)
        }
    }
}

#[cfg(feature = "serde")]
/// Requires the `serde` feature. Works without `std` or `alloc`.
impl<'de> Deserialize<'de> for Ulid {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        if deserializer.is_human_readable() {
            struct UlidStringVisitor;

            impl de::Visitor<'_> for UlidStringVisitor {
                type Value = Ulid;

                fn expecting(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
                    write!(formatter, "a ULID string")
                }

                fn visit_str<E: de::Error>(self, value: &str) -> Result<Ulid, E> {
                    value.parse::<Ulid>().map_err(E::custom)
                }
            }

            deserializer.deserialize_str(UlidStringVisitor)
        } else {
            struct UlidBytesVisitor;

            impl de::Visitor<'_> for UlidBytesVisitor {
                type Value = Ulid;

                fn expecting(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
                    write!(formatter, "16 ULID bytes")
                }

                fn visit_bytes<E: de::Error>(self, value: &[u8]) -> Result<Ulid, E> {
                    Ulid::try_from(value).map_err(E::custom)
                }
            }
            deserializer.deserialize_bytes(UlidBytesVisitor)
        }
    }
}

#[cfg(all(doctest, feature = "rand", feature = "chrono", feature = "jiff"))]
mod doc_tests {
    use doc_comment::doctest;
    doctest!("../README.md", readme);
}

#[cfg(all(test, feature = "serde"))]
mod serde_tests {
    use super::*;
    use serde_test::{Compact, Readable, Token, assert_de_tokens_error, assert_tokens};

    #[test]
    fn test_serde_readable() {
        use serde_test::Configure;

        let ulid = Ulid::from_str("7ZZZZZZZZZZZZZZZZZZZZZZZZZ").unwrap();
        assert_tokens(
            &ulid.readable(),
            &[Token::Str("7ZZZZZZZZZZZZZZZZZZZZZZZZZ")],
        );

        let ulid = Ulid::from(0x1122_3344_5566_7788_99AA_BBCC_DDEE_F00F);
        assert_tokens(
            &ulid.readable(),
            &[Token::Str("0H48SM8NB6EY49KANVSKEYXW0F")],
        );
    }

    #[test]
    fn test_serde_compact() {
        use serde_test::Configure;

        let ulid = Ulid::from_str("7ZZZZZZZZZZZZZZZZZZZZZZZZZ").unwrap();
        assert_tokens(
            &ulid.compact(),
            &[Token::Bytes(&[
                0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF,
                0xFF, 0xFF,
            ])],
        );

        let ulid = Ulid::from(0x1122_3344_5566_7788_99AA_BBCC_DDEE_F00F);
        assert_tokens(
            &ulid.compact(),
            &[Token::Bytes(&[
                0x11, 0x22, 0x33, 0x44, 0x55, 0x66, 0x77, 0x88, 0x99, 0xAA, 0xBB, 0xCC, 0xDD, 0xEE,
                0xF0, 0x0F,
            ])],
        );
    }

    #[test]
    fn test_de_readable_error() {
        assert_de_tokens_error::<Readable<Ulid>>(
            &[Token::Bytes(&[
                0x11, 0x22, 0x33, 0x44, 0x55, 0x66, 0x77, 0x88, 0x99, 0xAA, 0xBB, 0xCC, 0xDD, 0xEE,
                0xF0, 0x0F,
            ])],
            "invalid type: byte array, expected a ULID string",
        );

        assert_de_tokens_error::<Readable<Ulid>>(
            &[Token::Str("0H48SM8NB6EY49KANUSKEYXW0F")],
            "invalid character 'U'",
        );

        assert_de_tokens_error::<Readable<Ulid>>(
            &[Token::Str("0H48SM8NB6EY49KANVSKEYXW0FF")],
            "invalid length",
        );

        assert_de_tokens_error::<Readable<Ulid>>(
            &[Token::Str("0H48SM8NB6EY49KANVSKEYXW0")],
            "invalid length",
        );

        assert_de_tokens_error::<Readable<Ulid>>(
            &[Token::Str("80000000000000000000000000")],
            "data type overflow",
        );
    }

    #[test]
    fn test_de_compact_error() {
        assert_de_tokens_error::<Compact<Ulid>>(
            &[Token::Str("0H48SM8NB6EY49KANVSKEYXW0F")],
            "invalid type: string \"0H48SM8NB6EY49KANVSKEYXW0F\", expected 16 ULID bytes",
        );

        assert_de_tokens_error::<Compact<Ulid>>(
            &[Token::Bytes(&[
                0x11, 0x22, 0x33, 0x44, 0x55, 0x66, 0x77, 0x88, 0x99, 0xAA, 0xBB, 0xCC, 0xDD, 0xEE,
                0xF0, 0x0F, 0xFF,
            ])],
            "invalid length",
        );

        assert_de_tokens_error::<Compact<Ulid>>(
            &[Token::Bytes(&[
                0x11, 0x22, 0x33, 0x44, 0x55, 0x66, 0x77, 0x88, 0x99, 0xAA, 0xBB, 0xCC, 0xDD, 0xEE,
                0xF0,
            ])],
            "invalid length",
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[cfg(not(feature = "std"))]
    use std::borrow::ToOwned;
    #[cfg(not(feature = "alloc"))]
    use std::string::ToString;

    #[cfg(feature = "rand")]
    mod mock_rand {
        use core::convert::Infallible;
        use rand::TryRng;

        /// local copy of StepRng from rand
        #[derive(Clone)]
        pub(super) struct StepRng(u64, u64);

        impl StepRng {
            /// Create a `StepRng`, yielding an arithmetic sequence starting with
            /// `initial` and incremented by `increment` each time.
            pub(crate) fn new(initial: u64, increment: u64) -> Self {
                StepRng(initial, increment)
            }
        }

        impl TryRng for StepRng {
            type Error = Infallible;

            fn try_next_u32(&mut self) -> Result<u32, Infallible> {
                self.try_next_u64().map(|x| x as u32)
            }

            fn try_next_u64(&mut self) -> Result<u64, Infallible> {
                let res = self.0;
                self.0 = self.0.wrapping_add(self.1);
                Ok(res)
            }

            fn try_fill_bytes(&mut self, dst: &mut [u8]) -> Result<(), Infallible> {
                rand::rand_core::utils::fill_bytes_via_next_word(dst, || self.try_next_u64())
            }
        }

        #[test]
        fn fill_bytes_with_full_and_partial_words() {
            let mut rng = StepRng::new(1, 1);
            let mut bytes = [0; 11];
            rng.try_fill_bytes(&mut bytes).unwrap();
            assert_eq!(bytes, [1, 0, 0, 0, 0, 0, 0, 0, 2, 0, 0]);
        }
    }

    const PAST_TIMESTAMP: u64 = 1_481_195_424_879;
    const PAST_TIMESTAMP_PART: &str = "01B3F2133F";

    const MAX_TIMESTAMP: u64 = 0xFFFF_FFFF_FFFF;
    const MAX_TIMESTAMP_PART: &str = "7ZZZZZZZZZ";

    const MIN_TIMESTAMP: u64 = 0;
    const MIN_TIMESTAMP_PART: &str = "0000000000";

    #[test]
    fn const_ulid_operations() {
        const TIMESTAMP: u64 = Ulid::MAX.timestamp();
        const SEED: Ulid = Ulid::MAX.with_random_msb_cleared();
        const NEXT: Ulid = SEED.wrapping_increment();
        const CHECKED: Option<Ulid> = SEED.checked_increment();
        const OVERFLOW: Option<Ulid> = Ulid::MAX.checked_increment();
        const ASCII: [u8; 26] = Ulid::MAX.to_ascii();
        const FROM_U128: [u8; 26] = crockford::encode_crockford_u128(u128::MAX);
        const FROM_TUPLE: [u8; 26] = crockford::encode_crockford_u64_tuple((u64::MAX, u64::MAX));

        assert_eq!(TIMESTAMP, MAX_TIMESTAMP);
        assert_eq!(NEXT, Ulid::from(u128::MAX << 79));
        assert_eq!(CHECKED, Some(NEXT));
        assert_eq!(OVERFLOW, None);
        assert_eq!(ASCII, *b"7ZZZZZZZZZZZZZZZZZZZZZZZZZ");
        assert_eq!(FROM_U128, ASCII);
        assert_eq!(FROM_TUPLE, ASCII);
    }

    #[cfg(feature = "chrono")]
    #[test]
    fn const_datetime() {
        const MAX: DateTime<Utc> = Ulid::MAX.datetime();
        assert_eq!(MAX.timestamp_millis(), MAX_TIMESTAMP as i64);
    }

    #[cfg(feature = "time")]
    #[test]
    fn const_offsetdatetime() {
        const EPOCH: Result<OffsetDateTime, time::error::ComponentRange> =
            Ulid::MIN.offsetdatetime();
        assert_eq!(EPOCH.unwrap().unix_timestamp_nanos(), 0);
    }

    #[test]
    fn const_parse_matches_from_str() {
        const INPUT: &str = "01cat3x5y5g9a62fh1fa6t9gvr";
        const PARSED: Result<Ulid, DecodingError> = Ulid::parse(INPUT);
        const INVALID: Result<Ulid, DecodingError> = Ulid::parse("0000000000000000000000🦀");

        assert_eq!(PARSED, INPUT.parse::<Ulid>());
        assert_eq!(PARSED.unwrap().to_ascii(), *b"01CAT3X5Y5G9A62FH1FA6T9GVR");
        assert_eq!(INVALID, Err(DecodingError::InvalidChar('🦀')));
        assert_eq!(INVALID, "0000000000000000000000🦀".parse::<Ulid>());
    }

    #[test]
    fn const_binary_conversions() {
        const VALUE: u128 = 0x0123_4567_89AB_CDEF_FEDC_BA98_7654_3210;
        const BYTES: [u8; 16] = [
            0x01, 0x23, 0x45, 0x67, 0x89, 0xAB, 0xCD, 0xEF, 0xFE, 0xDC, 0xBA, 0x98, 0x76, 0x54,
            0x32, 0x10,
        ];
        const ID: Ulid = Ulid::from_u128(VALUE);
        const RAW: [u8; 16] = ID.to_bytes();
        const NUMBER: u128 = Ulid::from_bytes(BYTES).to_u128();
        const ASCII: [u8; 26] = ID.to_ascii();

        assert_eq!(RAW, BYTES);
        assert_eq!(NUMBER, VALUE);
        assert_eq!(
            core::str::from_utf8(&ASCII).unwrap().parse::<Ulid>(),
            Ok(ID)
        );
    }

    #[test]
    fn binary_conversions_preserve_all_bits() {
        let boundaries = [0, u128::MAX, (1 << 80) - 1, 1 << 80];
        let bits = (0..128).flat_map(|i| [1_u128 << i, !(1_u128 << i)]);
        for value in boundaries.into_iter().chain(bits) {
            let bytes = value.to_be_bytes();
            let ulid = Ulid::from_bytes(bytes);
            assert_eq!(ulid.to_u128(), value);
            assert_eq!(ulid.to_bytes(), bytes);
            assert_eq!(ulid, Ulid::from_u128(value));
            assert_eq!(ulid, Ulid::from(value));
            assert_eq!(ulid, Ulid::from(bytes));
            assert_eq!(u128::from(ulid), value);
            assert_eq!(<[u8; 16]>::from(ulid), bytes);
            assert_eq!(Ulid::try_from(bytes.as_slice()), Ok(ulid));
            assert_eq!(
                <(u64, u64)>::from(ulid),
                ((value >> 64) as u64, value as u64)
            );
        }
    }

    #[test]
    fn binary_slice_requires_exactly_16_bytes() {
        let bytes = [0xFF; 32];
        for len in 0..=bytes.len() {
            let expected = if len == 16 {
                Ok(Ulid::MAX)
            } else {
                Err(DecodingError::InvalidLength)
            };
            assert_eq!(Ulid::try_from(&bytes[..len]), expected);
        }
    }

    #[test]
    fn byte_array_and_tuple_conversions() {
        for (value, halves) in [
            (0, (0, 0)),
            (u128::MAX, (u64::MAX, u64::MAX)),
            (
                0x1122_3344_5566_7788_99AA_BBCC_DDEE_F00F,
                (0x1122_3344_5566_7788, 0x99AA_BBCC_DDEE_F00F),
            ),
        ] {
            let bytes = value.to_be_bytes();
            let ulid = Ulid::from(bytes);
            assert_eq!(u128::from(ulid), value);
            assert_eq!(<(u64, u64)>::from(ulid), halves);
            assert_eq!(<[u8; 16]>::from(Ulid::from(halves)), bytes);
        }
    }

    #[cfg(feature = "time")]
    #[test]
    fn offsetdatetime_preserves_timestamps_across_u64_nanosecond_limit() {
        let last_fitting_ms = u64::MAX / 1_000_000;
        for timestamp in [last_fitting_ms, last_fitting_ms + 1] {
            let ulid = Ulid::from(u128::from(timestamp) << 80);
            let datetime = ulid.offsetdatetime().unwrap();
            assert_eq!(
                datetime.unix_timestamp_nanos(),
                i128::from(timestamp) * 1_000_000
            );
        }
    }

    #[cfg(feature = "time")]
    #[test]
    fn offsetdatetime_respects_time_date_range() {
        let last_ms_of_9999 = 253_402_300_799_999_u64;
        for ms in [
            MIN_TIMESTAMP,
            last_ms_of_9999,
            last_ms_of_9999 + 1,
            MAX_TIMESTAMP,
        ] {
            let ulid = Ulid::from(u128::from(ms) << 80);
            let result = ulid.offsetdatetime();
            if ms <= last_ms_of_9999 || time::Date::MAX.year() > 9999 {
                assert_eq!(
                    result.unwrap().unix_timestamp_nanos(),
                    i128::from(ms) * 1_000_000
                );
            } else {
                assert!(result.is_err());
            }
        }
    }

    #[cfg(feature = "jiff")]
    #[test]
    fn jiff_timestamp_preserves_milliseconds() {
        let max_ms = jiff::Timestamp::MAX.as_millisecond() as u64;
        for ms in [MIN_TIMESTAMP, PAST_TIMESTAMP, max_ms] {
            let ulid = Ulid::from(u128::from(ms) << 80);
            assert_eq!(ulid.jiff_timestamp().unwrap().as_millisecond(), ms as i64);
        }
    }

    #[cfg(feature = "jiff")]
    #[test]
    fn jiff_timestamp_rejects_out_of_range_timestamps() {
        let max_ms = jiff::Timestamp::MAX.as_millisecond() as u64;
        for ms in [max_ms + 1, MAX_TIMESTAMP] {
            let ulid = Ulid::from(u128::from(ms) << 80);
            assert!(ulid.jiff_timestamp().is_err());
        }
    }

    #[cfg(feature = "chrono")]
    #[test]
    fn datetime_timestamp_millis() {
        for timestamp in [MIN_TIMESTAMP, 1_523_144_390_168, MAX_TIMESTAMP] {
            let ulid = Ulid::from(u128::from(timestamp) << 80);
            assert_eq!(ulid.datetime().timestamp_millis(), timestamp as i64);
        }
    }

    #[cfg(all(feature = "std", feature = "rand"))]
    #[test]
    fn test_generate_ulid_string() {
        let text = generate_ulid_string();
        assert_eq!(text.len(), 26);
        assert_eq!(text.parse::<Ulid>().unwrap().to_string(), text);
    }

    #[cfg(all(feature = "std", feature = "rand"))]
    #[test]
    fn test_generate_ulid_bytes() {
        let bytes = generate_ulid_bytes();
        let ulid = Ulid::from(bytes);
        assert_ne!(ulid.timestamp(), 0);
        assert_eq!(<[u8; 16]>::from(ulid), bytes);
    }

    #[cfg(all(feature = "std", feature = "rand"))]
    #[test]
    fn test_generate_monotonic_seed() {
        let seed = Ulid::generate_monotonic_seed();
        assert_ne!(seed.timestamp(), 0);
        assert_eq!(u128::from(seed) & (1_u128 << 79), 0);
    }

    #[test]
    fn test_with_random_msb_cleared() {
        let seed = Ulid::from(u128::MAX).with_random_msb_cleared();
        assert_eq!(u128::from(seed), u128::MAX - (1_u128 << 79));
        assert_eq!(seed.with_random_msb_cleared(), seed);
        assert_eq!(
            Ulid::from(1_u128 << 79).with_random_msb_cleared(),
            Ulid::from(0)
        );
    }

    #[cfg(feature = "rand")]
    #[test]
    fn postprocessor_runs_only_for_fresh_randomness_before_strict_comparison() {
        let mut rng = mock_rand::StepRng::new(u64::MAX, 0);
        let calls = core::cell::Cell::new(0);
        let process = |_: Ulid| {
            calls.set(calls.get() + 1);
            Ulid::MIN
        };
        let mut next = |previous, timestamp| {
            Ulid::next_strictly_monotonic_from_timestamp_with_rng_and_postprocessor(
                previous,
                timestamp,
                &mut rng,
                Some(&process),
            )
        };

        assert_eq!(next(None, 0), Some(Ulid::MIN));
        assert_eq!(calls.get(), 1);
        assert_eq!(
            next(Some(Ulid::MIN), 0),
            Some(Ulid::MIN.wrapping_increment())
        );
        assert_eq!(calls.get(), 1);
        assert_eq!(next(Some(Ulid::MIN), 1), None);
        assert_eq!(calls.get(), 2);
    }

    #[cfg(feature = "rand")]
    #[test]
    fn clear_random_msb_only_on_new_timestamps() {
        let mut rng = mock_rand::StepRng::new(u64::MAX, 0);
        let mut next = |previous, timestamp| {
            Ulid::increment_or_generate_from_timestamp_with_rng_and_postprocessor(
                previous,
                timestamp,
                &mut rng,
                Some(&Ulid::with_random_msb_cleared),
            )
        };
        let seed = next(None, 0);
        assert_eq!(u128::from(seed), (1_u128 << 79) - 1);
        let incremented = next(Some(seed), 0);
        assert_eq!(u128::from(incremented), 1_u128 << 79);
        let fresh = next(Some(incremented), 1);
        assert_eq!(u128::from(fresh), (1_u128 << 80) + u128::from(seed));
    }

    #[cfg(all(feature = "std", feature = "rand"))]
    #[test]
    fn monotonic_generation_after_epoch() {
        let previous = Ulid::from(0);
        for next in [
            Ulid::increment_or_generate(previous),
            Ulid::next_strictly_monotonic(previous).unwrap(),
        ] {
            assert!(next.timestamp() > previous.timestamp());
            assert_eq!(u128::from(next) & (1_u128 << 79), 0);
        }
    }

    #[cfg(feature = "rand")]
    #[test]
    fn monotonic_generation_with_fixed_timestamps() {
        let mut rng = mock_rand::StepRng::new(u64::MAX, 0);
        let msb = 1_u128 << 79;
        for (previous, timestamp, expected) in [
            (Ulid::from(0), 0, Ulid::from(1)),
            (Ulid::from(msb - 1), 0, Ulid::from(msb)),
            (Ulid::from(0), 1, Ulid::from((1_u128 << 80) + (msb - 1))),
        ] {
            assert_eq!(
                Ulid::increment_or_generate_from_timestamp_with_rng(previous, timestamp, &mut rng),
                expected
            );
            let strict = Ulid::next_strictly_monotonic_from_timestamp_with_rng(
                previous, timestamp, &mut rng,
            );
            assert_eq!(strict, Some(expected));
        }
    }

    #[cfg(feature = "rand")]
    #[test]
    fn explicit_postprocessor_variants_preserve_all_random_bits_with_none() {
        let mut rng = mock_rand::StepRng::new(u64::MAX, 0);
        let previous = Some(Ulid::from(0));
        let expected = Ulid::from(u128::MAX);
        assert_eq!(
            Ulid::increment_or_generate_from_timestamp_with_rng_and_postprocessor(
                previous,
                MAX_TIMESTAMP,
                &mut rng,
                None,
            ),
            expected
        );
        assert_eq!(
            Ulid::next_strictly_monotonic_from_timestamp_with_rng_and_postprocessor(
                previous,
                MAX_TIMESTAMP,
                &mut rng,
                None,
            ),
            Some(expected)
        );
    }

    #[cfg(feature = "rand")]
    #[test]
    fn generation_on_overflow_and_clock_rollback() {
        let mut rng = mock_rand::StepRng::new(0, 0);
        let max = Ulid::from(u128::MAX);
        assert_eq!(
            Ulid::increment_or_generate_from_timestamp_with_rng(max, MAX_TIMESTAMP, &mut rng),
            Ulid::from(u128::from(MAX_TIMESTAMP) << 80)
        );
        assert_eq!(
            Ulid::next_strictly_monotonic_from_timestamp_with_rng(max, MAX_TIMESTAMP, &mut rng),
            None
        );
        let previous = Ulid::from(1_u128 << 80);
        assert_eq!(
            Ulid::increment_or_generate_from_timestamp_with_rng(previous, 0, &mut rng),
            Ulid::MIN
        );
        assert_eq!(
            Ulid::next_strictly_monotonic_from_timestamp_with_rng(previous, 0, &mut rng),
            None
        );
    }

    #[test]
    fn ulid_bounds() {
        assert_eq!(Ulid::MIN, Ulid::from(0));
        assert_eq!(Ulid::MAX, Ulid::from(u128::MAX));
        assert_eq!(Ulid::MIN.to_ascii(), *b"00000000000000000000000000");
        assert_eq!(Ulid::MAX.to_ascii(), *b"7ZZZZZZZZZZZZZZZZZZZZZZZZZ");
    }

    #[test]
    fn checked_increment_stops_at_last_ulid_for_each_timestamp() {
        for timestamp in [MIN_TIMESTAMP, PAST_TIMESTAMP, MAX_TIMESTAMP] {
            let last = (u128::from(timestamp) << 80) | ((1_u128 << 80) - 1);
            assert_eq!(
                Ulid::from(last - 1).checked_increment(),
                Some(Ulid::from(last))
            );
            assert_eq!(Ulid::from(last).checked_increment(), None);
        }
    }

    #[test]
    fn wrapping_increment() {
        single_increment(0x0000_0000_0000_0000_0000_0000_0000_0000, Ulid::from(1));
        single_increment(
            0x0000_0000_0000_FFFF_FFFF_FFFF_FFFF_FFFE,
            Ulid::from(0xFFFF_FFFF_FFFF_FFFF_FFFF),
        );
        single_increment(0x0000_0000_0000_FFFF_FFFF_FFFF_FFFF_FFFF, Ulid::from(0));
        single_increment(
            0x0000_0000_0001_0000_0000_0000_0000_0000,
            Ulid::from(0x0000_0000_0001_0000_0000_0000_0000_0001),
        );
        single_increment(
            0x0000_0000_0001_FFFF_FFFF_FFFF_FFFF_FFFF,
            Ulid::from(0x0000_0000_0001_0000_0000_0000_0000_0000),
        );
    }

    #[test]
    fn increment_carries_into_upper_random_bits() {
        let timestamp = 0x1234_5678_9ABC_u128 << 80;
        for upper in 0..u16::MAX {
            let input = timestamp | (u128::from(upper) << 64) | u128::from(u64::MAX);
            let expected = timestamp | (u128::from(upper + 1) << 64);
            single_increment(input, Ulid::from(expected));
        }
    }

    #[test]
    fn increment_wraps_random_bits_at_max_timestamp() {
        single_increment(u128::MAX, Ulid::from(u128::from(MAX_TIMESTAMP) << 80));
    }

    #[cfg(feature = "rand")]
    #[test]
    fn increment_matches_u128_reference() {
        use rand::{RngExt, SeedableRng, rngs::SmallRng};

        const RANDOM_MASK: u128 = (1_u128 << 80) - 1;
        let mut rng = SmallRng::seed_from_u64(42);
        for _ in 0..1_000 {
            let value = rng.random::<u128>();
            // Exercise carries and full overflows at the same random timestamp.
            for input in [value, value | u128::from(u64::MAX), value | RANDOM_MASK] {
                let expected = if input & RANDOM_MASK == RANDOM_MASK {
                    input & !RANDOM_MASK
                } else {
                    input + 1
                };
                single_increment(input, Ulid::from(expected));
            }
        }
    }

    fn single_increment(input: u128, expected_result: Ulid) {
        let input_value: Ulid = input.into();
        let incremented = input_value.wrapping_increment();

        assert_eq!(incremented, expected_result);
        assert_eq!(input_value.timestamp(), incremented.timestamp());
        assert_eq!(
            input_value.checked_increment(),
            (expected_result > input_value).then_some(expected_result)
        );
    }

    #[test]
    fn from_string_to_string() {
        single_from_string_to_string(
            &(PAST_TIMESTAMP_PART.to_owned() + "0000000000000000"),
            PAST_TIMESTAMP,
        );
        single_from_string_to_string(
            &(PAST_TIMESTAMP_PART.to_owned() + "ZZZZZZZZZZZZZZZZ"),
            PAST_TIMESTAMP,
        );
        single_from_string_to_string(
            &(PAST_TIMESTAMP_PART.to_owned() + "123456789ABCDEFG"),
            PAST_TIMESTAMP,
        );
        single_from_string_to_string(
            &(PAST_TIMESTAMP_PART.to_owned() + "1000000000000000"),
            PAST_TIMESTAMP,
        );
        single_from_string_to_string(
            &(PAST_TIMESTAMP_PART.to_owned() + "1000000000000001"),
            PAST_TIMESTAMP,
        );
        single_from_string_to_string(
            &(PAST_TIMESTAMP_PART.to_owned() + "0001000000000001"),
            PAST_TIMESTAMP,
        );
        single_from_string_to_string(
            &(PAST_TIMESTAMP_PART.to_owned() + "0100000000000001"),
            PAST_TIMESTAMP,
        );
        single_from_string_to_string(
            &(PAST_TIMESTAMP_PART.to_owned() + "0000000000000001"),
            PAST_TIMESTAMP,
        );
        single_from_string_to_string(
            &(MAX_TIMESTAMP_PART.to_owned() + "123456789ABCDEFG"),
            MAX_TIMESTAMP,
        );
        single_from_string_to_string(
            &(MIN_TIMESTAMP_PART.to_owned() + "123456789ABCDEFG"),
            MIN_TIMESTAMP,
        );

        let largest_legal_ulid_string = "7ZZZZZZZZZZZZZZZZZZZZZZZZZ";
        single_from_string_to_string(largest_legal_ulid_string, MAX_TIMESTAMP);
    }

    fn single_from_string_to_string(s: &str, timestamp: u64) {
        let ulid = Ulid::from_str(s).unwrap();
        assert_eq!(ulid.timestamp(), timestamp);
        assert_eq!(ulid.to_ascii().as_slice(), s.as_bytes());
        assert_eq!(std::format!("{ulid}"), s);
        assert_eq!(ulid.to_string(), s);
    }

    #[test]
    fn from_string_to_string_special_cases() {
        single_from_string_to_string_special_case(
            &(PAST_TIMESTAMP_PART.to_owned() + "00i0000000000000"),
            &(PAST_TIMESTAMP_PART.to_owned() + "0010000000000000"),
            PAST_TIMESTAMP,
        );
        single_from_string_to_string_special_case(
            &(PAST_TIMESTAMP_PART.to_owned() + "00I0000000000000"),
            &(PAST_TIMESTAMP_PART.to_owned() + "0010000000000000"),
            PAST_TIMESTAMP,
        );
        single_from_string_to_string_special_case(
            &(PAST_TIMESTAMP_PART.to_owned() + "00l0000000000000"),
            &(PAST_TIMESTAMP_PART.to_owned() + "0010000000000000"),
            PAST_TIMESTAMP,
        );
        single_from_string_to_string_special_case(
            &(PAST_TIMESTAMP_PART.to_owned() + "00L0000000000000"),
            &(PAST_TIMESTAMP_PART.to_owned() + "0010000000000000"),
            PAST_TIMESTAMP,
        );
        single_from_string_to_string_special_case(
            &(PAST_TIMESTAMP_PART.to_owned() + "00o0000000000000"),
            &(PAST_TIMESTAMP_PART.to_owned() + "0000000000000000"),
            PAST_TIMESTAMP,
        );
        single_from_string_to_string_special_case(
            &(PAST_TIMESTAMP_PART.to_owned() + "00O0000000000000"),
            &(PAST_TIMESTAMP_PART.to_owned() + "0000000000000000"),
            PAST_TIMESTAMP,
        );
    }

    fn single_from_string_to_string_special_case(s: &str, expected: &str, timestamp: u64) {
        let ulid = Ulid::from_str(s).unwrap();
        assert_eq!(ulid.timestamp(), timestamp);
        assert_eq!(ulid.to_string(), expected);
    }

    #[test]
    fn from_str_failure_too_long() {
        let result = Ulid::from_str("123456789012345678901234567");
        assert_eq!(result, Err(DecodingError::InvalidLength));
    }

    #[test]
    fn from_str_failure_too_short() {
        let result = Ulid::from_str("1234567890123456789012345");
        assert_eq!(result, Err(DecodingError::InvalidLength));
    }

    #[test]
    fn from_str_failure_invalid_unicode() {
        let string = "012345678🦀0123456789012";
        let result = Ulid::from_str(string);
        assert_eq!(result, Err(DecodingError::InvalidChar('🦀')));
    }

    #[test]
    fn from_str_failure_overflow() {
        let smallest_overflowing_ulid_string = "80000000000000000000000000";
        let result = Ulid::from_str(smallest_overflowing_ulid_string);
        assert_eq!(result, Err(DecodingError::DataTypeOverflow));
    }

    #[test]
    fn eq_cmp_sanity_checks() {
        // yes, this is pretty paranoid.

        use std::cmp::Ordering;

        let ulid_one_low: Ulid = (0, 1).into();
        let ulid_two_low: Ulid = (0, 2).into();
        let ulid_one_high: Ulid = (1, 0).into();

        let ulid_one_low_other: Ulid = (0, 1).into();

        assert!(ulid_one_low.eq(&ulid_one_low));
        assert_eq!(ulid_one_low.cmp(&ulid_one_low), Ordering::Equal);

        assert_eq!(ulid_one_low, ulid_one_low_other);
        assert!(ulid_one_low.eq(&ulid_one_low_other));
        assert_eq!(ulid_one_low.cmp(&ulid_one_low_other), Ordering::Equal);

        assert_ne!(ulid_one_low, ulid_two_low);
        assert_ne!(ulid_two_low, ulid_one_low);
        assert!(ulid_one_low < ulid_two_low);
        assert!(ulid_two_low > ulid_one_low);
        assert!(!ulid_one_low.eq(&ulid_two_low));
        assert!(!ulid_two_low.eq(&ulid_one_low));
        assert_eq!(ulid_one_low.cmp(&ulid_two_low), Ordering::Less);
        assert_eq!(ulid_two_low.cmp(&ulid_one_low), Ordering::Greater);

        assert_ne!(ulid_one_low, ulid_one_high);
        assert_ne!(ulid_one_high, ulid_one_low);
        assert!(!ulid_one_low.eq(&ulid_one_high));
        assert!(!ulid_one_high.eq(&ulid_one_low));
        assert_eq!(ulid_one_low.cmp(&ulid_one_high), Ordering::Less);
        assert_eq!(ulid_one_high.cmp(&ulid_one_low), Ordering::Greater);
    }

    #[test]
    fn hash_sanity_checks() {
        // yes, this is also pretty paranoid.

        use std::collections::hash_map::DefaultHasher;
        use std::hash::{Hash, Hasher};

        let ulid_one_low: Ulid = (0, 1).into();
        let ulid_two_low: Ulid = (0, 2).into();
        let ulid_one_high: Ulid = (1, 0).into();

        let ulid_one_low_other: Ulid = (0, 1).into();

        let mut hasher_one_low = DefaultHasher::new();
        ulid_one_low.hash(&mut hasher_one_low);
        let hash_one_low = hasher_one_low.finish();

        let mut hasher_one_low_other = DefaultHasher::new();
        ulid_one_low_other.hash(&mut hasher_one_low_other);
        let hash_one_low_other = hasher_one_low_other.finish();

        let mut hasher_two_low = DefaultHasher::new();
        ulid_two_low.hash(&mut hasher_two_low);
        let hash_two_low = hasher_two_low.finish();

        let mut hasher_one_high = DefaultHasher::new();
        ulid_one_high.hash(&mut hasher_one_high);
        let hash_one_high = hasher_one_high.finish();

        // this must be true
        assert_eq!(hash_one_low, hash_one_low_other);

        // this should be true in case of a reasonable DefaultHasher implementation
        assert_ne!(hash_one_low, hash_two_low);
        assert_ne!(hash_one_low, hash_one_high);
    }

    #[cfg(not(miri))] // expected panic
    #[cfg(feature = "rand")]
    #[test]
    #[should_panic(expected = "ULID does not support timestamps after +10889-08-02T05:31:50.655Z")]
    fn y10889_bug() {
        use crate::tests::mock_rand::StepRng;

        let mut mock_rng = StepRng::new(0, 0);
        let _ = Ulid::from_timestamp_with_rng(0x0001_0000_0000_0000, &mut mock_rng);
    }

    #[cfg(feature = "rand")]
    #[test]
    fn test_from_timestamp_with_rng() {
        use crate::tests::mock_rand::StepRng;

        let mut mock_rng = StepRng::new(0, 0);
        let ulid = Ulid::from_timestamp_with_rng(0xFFFF_FFFF_FFFF, &mut mock_rng);

        let ulid_value: u128 = ulid.into();

        assert_eq!(ulid_value, 0xFFFF_FFFF_FFFF_0000_0000_0000_0000_0000);

        let mut mock_rng = StepRng::new(0xF00F, 0);
        let ulid = Ulid::from_timestamp_with_rng(0, &mut mock_rng);

        let ulid_value: u128 = ulid.into();

        assert_eq!(ulid_value, 0x0000_0000_0000_F00F_0000_0000_0000_F00F);
    }

    #[cfg(feature = "rand")]
    #[test]
    fn test_increment_or_generate_from_timestamp_with_rng_and_postprocessor() {
        fn postprocessor_fn(ulid: Ulid) -> Ulid {
            // zero out lowest 32 bits
            Ulid::from(u128::from(ulid) & 0xFFFF_FFFF_FFFF_FFFF_FFFF_FFFF_0000_0000)
        }

        let previous_ulid = Ulid::from(0);
        let ulid = Ulid::increment_or_generate_from_timestamp_with_rng_and_postprocessor(
            Some(previous_ulid),
            1,
            &mut mock_rand::StepRng::new(1, 1),
            Some(&postprocessor_fn),
        );

        assert_eq!(0, u128::from(ulid) & 0xFFFF_FFFF);

        let ulid = Ulid::increment_or_generate_from_timestamp_with_rng_and_postprocessor(
            None,
            1,
            &mut mock_rand::StepRng::new(1, 1),
            Some(&postprocessor_fn),
        );

        assert_eq!(0, u128::from(ulid) & 0xFFFF_FFFF);
        assert_ne!(0, u128::from(ulid));
    }

    #[cfg(feature = "rand")]
    #[test]
    fn test_next_strictly_monotonic_from_timestamp_with_rng_and_postprocessor_overflow() {
        let previous_ulid = Ulid::from(0);
        let ulid = Ulid::next_strictly_monotonic_from_timestamp_with_rng_and_postprocessor(
            Some(previous_ulid),
            0,
            &mut mock_rand::StepRng::new(1, 1),
            None,
        );

        assert_eq!(ulid, Some(Ulid::from(1)));

        let previous_ulid = Ulid::from(0x0000_0000_0000_FFFF_FFFF_FFFF_FFFF_FFFE);
        let ulid = Ulid::next_strictly_monotonic_from_timestamp_with_rng_and_postprocessor(
            Some(previous_ulid),
            0,
            &mut mock_rand::StepRng::new(1, 1),
            None,
        );

        assert_eq!(
            ulid,
            Some(Ulid::from(0x0000_0000_0000_FFFF_FFFF_FFFF_FFFF_FFFF))
        );

        let previous_ulid = Ulid::from(0x0000_0000_0000_FFFF_FFFF_FFFF_FFFF_FFFF);
        let ulid = Ulid::next_strictly_monotonic_from_timestamp_with_rng_and_postprocessor(
            Some(previous_ulid),
            0,
            &mut mock_rand::StepRng::new(1, 1),
            None,
        );

        // overflow results in None
        assert_eq!(ulid, None);
    }

    #[cfg(feature = "rand")]
    #[test]
    fn test_next_strictly_monotonic_from_timestamp_with_rng_and_postprocessor() {
        fn postprocessor_fn(ulid: Ulid) -> Ulid {
            // zero out lowest 32 bits
            Ulid::from(u128::from(ulid) & 0xFFFF_FFFF_FFFF_FFFF_FFFF_FFFF_0000_0000)
        }

        let previous_ulid = Ulid::from(0);
        let ulid = Ulid::next_strictly_monotonic_from_timestamp_with_rng_and_postprocessor(
            Some(previous_ulid),
            1,
            &mut mock_rand::StepRng::new(1, 1),
            Some(&postprocessor_fn),
        );
        let ulid = ulid.unwrap();

        assert_eq!(0, u128::from(ulid) & 0xFFFF_FFFF);

        let ulid = Ulid::next_strictly_monotonic_from_timestamp_with_rng_and_postprocessor(
            None,
            1,
            &mut mock_rand::StepRng::new(1, 1),
            Some(&postprocessor_fn),
        );
        let ulid = ulid.unwrap();

        assert_eq!(0, u128::from(ulid) & 0xFFFF_FFFF);
        assert_ne!(0, u128::from(ulid));
    }
}
