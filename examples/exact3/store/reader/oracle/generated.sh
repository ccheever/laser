# Rust and K read the same generated stores in one process (oracle/generated/*.rs).
# GEN_IMAGES sets the count; the cases kept for the K replay go to generated/images.bin.
set -euo pipefail
here=$PWD
source oracle/workspace.sh generated
mkdir -p kchecks/src
cp "$S/full/full.rs" kchecks/src/lib.rs
printf '[package]\nname="kchecks"\nversion="0.1.0"\nedition="2021"\n' >kchecks/Cargo.toml
printf 'fn main(){println!("cargo:rerun-if-changed=%s/libfull.a");println!("cargo:rustc-link-search=native=%s");println!("cargo:rustc-link-lib=static=full");}\n' "$S" "$S" >kchecks/build.rs
awk '{print} /^\[dependencies\]/ {print "kchecks={path=\"../kchecks\"}"}' reader/Cargo.toml >reader/Cargo.toml.new
mv reader/Cargo.toml.new reader/Cargo.toml
cp "$here/oracle/adapter/read.rs" reader/src/adapter.rs
cp "$here/oracle/harvest.rs" reader/src/kcheck.rs
for part in common native_parts native_slots native_images native_edits numbered named; do
    cat "$here/oracle/generated/$part.rs" >>reader/src/native_chain_tests.rs
done
printf '\n#[cfg(test)]\nmod adapter;\n#[cfg(test)]\nmod kcheck;\n' >>reader/src/lib.rs
cargo generate-lockfile --offline
export GEN_OUT="$W/images.bin" GEN_IMAGES="${GEN_IMAGES:-1000000}" GEN_NUMBERED_OUT="$W/numbered.bin" GEN_NUMBERED="${GEN_NUMBERED:-1000000}" GEN_CASES_OUT="$W/cases.bin" GEN_BUDGET_OUT="$W/budget.lsrk" GEN_NAMED_OUT="$W/named.bin" GEN_NAMED="${GEN_NAMED:-1000000}"
cargo test --target-dir "$S/target-generated" --offline --locked --release -p exact-store-reader --lib "${GEN_FILTER:-generated_}" -- --test-threads=2 --nocapture
