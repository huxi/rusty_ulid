# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased][unreleased]

## [3.0.0] - 2026-12-29

### Breaking changes and migration from 2.x

**Existing ULIDs need no data migration.** The canonical text, 16-byte big-endian
representation and Serde formats are unchanged. Version 3.0.0 requires Rust 1.89 or later.

#### Cargo features

The default features changed from `rand`, `time` and `serde` to `std` and `rand`.
To keep the 2.x defaults for timestamp conversion and serialization, enable
`time` and `serde` explicitly in `Cargo.toml`.

```toml
[dependencies]
rusty_ulid = { version = "3", features = ["time", "serde"] }
```

For generation, parsing and formatting alone, `rusty_ulid = "3"` is sufficient.
If you set `default-features = false`, select the features your code uses.

| Functionality | Required features |
| --- | --- |
| Parsing, binary conversions, timestamp extraction and `Display` | None |
| Inherent `Ulid::to_string()` and both `crockford::append_crockford_*` functions | `alloc` |
| Generation with a caller-supplied timestamp and RNG | `rand` |
| Generation with the system clock and thread-local RNG | `std` and `rand` |
| Serde serialization and deserialization | `serde` |
| `Ulid::offsetdatetime()` | `time` |
| `Ulid::datetime()` | `chrono` |
| CLI validation and generation | `std` for validation, plus `rand` for generation |

`std` includes `alloc`. The `time`, `chrono`, `rocket` and `schemars` features each enable `std`.

- The `chrono` integration now requires Chrono 0.4.34 or later. If you use `Utc::now()`, enable `clock` on your own `chrono` dependency.
- Upgrading directly from 2.0.0? If you supply an RNG or derive `JsonSchema`, use versions compatible with `rand` 0.10 and `schemars` 1, respectively. Both changed in [2.0.1].

#### Renamed methods

| 2.x | 3.0.0 |
| --- | --- |
| `increment()` | `wrapping_increment()` |
| `next_monotonic()` | `increment_or_generate()` |
| `next_monotonic_from_timestamp_with_rng()` | `increment_or_generate_from_timestamp_with_rng()` |
| `next_monotonic_from_timestamp_with_rng_and_postprocessor()` | `increment_or_generate_from_timestamp_with_rng_and_postprocessor()` |

`wrapping_increment()` keeps the timestamp fixed and wraps the random part to
zero on overflow, as `increment()` did. Use `checked_increment()` to detect overflow.

The `increment_or_generate` methods can return a smaller ULID on overflow or
clock rollback. For strictly increasing IDs, use the `next_strictly_monotonic`
methods. They keep their names and return `None` if the candidate, after any
postprocessing, is less than or equal to the previous ULID.

#### Monotonic ULID generation

**Check seeded RNGs even if your code still compiles.** When the timestamp
changes, the default monotonic methods now clear the highest random bit.
This can change the output for the same seed and leaves room for at least
2^79 increments at the new timestamp. Increments still use all 80 bits.

| Method (3.0.0 names) | Fresh random bits in 2.x | Fresh random bits in 3.0.0 |
| --- | ---: | ---: |
| `generate()` and `from_timestamp_with_rng()` | 80 | 80 |
| `increment_or_generate()` and its `_from_timestamp_with_rng` variant | 80 | 79 |
| `next_strictly_monotonic()` and its `_from_timestamp_with_rng` variant | 80 | 79 |
| Both `_and_postprocessor` variants with `None` as the postprocessor | 80 | 80 |

**2.x**

```rust
let next = Ulid::next_monotonic_from_timestamp_with_rng(previous, timestamp, &mut rng);
```

**3.0.0 with the new 79-bit default**

```rust
let next = Ulid::increment_or_generate_from_timestamp_with_rng(previous, timestamp, &mut rng);
```

**3.0.0 with the previous 80-bit behavior**

```rust
let next = Ulid::increment_or_generate_from_timestamp_with_rng_and_postprocessor(
    Some(previous),
    timestamp,
    &mut rng,
    None,
);
```

Wrap the previous ULID in `Some` and pass `None` as the postprocessor.
For strict ordering, use
`Ulid::next_strictly_monotonic_from_timestamp_with_rng_and_postprocessor`
with the same arguments. If you used the system-clock methods in 2.x, supply
Unix milliseconds and an RNG yourself to retain all 80 random bits.

#### Timestamp conversion

