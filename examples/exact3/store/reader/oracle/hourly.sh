set -euo pipefail
here=$PWD
source oracle/workspace.sh hourly
export CARGO_TARGET_DIR="$S/hourly-target"
mkdir -p kchecks/src
cp "$S/full/full.rs" kchecks/src/lib.rs
printf '[package]\nname="kchecks"\nversion="0.1.0"\nedition="2021"\n' >kchecks/Cargo.toml
printf 'fn main(){println!("cargo:rustc-link-search=native=%s");println!("cargo:rustc-link-lib=static=full");}\n' "$S" > kchecks/build.rs
awk '{print} /^\[dependencies\]/ {print "kchecks={path=\"../kchecks\"}"}' reader/Cargo.toml >reader/Cargo.toml.new
mv reader/Cargo.toml.new reader/Cargo.toml
cp "$here/oracle/adapter/read.rs" reader/src/adapter.rs
# Stream every vector across the native interface as it is produced.
cat >>reader/src/lib.rs <<'RS'
#[cfg(test)]
mod adapter;
#[cfg(test)]
fn simultaneous(files:&Files)->Outcome{
    let oracle=read(files);
    let actual=adapter::read(files);
    assert_eq!(oracle,actual);
    actual
}
RS
for file in reader/src/compare_tests.rs; do
    sed 's/{read, read_seeded,/{simultaneous as read, read_seeded,/' "$file" >"$file.new"
    mv "$file.new" "$file"
done
cargo generate-lockfile --offline
cargo test --offline --locked --release -p exact-store-reader --lib hourly_ -- --ignored --test-threads=1 --nocapture
