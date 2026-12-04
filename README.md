# rust-series

Companion code for a YouTube series that teaches Rust to developers who already know **Go, Java, JavaScript or Python**. It goes from Hello World all the way to building and deploying microservices. Every episode compares Rust with the languages you already know, and every project here compiles, passes `cargo clippy` and is tested.

## Follow along

```sh
git clone https://github.com/danny-oneal/rust-series.git
cd rust-series
git checkout ep01-start   # the code as the episode begins
git checkout ep01-end     # the finished code from the episode
cargo run -p greet -- Ada
```

Every episode has an `epNN-end` tag. Episodes that build on an earlier one also have an `epNN-start` tag. Run any episode's tool with `cargo run -p <package>`, and its tests with `cargo test -p <package>`.

## Episodes

| Ep | Topic | Folder | Video |
|---|---|---|---|
| T1 | Rust for Python Developers: What's Actually Different | [`tentpoles/t01-rust-for-python`](tentpoles/t01-rust-for-python) | soon |
| 1 | Hello World, Cargo and the toolchain | [`phase-1/ep01-hello-cargo`](phase-1/ep01-hello-cargo) | soon |
| 2 | Variables, types and mutability | [`phase-1/ep02-variables`](phase-1/ep02-variables) | soon |
| 3 | Ownership | [`phase-1/ep03-ownership`](phase-1/ep03-ownership) | soon |

## License

Licensed under either of [Apache License, Version 2.0](LICENSE-APACHE) or [MIT license](LICENSE-MIT), at your option.
