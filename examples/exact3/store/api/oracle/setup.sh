cd "$S"
mkdir -p reference/store reference/game
for crate in store/api store/files store/memory game/durable; do
    mkdir -p "reference/$crate"
    cp -Rp "$RUST_TREE/$crate/." "reference/$crate/"
done
cd reference
cat >Cargo.toml <<'TOML'
[workspace]
members = ["store/api","store/files","store/memory","game/durable"]
resolver = "2"
[workspace.package]
edition = "2021"
version = "0.1.0"
license = "MIT"
[profile.release]
codegen-units = 1
overflow-checks = true
TOML
cargo generate-lockfile --offline
cargo test --workspace --offline --locked
for profile in debug release; do
    options=(--message-format=json)
    if [ "$profile" = release ]; then options+=(--release); fi
    cargo build --workspace --offline --locked "${options[@]}" >"$S/$profile-artifacts.jsonl"
    python3 "$common/artifacts.py" "$S/$profile-artifacts.jsonl" >"$S/$profile-args"
done
cd "$S"
