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

## Releases (manual)

```sh
gh workflow run release -R Linefold/linefold-insights -f version=0.1.0                  # build 5 platforms, pack, npx test
gh workflow run release -R Linefold/linefold-insights -f version=0.1.0 -f publish=true  # …and publish on npm
```

Bump `version` in Cargo.toml first. To test the npm packages locally: `node npm/pack.mjs 0.1.0 <dir with darwin-arm64/linefold-insights> dist`.

## Changing what counts as the same mistake

`signature()` in `src/scan.rs` decides it. When you change what it returns, bump `INDEX_VERSION` in `src/store.rs`, so
existing indexes are read again. Then add a case to the tests.

## License

By contributing, you agree that your contributions are dual-licensed under MIT and Apache-2.0, as the project is.
