# svd2rust-example

An example UART driver, built with [`svd2rust`].

We fed [`sample.svd`](./sample.svd) into `svd2rust` version 0.37.1, to generate:

* [`src/lib.rs`](./src/lib.rs)
* [`build.rs`](./build.rs)
* [`device.x`](./device.x)

The [`sample.svd`](./sample.svd) and [`Cargo.toml`](./Cargo.toml) file were hand-written.

[`svd2rust`]: https://crates.io/crates/svd2rust
