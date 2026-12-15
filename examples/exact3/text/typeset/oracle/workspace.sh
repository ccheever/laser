#!/bin/bash
set -eu
source "${LANE_ROOT:?}/lane-env.sh"
d="$LANE_ROOT/scratch/$1"
mkdir -p "$d/layout" "$d/text" "$d/src"
cd "$d"
for crate in layout/api layout/unit text/engine text/tables text/balance text/typeset; do
    if [ ! -d "$crate" ]; then cp -R "$LANE_ROOT/rust/$crate" "$crate"; fi
    diff -qr "$LANE_ROOT/rust/$crate" "$crate"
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
cp "$LANE_ROOT/laser/examples/exact3/text/$1/oracle/main.rs" src/main.rs
cp "$LANE_ROOT/laser/examples/exact3/text/$1/oracle/Cargo.lock" .
cargo test --offline --locked --release -p exact-text-"$1"
