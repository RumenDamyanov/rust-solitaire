# Contributing to rust-solitaire

## Code of Conduct

This project follows the [Code of Conduct](CODE_OF_CONDUCT.md).

## Setup

Install stable Rust 1.85 or newer from [rustup.rs](https://rustup.rs/).

```bash
git clone https://github.com/RumenDamyanov/rust-solitaire.git
cd rust-solitaire
cargo test
```

## Checks

```bash
cargo fmt --all -- --check
cargo clippy --all-targets --all-features -- -D warnings
cargo test
cargo audit
```

## Pull requests

Branch from `master`. Use a conventional commit message (`feat`, `fix`, `chore`, `docs`, `test`, or `ci`). The pull request should say which Klondike behavior changed and how you tested it.

Publishing a GitHub release whose tag matches `Cargo.toml` publishes that version to crates.io.
