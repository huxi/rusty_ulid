# rusty_ulid

[![Build Status](https://github.com/huxi/rusty_ulid/actions/workflows/rust.yml/badge.svg)](https://github.com/huxi/rusty_ulid/actions/workflows/rust.yml)
[![codecov](https://codecov.io/gh/huxi/rusty_ulid/branch/main/graph/badge.svg)](https://app.codecov.io/gh/huxi/rusty_ulid)
[![Crates.io](https://img.shields.io/crates/v/rusty_ulid.svg)](https://crates.io/crates/rusty_ulid)
[![docs.rs](https://docs.rs/rusty_ulid/badge.svg)](https://docs.rs/rusty_ulid)
[![dependency status](https://deps.rs/repo/github/huxi/rusty_ulid/status.svg)](https://deps.rs/repo/github/huxi/rusty_ulid)
[![Safety Dance](https://img.shields.io/badge/unsafe-forbidden-success.svg)](https://github.com/rust-secure-code/safety-dance/)

This is a Rust implementation of the [ULID][ulid] Universally Unique Lexicographically Sortable Identifiers.

This crate works with **Rust 1.89 or later**.

Take a look at the [changelog][changelog] for a detailed list of all changes.

## Features
- Heap-free `no_std` support, including parsing, formatting and optional Serde support.
- lenient parsing of ULID strings as specified in [Crockford Base32 Encoding][crockford].
- straight-forward creation of string and binary ULIDs.
- monotonic ULIDs that follow the system clock or share a fixed timestamp.
- conversion from `&[u8]`.
- conversion to and from `[u8; 16]`.
- conversion to and from `(u64, u64)`.
- conversion to and from `u128`.
- optional [serde](https://crates.io/crates/serde) support for both human-readable and binary encoding.
- optional timestamp conversions with [chrono](https://crates.io/crates/chrono), [time](https://crates.io/crates/time) or [Jiff](https://crates.io/crates/jiff).
- optional [rocket](https://crates.io/crates/rocket) path/query parameter and form value parsing support.
- optional [schemars](https://crates.io/crates/schemars) `JsonSchema` trait impl for `Ulid`.

## Quickstart

```toml
[dependencies]
rusty_ulid = "3"
```

The default features, `std` and `rand`, let you generate, parse and format ULIDs.

```rust
use rusty_ulid::generate_ulid_string;
use rusty_ulid::generate_ulid_bytes;

// Generate a ULID string
let ulid_string: String = generate_ulid_string();
assert_eq!(ulid_string.len(), 26);

// Generate ULID bytes
let ulid_bytes: [u8; 16] = generate_ulid_bytes();
assert_eq!(ulid_bytes.len(), 16);
```

```rust
use std::str::FromStr;
use rusty_ulid::Ulid;

// Generate a ULID
let ulid = Ulid::generate();

// Generate a string for a ULID
let ulid_string = ulid.to_string();

// Create ULID from a string
let result = Ulid::from_str(&ulid_string);

assert_eq!(Ok(ulid), result);
```

## Compile-time operations

Use `Ulid::parse()` to define a ULID from a string literal. It accepts the
same input as `text.parse::<Ulid>()` and requires no features. With the
following pattern, an invalid literal causes a compile-time error.

```rust
use rusty_ulid::Ulid;

const ID: Ulid = match Ulid::parse("01CAT3X5Y5G9A62FH1FA6T9GVR") {
    Ok(id) => id,
    Err(_) => panic!("Invalid ULID literal"),
};
const TIMESTAMP_MS: u64 = ID.timestamp();

assert_eq!(TIMESTAMP_MS, 1_523_442_423_749);
```

Both `crockford::parse_crockford_u128()` and
`crockford::parse_crockford_u64_tuple()` also work in constant expressions.

Use `from_u128()` and `to_u128()` for integers, or `from_bytes()` and
`to_bytes()` for 16-byte arrays in network byte order (big-endian).
All four work without any features. For slices of unknown length,
`Ulid::try_from(slice)` checks that the input contains exactly 16 bytes.

```rust
use rusty_ulid::Ulid;

const ID: Ulid = Ulid::from_u128(0x0123_4567_89AB_CDEF_FEDC_BA98_7654_3210);
const BYTES: [u8; 16] = ID.to_bytes();
const VALUE: u128 = Ulid::from_bytes(BYTES).to_u128();

assert_eq!(BYTES, VALUE.to_be_bytes());
assert_eq!(ID.timestamp(), 0x0123_4567_89AB);
```

You can extract timestamps, clear the highest random bit, increment ULIDs
with or without overflow checking, and encode them as ASCII at compile time.
These operations and both Crockford encoders work without any features.

```rust
use rusty_ulid::Ulid;

const MAX_TIMESTAMP: u64 = Ulid::MAX.timestamp();
const MAX_ASCII: [u8; 26] = Ulid::MAX.to_ascii();

assert_eq!(MAX_TIMESTAMP, (1_u64 << 48) - 1);
assert_eq!(MAX_ASCII, *b"7ZZZZZZZZZZZZZZZZZZZZZZZZZ");
```

With the corresponding features enabled, `datetime()` (Chrono 0.4.34 or later)
and `offsetdatetime()` (time) also work in constant expressions.

## Monotonic ULIDs

Each call to `Ulid::generate()` draws fresh random bits. ULIDs generated in the
same millisecond can therefore sort in a different order from their creation order.
For an ordered sequence, keep the latest ULID and use it to generate the next one.

### Generating a batch with a fixed timestamp

If every ULID in a batch should record when the batch started, call
`Ulid::generate_monotonic_seed()` once. Use the seed as the first ID and call
`wrapping_increment()` on the latest ID to get the next one. This keeps the
timestamp fixed even if the batch takes several milliseconds and avoids
further clock reads and random number generation.

```rust
use rusty_ulid::Ulid;

let first = Ulid::generate_monotonic_seed();
let mut ids = [first; 1_000];
for i in 1..ids.len() {
    ids[i] = ids[i - 1].wrapping_increment();
}

assert!(ids.windows(2).all(|pair| pair[0] < pair[1]));
assert!(ids.iter().all(|id| id.timestamp() == first.timestamp()));
```

The seed leaves room for at least 2^79 increments before the random part wraps
to zero. IDs increase strictly until then. To detect overflow, use
`checked_increment()`. It returns `None` when the random part is already at
its maximum, regardless of the timestamp. Independently seeded batches have
no guaranteed ordering relative to one another.

### Following the system clock

Start a sequence with `Ulid::generate_monotonic_seed()`. To read the system
clock for each subsequent ULID, choose the behavior you need.

- `Ulid::next_strictly_monotonic(previous_ulid)` returns `Some(ulid)` only if
  the new ULID is greater than the previous one. It returns `None` on overflow
  or if the clock moves backwards.
- `Ulid::increment_or_generate(previous_ulid)` increments the random part
  within the same millisecond and generates a new ULID when the timestamp
  changes. It wraps the random part to zero on overflow and returns a smaller
  ULID if the clock moves backwards.

Both methods and their `_from_timestamp_with_rng` variants clear the highest
random bit whenever the timestamp changes, just as the initial seed does.
This leaves room for at least 2^79 increments per timestamp. At the same
timestamp, increments use all 80 bits.

To keep all 80 random bits when the timestamp changes, supply the timestamp
and RNG yourself and pass `None` as the postprocessor to
`Ulid::increment_or_generate_from_timestamp_with_rng_and_postprocessor()` or
`Ulid::next_strictly_monotonic_from_timestamp_with_rng_and_postprocessor()`.
The strict variant compares the final ULID with the previous one after any
postprocessing and returns `None` unless the new ULID is greater.

## Benchmark

Run the benchmarks by executing `cargo bench`.

## Choosing the right optional features

Starting with version 3.0.0, only `std` and `rand` are enabled by default.
`Ulid::generate()` reads the system clock directly using `std::time::SystemTime`.
`Ulid::timestamp()` returns Unix milliseconds without a date and time library.

When upgrading from 2.x, enable `serde` for serialization and deserialization
and `time` for `Ulid::offsetdatetime()`. The following configuration keeps both integrations.

```toml
[dependencies]
rusty_ulid = { version = "3", features = ["time", "serde"] }
```

In 3.0.0, `Ulid::offsetdatetime()` returns a `Result`. Use
`let datetime = ulid.offsetdatetime()?;` to propagate `time::error::ComponentRange`
or handle the error explicitly. A valid ULID can represent dates in the year
10889. By default, `time` only supports dates through the year 9999.

### Using rusty_ulid without the standard library

```toml
[dependencies]
rusty_ulid = { version = "3", default-features = false }
```

This configuration requires neither a heap nor external runtime dependencies.
It supports parsing, comparison, timestamp extraction, binary conversions,
`wrapping_increment()`, `checked_increment()`, `Display` and fixed-size Crockford Base32 encoding.

```rust
use rusty_ulid::Ulid;

let ulid = Ulid::parse("01ARZ3NDEKTSV4RRFFQ69G5FAV").unwrap();
let ascii: [u8; 26] = ulid.to_ascii();
assert_eq!(&ascii, b"01ARZ3NDEKTSV4RRFFQ69G5FAV");
```

### Feature reference

| Feature | What it enables |
| --- | --- |
| `alloc` | The inherent `Ulid::to_string()` and both `append_crockford_*` functions. Requires an allocator when used. |
| `rand` (default) | Generation and monotonic generation with a caller-supplied timestamp and RNG, even without `alloc`. |
| `serde` | Human-readable strings and binary bytes. The ULID implementation needs no heap. Check that your chosen format also supports `no_std`. |
| `std` (default) | Includes `alloc` and enables the CLI. With `rand`, enables generation using `std::time::SystemTime` and the thread-local RNG. |
| `jiff` | Enables `Ulid::jiff_timestamp()` with Jiff 1.x, even without `std` or `alloc`. |
| `time`, `chrono` | Each enables `std` and its respective timestamp conversion (`Ulid::offsetdatetime()` or `Ulid::datetime()`). |
| `rocket`, `schemars` | Each enables `std` and its respective integration. |

When migrating from 2.x with default features disabled, enable `alloc` to
keep the owned string APIs or use `Ulid::to_ascii()`, `crockford::encode_crockford_u128`
and `crockford::encode_crockford_u64_tuple` for fixed-size output.
Enable `std` for the CLI, including validation without ULID generation.

### Converting a ULID to a Chrono timestamp

Enable `chrono` to use `Ulid::datetime()`. Parsing the ULID itself requires no features.

```toml
[dependencies]
rusty_ulid = { version = "3", features = ["chrono"] }
```

```rust
use rusty_ulid::Ulid;

let ulid: Ulid = "01CAT3X5Y5G9A62FH1FA6T9GVR".parse().unwrap();
assert_eq!(ulid.datetime().to_string(), "2018-04-11 10:27:03.749 UTC");
```

### Converting a ULID to a Jiff timestamp

Enable the `jiff` feature to convert a ULID's timestamp without reading the
system clock. For a heap-free build, disable the default features and enable
only `jiff`. The conversion preserves milliseconds and returns a `jiff::Error`
if the ULID represents an instant after `jiff::Timestamp::MAX`.

On targets without pointer-sized atomic compare-and-swap, the application must
configure a suitable [portable-atomic fallback](https://docs.rs/portable-atomic/latest/portable_atomic/#optional-featurescfgs)
for Jiff.

```toml
[dependencies]
rusty_ulid = { version = "3", default-features = false, features = ["jiff"] }
```

```rust
use rusty_ulid::Ulid;

let ulid: Ulid = "01CAH7NXGRDJNE9B1NY7PQGYV7".parse().unwrap();
let timestamp = ulid.jiff_timestamp().unwrap();
assert_eq!(timestamp.as_millisecond(), 1_523_144_390_168);
```

## Executable

For human-readable UTC timestamps in verbose mode, we recommend installing
the CLI with the `chrono` feature.

```sh
cargo install rusty_ulid --features chrono
```

From a local checkout, run `just install` or `cargo install --path . --features chrono`.
The examples below use this configuration.

With `chrono`, every valid ULID has a human-readable UTC timestamp. Dates
through the year 9999 follow RFC 3339. Later dates use an expanded ISO 8601
representation with a signed five-digit year, as in `+10889-08-02T05:31:50.655Z`
for the largest ULID.

With the default features alone (`cargo install rusty_ulid`), verbose mode prints
Unix milliseconds. If both `chrono` and `time` are enabled, the CLI uses `chrono`.
With `time` alone, it prints RFC 3339 timestamps and falls back to Unix
milliseconds if conversion or formatting fails, including for years beyond 9999.

### `rusty_ulid` usage examples

Just calling the executable generates a ULID.

```console
$ rusty_ulid
01CB2EM1J4EMBWRBJK877TM17S
```

Calling the executable with `-v` or `--verbose` generates a ULID and prints
its timestamp. With `chrono`, the output includes milliseconds and a trailing
`Z` for UTC.

```console
$ rusty_ulid -v
01CB2EMMMV8P51SCR9ZH8K64CX
2018-04-14T16:08:33.691Z

```

Calling the executable with any number of ULIDs checks them for validity and returns `0` if they are all fine...

```console
$ rusty_ulid 01CB2EM1J4EMBWRBJK877TM17S 01CB2EMMMV8P51SCR9ZH8K64CX
$ echo $?
0
```

... or `1` if any given value is invalid, printing the invalid values to `err`.

```console
$ rusty_ulid 01CB2EM1J4EMBWRBJK877TM17S foo 01CB2EMMMV8P51SCR9ZH8K64CX
Invalid ULID strings: ["foo"]
$ echo $?
1
```

In addition to that, `-v` or `--verbose` will print the ULIDs with their respective timestamp.

```console
$ rusty_ulid -v 01CB2EM1J4EMBWRBJK877TM17S foo 01CB2EMMMV8P51SCR9ZH8K64CX
01CB2EM1J4EMBWRBJK877TM17S
2018-04-14T16:08:14.148Z

01CB2EMMMV8P51SCR9ZH8K64CX
2018-04-14T16:08:33.691Z

Invalid ULID strings: ["foo"]

$ echo $?
1
```

Executing `rusty_ulid -h` will print the help.

## License

Licensed under either of

 * Apache License, Version 2.0, ([LICENSE-APACHE](LICENSE-APACHE) or https://www.apache.org/licenses/LICENSE-2.0)
 * MIT license ([LICENSE-MIT](LICENSE-MIT) or https://opensource.org/license/MIT)

at your option.

### Licensing

Unless you explicitly state otherwise, any contribution intentionally submitted
for inclusion in the work by you, as defined in the Apache-2.0 license, shall be
dual licensed as above, without any additional terms or conditions.


[ulid]: https://github.com/ulid/spec
[crockford]: https://www.crockford.com/base32.html
[changelog]: https://github.com/huxi/rusty_ulid/blob/main/CHANGELOG.md
