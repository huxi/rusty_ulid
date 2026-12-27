# Fuzzing

## Install

Use a nightly Rust toolchain and [cargo-fuzz](https://github.com/rust-fuzz/cargo-fuzz).
See the [Rust Fuzz Book](https://rust-fuzz.github.io/book/cargo-fuzz.html) for setup details.

```shell
rustup toolchain install nightly
cargo install cargo-fuzz
```

## Targets

The six targets in [`fuzz_targets/`](fuzz_targets/) check the following properties.

| Target | Checks |
| --- | --- |
| [`fuzz_from_str`](fuzz_targets/fuzz_from_str.rs) | Compares all four parsing entry points with an independent character-based `u128` decoder for valid UTF-8. Checks aliases, exact errors and their precedence, and canonical text round trips. |
| [`fuzz_from_byte_array`](fuzz_targets/fuzz_from_byte_array.rs) | Checks big-endian conversions, timestamp extraction and both Crockford encoders against an independent `u128` encoder. Parses the resulting text back into a ULID. |
| [`fuzz_from_byte_slice`](fuzz_targets/fuzz_from_byte_slice.rs) | Requires exactly 16 bytes, preserves their contents and expects `InvalidLength` for every other length. |
| [`fuzz_increment`](fuzz_targets/fuzz_increment.rs) | Compares `wrapping_increment()` and `checked_increment()` with 80-bit arithmetic at a fixed timestamp. Forces a carry across the two `u64` halves and a full overflow on every input. |
| [`fuzz_monotonic`](fuzz_targets/fuzz_monotonic.rs) | Checks initialization, equal timestamps, clock changes, overflow, the highest random bit, RNG consumption, callback invocation and strict ordering after postprocessing. |
| [`fuzz_ordering`](fuzz_targets/fuzz_ordering.rs) | Compares ULID, integer, ASCII and string ordering with big-endian byte ordering. Also checks pairs with a shared prefix of 1 to 16 bytes. |

`fuzz_monotonic` derives the previous ULID, the `SmallRng` seed and the
postprocessor result from the input. Each variant starts with the same RNG
state. The target uses explicit timestamps and never reads the system clock.

## Run

From the repository root, run all six targets for a bounded number of iterations.

```shell
(
    set -e
    for target in fuzz_from_str fuzz_from_byte_array fuzz_from_byte_slice \
                  fuzz_increment fuzz_monotonic fuzz_ordering
    do
        cargo +nightly fuzz run "$target" -- -runs=100000
    done
)
```

For a longer run, omit the iteration limit. Stop with Ctrl+C.

```shell
cargo +nightly fuzz run fuzz_monotonic
```

Each target keeps its corpus in `fuzz/corpus/<target>/`. If a run fails,
use the artifact path printed by libFuzzer to replay the input with the same
target. For example, replace `crash-<hash>` with the actual file name.

```shell
cargo +nightly fuzz run fuzz_monotonic 'fuzz/artifacts/fuzz_monotonic/crash-<hash>'
```
