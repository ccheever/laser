#!/bin/bash
set -eu
mkdir -p "$d/layout" "$d/text" "$d/src"
cd "$d"
for crate in layout/api layout/unit text/engine text/tables text/balance text/typeset; do
    mkdir -p "$crate"
    cp -R "$RUST_TREE/$crate/." "$crate/"
    diff -qr "$RUST_TREE/$crate" "$crate"
done
cat >Cargo.toml <<TOML
[workspace]
members = ["layout/api","layout/unit","text/engine","text/tables","text/balance","text/typeset"]
resolver = "2"
[workspace.package]
edition = "2021"
version = "0.1.0"
license = "MIT"
[package]
name = "$1-oracle"
version.workspace = true
edition.workspace = true
[dependencies]
exact-layout = {path="layout/api"}
exact-layout-unit = {path="layout/unit"}
exact-text = {path="text/engine"}
exact-text-balance = {path="text/balance"}
exact-text-typeset = {path="text/typeset"}
TOML
cp "$src/oracle/main.rs" src/main.rs
cp "$src/oracle/Cargo.lock" .
cargo test --offline --locked --release -p exact-text-"$1"