With the `time` feature, `Ulid::offsetdatetime()` now returns
`Result<time::OffsetDateTime, time::error::ComponentRange>`. Handle the error
or propagate it with `?` if the enclosing function supports it.

```rust
// 2.x
let datetime = ulid.offsetdatetime();

// 3.0.0
let datetime = ulid.offsetdatetime()?;
```

A valid ULID can represent dates through year 10889. Without `time/large-dates`,
`time` supports dates only through year 9999. With `chrono`, `Ulid::datetime()`
still covers the full ULID range.

#### Command-line interface

The default output of `-v` and `--verbose` changed from RFC 3339 to Unix
milliseconds.

**We recommend installing the CLI with the `chrono` feature** for consistent
human-readable UTC timestamps across the entire ULID range.

| Installation | Verbose timestamp output |
| --- | --- |
| `cargo install rusty_ulid --features chrono` (recommended) | RFC 3339 through year 9999, then expanded ISO 8601 with a signed five-digit year |
| `cargo install rusty_ulid` | Unix milliseconds |
| `cargo install rusty_ulid --features time` | RFC 3339 through year 9999, then Unix milliseconds |

When both features are enabled, `chrono` now takes precedence over `time`.
From a local checkout, `just install` enables `chrono`.

### Added

- Support heap-free `no_std` builds with default features disabled. Parsing, formatting with `Display`, conversions and timestamp extraction work with `core` alone. The optional `rand` and `serde` integrations also work without `std` or `alloc`.
- Add `Ulid::to_ascii()`, `crockford::encode_crockford_u128()` and `crockford::encode_crockford_u64_tuple()` for allocation-free `[u8; 26]` output.
- Add `Ulid::parse()`, `from_u128()`, `to_u128()`, `from_bytes()` and `to_bytes()` for compile-time parsing and binary conversions.
- Support constant evaluation of both Crockford parsers and encoders, `to_ascii()`, `timestamp()`, `with_random_msb_cleared()` and both increment methods without features. This also works for `datetime()` with `chrono` and `offsetdatetime()` with `time`.
- Add `Ulid::MIN` and `Ulid::MAX` for the smallest and largest ULIDs.
- Add `Ulid::generate_monotonic_seed()` and `with_random_msb_cleared()` to reserve space for at least 2^79 increments at a fixed timestamp. The new `checked_increment()` returns `None` on overflow.
- Convert to a Jiff 1.x timestamp with `Ulid::jiff_timestamp()` and the optional `jiff` feature, even without `std` or `alloc`. Out-of-range timestamps return `jiff::Error`.
- Check eight `no_std` configurations on `thumbv7em-none-eabi` in CI. Expand the [fuzz suite](fuzz/README.md) from three to six targets covering parsing, binary conversions, increments, monotonic generation and ordering.

### Changed

- Lower the minimum supported Rust version from 1.95 in 2.0.3 to 1.89.
- Read the system clock with `std::time::SystemTime` so generation no longer requires a date and time library.
- Format ULIDs and serialize human-readable values without allocating a temporary string.
- Optimize Crockford decoding, fixed-timestamp increments and the default postprocessor for monotonic generation. Tolerant parsing and public callback signatures are unchanged.

### Fixed

- Fix an integer overflow in `Ulid::offsetdatetime()` that could cause a panic or return an incorrect date for timestamps at or after `2554-07-21T23:34:33.710Z`.
- Fix both Crockford parsers on targets with 16-bit pointers. Certain Unicode characters could cause a panic or a spurious `DataTypeOverflow` error. Both parsers now return `InvalidChar` with the original character.

## [2.0.3] - 2026-12-26
### Changed
- `cargo update`
- `cargo update` in fuzz

## [2.0.2] - 2026-11-14
### Changed
- minimal Rust version is now 1.95
- `cargo update`

## [2.0.1] - 2026-07-18
### Changed
- `cargo update`
- criterion 0.8
- minimal Rust version is now 1.88
- schemars 1
- rand 0.10
- edition = “2024”

