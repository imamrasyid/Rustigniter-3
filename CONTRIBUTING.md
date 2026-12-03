# Contributing to Rustigniter 3 (`codeigniter-rs`)

Thank you for your interest in contributing to **Rustigniter 3**, a faithful Rust-native port of CodeIgniter 3!

## Development Setup

1. Install the latest stable Rust toolchain (`rustup`).
2. Clone the repository and run the test suite:
   ```sh
   cargo test --all-targets
   ```

## Quality Checks

Before opening a Pull Request, please ensure all checks pass:

```sh
cargo fmt --all -- --check
cargo clippy --all-targets --all-features -- -D warnings
cargo test --all-targets
```

## Guidelines

- Keep CodeIgniter 3 naming, conventions, and semantics recognizable while writing idiomatic, safe Rust.
- Add unit tests for new helpers, libraries, or database driver features.
- Avoid `unwrap()` in library/runtime code paths; return `Result` with descriptive errors.
