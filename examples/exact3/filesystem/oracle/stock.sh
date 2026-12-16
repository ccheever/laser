set -eu
bash oracle/prepare.sh
cd "$TMPDIR/overlay"
rm -f filesystem/build.rs filesystem/src/{cli,testing,host}.rs
rm -f filesystem/examples/challenge.rs
cp "$RUST_TREE/filesystem/src/"*.rs filesystem/src/
TMPDIR="$FS_FIXTURES" cargo test --offline --locked -p contract --no-fail-fast -- --test-threads=2