## [2.0.0] - 2023-01-28
### Added
- optional support for `schemars` and `rocket`. Thanks to [Rinat Shigapov](https://github.com/DXist) for the contribution!

### Changed
- minimal Rust version is now 1.60.0
- moved `doc-comment` to `[dev-dependencies]` by using `cfg(doctest)` (see [cfg(doctest) is stable and you should use it](https://blog.guillaume-gomez.fr/articles/2020-03-07+cfg%28doctest%29+is+stable+and+you+should+use+it))
- `cargo update`
- switched default dependency from `chrono` to `time`
- prefer `time` over `chrono` to obtain current time if both dependencies are enabled.
- added `#[must_use]` to `ulid.offsetdatetime()`.
- fix executable to work with either `chrono` or `time`.

### Removed
- `ulid-generation` and `ulid-generation-time` dependency sets

## [1.0.0] - 2022-01-22
### Added
- optionally use `time` instead of `chrono`. Thanks to [tyhi](https://github.com/tyhi) for the contribution!
### Changed
- minimum supported Rust version is now 1.56
- `cargo update`
- edition = “2021”

## [0.11.0] - 2021-07-04
### Changed
- minimum supported Rust version is now 1.41.0
- `cargo update`

## [0.10.1] - 2021-01-25
### Changed
- `cargo update`

### Removed
- dependency on `time 0.1` by disabling `oldclock` feature of `chrono` crate

## [0.10.0] - 2020-08-23
### Added
- support postprocessing of monotonic ULID values
    - `next_monotonic_from_timestamp_with_rng_and_postprocessor`
    - `next_strictly_monotonic_from_timestamp_with_rng_and_postrocessor`

### Changed
- `cargo update`
- Requires Rust 1.40 or later

## [0.9.3] - 2020-02-24
### Changed
- `cargo update`

### Fixed
- [`#![deny(warnings)]`](https://rust-unofficial.github.io/patterns/anti_patterns/deny-warnings.html) anti-pattern

## [0.9.2] - 2020-01-10
### Changed
- criterion 0.3
- `cargo update`

### Removed
- test of deprecated function result to fix build on 1.42-nightly

## [0.9.1] - 2019-08-17
### Added
- [Rust Safety Dance](https://github.com/rust-secure-code/safety-dance) link
- fuzzing

### Changed
- rand 0.7
- minor `Display` performance improvement

## [0.9.0] - 2019-04-25
### Added
- test code in `README.md` using [doc-comment](https://crates.io/crates/doc-comment)
- `impl TryFrom<&[u8]> for Ulid`
- [Miri](https://github.com/rust-lang/miri/) support

### Changed
- all dependencies are now optional but enabled by default

### Removed
- `Ulid::from_slice(&[u8])` in favor of `impl TryFrom<&[u8]> for Ulid`


## [0.8.0] - 2019-03-18
### Added
- `Ulid::from_slice(&[u8])`
- optional serde support

## [0.7.0] - 2018-12-07
### Changed
- edition = “2018”
- rand 0.6.1

## [0.6.1] - 2018-11-16
### Changed
- rand 0.6.0

## [0.6.0] - 2018-10-24
### Added
- derive `Copy` for `Ulid`.

### Changed
- renamed `Ulid::new()` to `Ulid::generate()`.
- renamed `new_ulid_string()` to `generate_ulid_string()`.
- renamed `new_ulid_bytes()` to `generate_ulid_bytes()`.

### Removed
- derive `Default` for `Ulid`.

## [0.5.0] - 2018-08-09
### Added
- support for monotonic ULID values. See `next_monotonic` and `next_strictly_monotonic`.

### Changed
- updated dependencies.

## [0.4.1] - 2018-07-02
### Changed
- `description()` of `DecodingError` is now returning deprecation message like Rust 1.27.

## [0.4.0] - 2018-05-23
### Added
- `append_crockford_u64_tuple` and `parse_crockford_u64_tuple`.

### Changed
- A `Ulid` is now using a private `(u64, u64)` instead of being a `u128`. This is a non-breaking change.
- Using `rand 0.5.0` dependency.
- `append_crockford_u128` appends exactly 26 characters.
- `parse_crockford_u128` requires exactly 26 characters.

### Removed
- `append_crockford_u64` and `parse_crockford_u64`.

### Fixed
- Performance regression. This version is faster than `0.2.0`, even with `rand 0.4.2`.

## [0.3.0] - 2018-05-12
### Added
- Conversion of `Ulid` to and from `u128`.
- `append_crockford_u128` and `parse_crockford_u128`.
- `parse()` quickstart example.
- Derived `Ord`, `Eq` and `Hash` traits for `Ulid`.
- Proper `rusty_ulid` executable functionality including example usage documentation.
- Apache-2.0 license. This crate is now dual-licensed.

### Changed
- A `Ulid` is now using an `u128` instead of being a `(u64, u64)`. This is a breaking change
  if you previously accessed the tuple elements directly.
- `DecodingError::InvalidChar` now contains a `char` instead of `Option<char>`.
- `append_crockford` was renamed to `append_crockford_u64`.
- `parse_crockford` was renamed to `parse_crockford_u64`.
- Panic message is now using proper ISO 8601 formatting for overflow datetime
  `+10889-08-02T05:31:50.655Z`.

### Removed
- `Copy` trait from `Ulid`.

## [0.2.1] - 2018-04-10
### Fixed
- Documentation test of `Ulid::from_timestamp_with_rng`.

## [0.2.0] - 2018-04-10
### Added
- This changelog.
- Some criterion benchmarks. Run the benchmarks by executing `cargo bench`.
- `DecodingError::DataTypeOverflow` that is used by `parse_crockford` and
  `Ulid::from_str` to indicate an overflow. Overflow means that the given string
  contains more bits than the respective data type could handle.

### Changed
- `parse_crockford` can now parse strings of length 13 if they don't cause an `u64`
  overflow. This means that `FZZZZZZZZZZZZ` can still be parsed but `G000000000000` will
  cause a `DecodingError::DataTypeOverflow`.  
  Strings of length 14 or more still result in `DecodingError::InvalidLength`.
- `Ulid::from_str` is now returning properly detecting timestamp overflows. This means
  that `7ZZZZZZZZZZZZZZZZZZZZZZZZZ` can still be parsed but `80000000000000000000000000`
  will cause a `DecodingError::DataTypeOverflow`.  
  Strings of length different than 26 still result in `DecodingError::InvalidLength`.
- `Ulid::from_timestamp_with_rng` will now panic if `timestamp` is bigger than
  `0xFFFF_FFFF_FFFF`.  
  This means that `Ulid::new()` will start to panic after `+10889-08-02T05:31:50.655Z`.  
  `#Y10889Bug`

## [0.1.0] - 2018-04-09
### Added
- Everything. This was the initial release.

[unreleased]: https://github.com/huxi/rusty_ulid/compare/3.0.0...HEAD
[3.0.0]: https://github.com/huxi/rusty_ulid/compare/2.0.3...3.0.0
[2.0.3]: https://github.com/huxi/rusty_ulid/compare/2.0.2...2.0.3
[2.0.2]: https://github.com/huxi/rusty_ulid/compare/2.0.1...2.0.2
[2.0.1]: https://github.com/huxi/rusty_ulid/compare/2.0.0...2.0.1
[2.0.0]: https://github.com/huxi/rusty_ulid/compare/1.0.0...2.0.0
[1.0.0]: https://github.com/huxi/rusty_ulid/compare/0.11.0...1.0.0
[0.11.0]: https://github.com/huxi/rusty_ulid/compare/0.10.1...0.11.0
[0.10.1]: https://github.com/huxi/rusty_ulid/compare/0.10.0...0.10.1
[0.10.0]: https://github.com/huxi/rusty_ulid/compare/0.9.3...0.10.0
[0.9.3]: https://github.com/huxi/rusty_ulid/compare/0.9.2...0.9.3
[0.9.2]: https://github.com/huxi/rusty_ulid/compare/0.9.1...0.9.2
[0.9.1]: https://github.com/huxi/rusty_ulid/compare/0.9.0...0.9.1
[0.9.0]: https://github.com/huxi/rusty_ulid/compare/0.8.0...0.9.0
[0.8.0]: https://github.com/huxi/rusty_ulid/compare/0.7.0...0.8.0
[0.7.0]: https://github.com/huxi/rusty_ulid/compare/0.6.1...0.7.0
[0.6.1]: https://github.com/huxi/rusty_ulid/compare/0.6.0...0.6.1
[0.6.0]: https://github.com/huxi/rusty_ulid/compare/0.5.0...0.6.0
[0.5.0]: https://github.com/huxi/rusty_ulid/compare/0.4.1...0.5.0
[0.4.1]: https://github.com/huxi/rusty_ulid/compare/0.4.0...0.4.1
[0.4.0]: https://github.com/huxi/rusty_ulid/compare/0.3.0...0.4.0
[0.3.0]: https://github.com/huxi/rusty_ulid/compare/0.2.1...0.3.0
[0.2.1]: https://github.com/huxi/rusty_ulid/compare/0.2.0...0.2.1
[0.2.0]: https://github.com/huxi/rusty_ulid/compare/0.1.0...0.2.0
[0.1.0]: https://github.com/huxi/rusty_ulid/compare/init...0.1.0
