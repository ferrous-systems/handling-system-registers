#!/bin/sh
svd2rust -i sample.svd
mv lib.rs src/lib.rs
cargo fmt

