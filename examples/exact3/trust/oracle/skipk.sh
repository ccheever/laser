#!/bin/sh
# R9: the adapter reaches K for every entry it uses. Each row of skipk.txt
# changes what one K export answers; the adapter is relinked to that library
# and must then disagree with the unmodified crate: the public state probes
# (`public`) or the 2^32+77 row of the generated sets (`long`) must differ
# from Rust's, or the probe must fail. An adapter that answered in Rust, or
# skipped the call, would print Rust's rows. Runs after public.sh.
here=$(cd "$(dirname "$0")/.." && pwd -P)
shared="$here/../data/crypto/oracle"
CHECK_CRATE=trust
export CHECK_CRATE
. "$shared/env.sh"
p="$s/poison"
rm -rf "$p/k" "$p/out" "$p/many" "$p/libtrust_k.a"
mkdir -p "$p/k"
cd "$here"
cat lib.lsrk origin.lsrk ../data/crypto/sha512.lsrk ../data/crypto/sha256.lsrk field.lsrk ed25519.lsrk parse.lsrk serialize.lsrk threshold.lsrk epoch.lsrk release.lsrk verify.lsrk >"$p/base.lsrk"
grep '^public 2^32+77' "$s/ref.many" >"$p/ref.long"
t="$s/overlay/trust/tests"
mkdir -p "$t"
sed '/^#\[test\]/,$d' "$RUST_TREE/trust/tests/explorer.rs" >"$t/k_public.rs"
cp "$t/k_public.rs" "$t/k_many.rs"
cat oracle/cases.rs oracle/public.rs >>"$t/k_public.rs"
cat oracle/many.rs >>"$t/k_many.rs"
reached=0
while IFS='|' read -r mode name old new; do
  python3 - "$p" "$old" "$new" <<'PY'
import sys
from pathlib import Path
p, old, new = sys.argv[1], sys.argv[2].replace("<NL>", "\n"), sys.argv[3].replace("<NL>", "\n")
s = Path(p, "base.lsrk").read_text()
assert s.count(old) == 1, old
Path(p, "k.lsrk").write_text(s.replace(old, new))
PY
  sh "$shared/join.sh" "$p/k" </dev/null
  (cd "$p" && "$LASER" build k.lsr --target=native64 --lean --release --emit-abi k/abi --static-lib libtrust_k.a) </dev/null >"$p/build.log" 2>&1 || { cat "$p/build.log"; exit 1; }
  # The adapter's rlib bundles the static library when it compiles.
  touch "$s/overlay/trust/src/lib.rs"
  cd "$s/overlay"
  export CARGO_TARGET_DIR="$p/target" RUSTFLAGS="-L native=$p"
  if [ "$mode" = public ]; then
    cargo test --offline --locked -p exact-trust --test k_public --no-run </dev/null >"$p/run.log" 2>&1 || { cat "$p/run.log"; exit 1; }
    if PUBLIC_OUT="$p/out" cargo test --offline --locked -p exact-trust --test k_public </dev/null >>"$p/run.log" 2>&1 && cmp -s "$s/ref.out" "$p/out"; then
      echo "the public probes equal Rust's with $name changed: the adapter does not reach it" >&2
      exit 1
    fi
  else
    cargo test --release --offline --locked -p exact-trust --test k_many --no-run </dev/null >"$p/run.log" 2>&1 || { cat "$p/run.log"; exit 1; }
    if MANY_OUT="$p/many" MANY_SETS=1000 cargo test --release --offline --locked -p exact-trust --test k_many </dev/null >>"$p/run.log" 2>&1 &&
      grep '^public 2^32+77' "$p/many" | cmp -s "$p/ref.long" -; then
      echo "the 2^32+77 row equals Rust's with $name changed: the adapter does not reach it" >&2
      exit 1
    fi
  fi
  unset CARGO_TARGET_DIR RUSTFLAGS
  rm -f "$p/out" "$p/many"
  cd "$here"
  reached=$((reached + 1))
  echo "adapter reaches K: $name changed, the $mode probe disagrees with Rust"
done <oracle/skipk.txt
rm -f "$t/k_public.rs" "$t/k_many.rs"
echo "$reached of $(wc -l <oracle/skipk.txt | tr -d ' ') K exports shown reached through the adapter"
