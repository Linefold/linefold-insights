# Contributing

Thanks for helping. Bug reports with a small reproduction are the most useful thing you can send. For a wrong or missing
finding, include the error text (with anything private redacted) and which agent produced it.

## Build and test

You need Rust (stable).

```sh
cargo test                  # signatures and both session parsers
cargo build --release       # target/release/linefold-insights
./target/release/linefold-insights
```

The index lives in `~/.linefold-insights/`. Delete it to make the next run a first run.

## Changing what counts as the same mistake

`signature()` in `src/scan.rs` decides it. When you change what it returns, bump `INDEX_VERSION` in `src/store.rs`, so
existing indexes are read again. Then add a case to the tests.

## License

By contributing, you agree that your contributions are dual-licensed under MIT and Apache-2.0, as the project is.
