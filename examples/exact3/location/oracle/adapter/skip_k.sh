#!/usr/bin/env bash
set -eu
# R9: Seed skip-K faults in the adapter and require the integrated suites to fail.
cat << 'EOF' > "$S/skip_k_all.rs"
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LaserError { Trap }
pub fn loc_call(_a: &mut [u32], _op: u32, _raw: &[u8], _replies: &[u8], _config: &[u8]) -> Result<u32, LaserError> {
    Ok(0)
}
pub fn loc_stack(_columns: u32, _modals: u32, _column: u32, _modal: u32) -> Result<u32, LaserError> {
    Ok(0)
}
EOF
(cd "$RUST_TREE" && rustc --edition=2021 --crate-name loc_k --crate-type rlib -O "$S/skip_k_all.rs" -o "$S/libloc_k_skip_all.rlib")

cat << 'EOF' > "$S/skip_k_stack.rs"
#[repr(C)]
struct LaserMutSlice { ptr: *mut u32, len: u32 }
#[repr(C)]
struct LaserSlice { ptr: *const u8, len: u32 }
extern "C" {
    fn laser_loc_call(a: LaserMutSlice, op: u32, raw: LaserSlice, replies: LaserSlice, config: LaserSlice, out_ret: *mut u32) -> u32;
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LaserError { Trap }
pub fn loc_call(a: &mut [u32], op: u32, raw: &[u8], replies: &[u8], config: &[u8]) -> Result<u32, LaserError> {
    let mut out_ret = 0u32;
    let st = unsafe {
        laser_loc_call(
            LaserMutSlice { ptr: a.as_mut_ptr(), len: a.len() as u32 },
            op,
            LaserSlice { ptr: raw.as_ptr(), len: raw.len() as u32 },
            LaserSlice { ptr: replies.as_ptr(), len: replies.len() as u32 },
            LaserSlice { ptr: config.as_ptr(), len: config.len() as u32 },
            &mut out_ret,
        )
    };
    if st != 0 { return Err(LaserError::Trap); }
    Ok(out_ret)
}
pub fn loc_stack(_columns: u32, _modals: u32, _column: u32, _modal: u32) -> Result<u32, LaserError> {
    Ok(0)
}
EOF
(cd "$RUST_TREE" && rustc --edition=2021 --crate-name loc_k --crate-type rlib -O "$S/skip_k_stack.rs" -L "$S" -l static=loc_native -o "$S/libloc_k_skip_stack.rlib")

run_expect_fail() {
  local name="$1" rlib="$2" pkg="$3"
  shift 3
  local flags="-L"$'\x1f'"dependency=$S"$'\x1f'"--extern"$'\x1f'"loc_k=$rlib"
  local out="$S/skip-k-$name.out"
  set +e
  (cd "$S/overlay" && CARGO_TARGET_DIR="$S/skip-k-target" CARGO_ENCODED_RUSTFLAGS="$flags" CARGO_ENCODED_RUSTDOCFLAGS="$flags"     cargo test --offline --locked --release -p "$pkg" "$@") >"$out" 2>&1
  local rc=$?
  set -e
  if [[ $rc -eq 0 ]] || ! grep -q 'test result: FAILED' "$out"; then
    echo "SURVIVED $name (rc=$rc)"
    tail -n 20 "$out"
    exit 1
  fi
  echo "REFUSED $name"
}

run_expect_fail skip-k-location "$S/libloc_k_skip_all.rlib" exact-location
run_expect_fail skip-k-route "$S/libloc_k_skip_all.rlib" exact-route
run_expect_fail skip-k-stack "$S/libloc_k_skip_stack.rlib" exact-location
# Reason's serde impls in the adapter answer only through K.
run_expect_fail skip-k-reason-serde "$S/libloc_k_skip_all.rlib" exact-location --test k_reason_serde
