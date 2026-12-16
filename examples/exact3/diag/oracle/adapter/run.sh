if [ -n "${CHECK_ENV:-}" ]; then source "$CHECK_ENV"; fi
source oracle/env.sh
unset EXACT_BLESS
python3 oracle/observe.py "$s/abi/port.rs" "$s/probe.rs"
export PROBE_ANSWERS="$s/adapter.answers"
export BINDINGS="$s/probe.rs" CARGO_NET_OFFLINE=true
ref="$RUST_TREE"
dir=$(mktemp -d "$s/workspace.XXXXXX")
mkdir "$dir/cli"
cp -R "$ref/diag" "$ref/Cargo.lock" "$dir/"
cp -R "$ref/cli/op" "$dir/cli"
python3 oracle/adapter/prepare.py "$dir"
export DG_BUILDER="$dir/builder"
probe="$PWD/oracle/adapter/build_checks.py"
cd "$dir"
printf '[workspace]\nresolver="2"\nmembers=["diag","cli/op"]\n' > Cargo.toml
sed -n '/^\[workspace.package\]/,/^$/p' "$ref/Cargo.toml" >> Cargo.toml
export RUSTFLAGS="-L native=$s -l static=port"
cargo metadata --offline --format-version 1 > "$s/adapter-meta.json"
cargo test --jobs 1 --offline --locked --no-fail-fast -p exact-diag -p exact-op
python3 "$probe" "$dir" "$s"
