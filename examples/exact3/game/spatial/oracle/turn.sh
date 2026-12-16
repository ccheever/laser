(
  cd "$RUST_TREE/game"
  # Inspect the very rlib that rustc receives, without resolving other members.
  grep -q '^libm=.*\.rlib$' "$dir/release.args"
  awk '/^\[\[package\]\]/{lib=0} /^name = "libm"$/{lib=1}
       lib && /^version = /{gsub(/"/,"",$3); print "libm v" $3}' Cargo.lock >"$dir/libm-version"
  test "$(cat "$dir/libm-version")" = 'libm v0.2.16'
  rustc --edition 2021 -O -C overflow-checks=yes "@$dir/release.args" "$here/oracle/turn.rs" -L "native=$dir" -l "static=$1" -o "$dir/turn"
  "$dir/turn" | tee "$dir/turn.log"
)
