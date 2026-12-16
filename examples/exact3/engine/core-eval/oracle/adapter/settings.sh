# R12 (WORKAROUNDS, lesson 4 of 2026-12-15): integer overflow in Rust
# follows overflow-checks, not debug-assertions. Run the audit tests on the
# reference and on the facade with the two set independently. The facade
# measures the setting (bridge.rs, overflow_checks) and passes it to K.
# The failure sets and the wide-field traces of both sides must be equal.
: > "$S/settings.log"
for setting in "on off" "off on"; do
  checks=${setting% *}
  assertions=${setting#* }
  name="overflow-$checks-assertions-$assertions"
  flags="-C overflow-checks=$checks -C debug-assertions=$assertions"
  target="$S/settings/$name"
  mkdir -p "$target"
  RUSTFLAGS="$flags" CARGO_TARGET_DIR="$target" CE_FIELD_TRACE="$S/$name-reference-fields" \
    python3 -B oracle/suite.py run "$name-reference" "$S/ref" -- \
    cargo test --offline --locked --test zz_abi --no-fail-fast -- --test-threads=1 | tee -a "$S/settings.log"
  RUSTFLAGS="$flags" CARGO_TARGET_DIR="$target" CE_FIELD_TRACE="$S/$name-facade-fields" \
    python3 -B oracle/suite.py run "$name-facade" "$S/adapter" -- \
    cargo test -p exact-core-eval@0.1.1 --offline --locked --test zz_abi --no-fail-fast -- --test-threads=1 | tee -a "$S/settings.log"
  test ! -s "$S/$name-reference.failed" || { cat "$S/$name-reference.failed"; exit 1; }
  python3 -B oracle/suite.py same "$name-reference" "$name-facade" | tee -a "$S/settings.log"
  cmp "$S/$name-reference-fields" "$S/$name-facade-fields"
  echo "$name: wide-field traces equal, $(grep -c . "$S/$name-reference-fields") lines" | tee -a "$S/settings.log"
done
