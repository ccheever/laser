if [ -n "${CHECK_ENV:-}" ]; then source "$CHECK_ENV"; fi
source oracle/env.sh
unset EXACT_BLESS
export BINDINGS="$s/abi/port.rs" CARGO_NET_OFFLINE=true
ref="$RUST_TREE"
dir=$(mktemp -d "$s/workspace.XXXXXX")
mkdir "$dir/cli"
cp -R "$ref/diag" "$ref/Cargo.lock" "$dir/"
cp -R "$ref/cli/op" "$dir/cli"
python3 oracle/adapter/prepare.py "$dir"
cd "$dir"
printf '[workspace]\nresolver="2"\nmembers=["diag","cli/op"]\n' > Cargo.toml
sed -n '/^\[workspace.package\]/,/^$/p' "$ref/Cargo.toml" >> Cargo.toml
export RUSTFLAGS="-L native=$s -l static=port"
cargo metadata --offline --format-version 1 > "$s/adapter-meta.json"
cargo test --jobs 1 --offline --locked --no-fail-fast -p exact-diag -p exact-op
