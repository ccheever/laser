source "$(dirname "$0")/env.sh"
# Separate package keeps the oracle-only serde imports out of the adapter.
mkdir -p "$S/ref/generated/src"
cp oracle/snapshot.rs "$S/ref/generated/src/"
cp oracle/generated.rs "$S/ref/generated/src/main.rs"
sed -e 's/check-model-json/generated-model/g' -e '/^serde_json=/a\
serde={version="1",default-features=false,features=["alloc"]}
' oracle/json.toml >"$S/ref/generated/Cargo.toml"
sed -e 's/check-model-json/generated-model/g' -e '/^ "exact-model",/a\
 "serde",
' oracle/json.lock >"$S/ref/generated/Cargo.lock"
cargo rustc --offline --locked --release --manifest-path "$S/ref/generated/Cargo.toml" -- -C "link-arg=$S/model.o"
"$CARGO_TARGET_DIR/release/generated-model"
