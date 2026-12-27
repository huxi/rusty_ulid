# performs a build with the default toolchain
default: (build "")

# Install the CLI with human-readable UTC timestamps in verbose mode
install:
    cargo install --path . --features chrono

# performs a build with the given toolchain
build toolchain *FLAGS:
    cargo {{ toolchain }} --version
    cargo {{ toolchain }} clean {{FLAGS}}
    cargo {{ toolchain }} build {{FLAGS}}
    cargo {{ toolchain }} clippy {{FLAGS}} --all-targets --all-features -- -D warnings
    cargo {{ toolchain }} fmt --all -- --check
    RUSTDOCFLAGS="-D warnings" cargo {{ toolchain }} doc {{FLAGS}} --no-deps
    RUSTDOCFLAGS="-D warnings" cargo {{ toolchain }} doc {{FLAGS}} --no-deps --all-features
    cargo {{ toolchain }} test {{FLAGS}}
    cargo {{ toolchain }} test {{FLAGS}} --no-default-features
    cargo {{ toolchain }} test {{FLAGS}} --no-default-features --features "alloc"
    cargo {{ toolchain }} test {{FLAGS}} --no-default-features --features "std"
    cargo {{ toolchain }} test {{FLAGS}} --features "time serde"
    cargo {{ toolchain }} test {{FLAGS}} --all-features
    cargo {{ toolchain }} test {{FLAGS}} --no-default-features --features "rand"
    cargo {{ toolchain }} test {{FLAGS}} --no-default-features --features "chrono"
    cargo {{ toolchain }} test {{FLAGS}} --no-default-features --features "time"
    cargo {{ toolchain }} test {{FLAGS}} --no-default-features --features "jiff"
    cargo {{ toolchain }} test {{FLAGS}} --no-default-features --features "serde"
    cargo {{ toolchain }} test {{FLAGS}} --no-default-features --features "schemars"
    cargo {{ toolchain }} test {{FLAGS}} --no-default-features --features "rocket"
    cargo {{ toolchain }} test {{FLAGS}} --no-default-features --features "chrono rand serde"

# perform a build for every supported toolchain
all *FLAGS:
    just build "+1.89" {{FLAGS}}
    just build "+stable" {{FLAGS}}
    just build "+beta" {{FLAGS}}
    just build "+nightly" {{FLAGS}}

# perform a build using Minimum Supported Rust Version toolchain
msrv *FLAGS:
    just build "+1.89" {{FLAGS}}
