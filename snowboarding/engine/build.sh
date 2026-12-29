#!/bin/sh
# Builds ../ride.wasm. Needs Rust with the browser target (rustup target add wasm32-unknown-unknown). wasm-opt makes it a little smaller, but is optional.
cd "$(dirname "$0")" || exit 1
RUSTFLAGS="-C target-feature=+simd128,+bulk-memory,+nontrapping-fptoint -C link-arg=--initial-memory=33554432 -C link-arg=-zstack-size=262144" ${CARGO:-cargo} build --release --lib --target wasm32-unknown-unknown --target-dir "${TARGET:-target}" || exit 1
out=$(ls -t "${TARGET:-target}"/wasm32-unknown-unknown/release/ride.wasm | head -1)
wasm-opt -O3 --enable-simd --enable-bulk-memory --enable-nontrapping-float-to-int "$out" -o ../ride.wasm 2>/dev/null || cp "$out" ../ride.wasm
ls -l ../ride.wasm
