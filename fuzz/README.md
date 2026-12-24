# Fuzzing

## Install

Install [cargo-fuzz](https://github.com/rust-fuzz/cargo-fuzz).

Documentation can be found in the [Rust Fuzz Book](https://rust-fuzz.github.io/book/cargo-fuzz.html).

```shell
cargo install -f cargo-fuzz
```

## Run

Fuzzing currently requires the nightly toolchain.

Three fuzz targets are defined in the `fuzz_target` directory:

- `fuzz_from_byte_array.rs`
- `fuzz_from_byte_slice.rs`
- `fuzz_from_str.rs`

Start fuzzing like this:

```shell
cargo +nightly fuzz run fuzz_from_byte_array
cargo +nightly fuzz run fuzz_from_byte_slice
cargo +nightly fuzz run fuzz_from_str
```
