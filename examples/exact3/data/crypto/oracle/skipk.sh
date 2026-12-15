#!/bin/sh
# R9: the adapter reaches K for every entry it claims. Each row of skipk.txt
# changes what one K export answers and nothing else; the adapter is relinked
# to that library and must then disagree with the unmodified crate: its
# public rows (`short` without the 2^32+77 rows, `long` with them) must
# differ, or for `lib` the crate's own tests must fail. An adapter that
# answered in Rust, or skipped the call, would print the reference rows.
# Runs after integrate.sh has written ref.rows and the overlay.
here=$(cd "$(dirname "$0")/.." && pwd -P)
shared="$here/oracle"
CHECK_CRATE=crypto
export CHECK_CRATE
. "$shared/env.sh"
p="$s/poison"
rm -rf "$p/k" "$p/rows" "$p/libcrypto_k.a"
mkdir -p "$p/k"
cd "$here"
cat uuid.lsrk stream.lsrk sha512.lsrk sha256.lsrk digest.lsrk >"$p/base.lsrk"
sed '/^long /,$d' "$s/ref.rows" >"$p/ref.short"
mkdir -p "$s/overlay/data/crypto/tests"
cp oracle/public.rs "$s/overlay/data/crypto/tests/k_public.rs"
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
  (cd "$p" && "$LASER" build k.lsr --lean --release --target=native64 --emit-abi k/abi --static-lib libcrypto_k.a) </dev/null >"$p/build.log" 2>&1 || { cat "$p/build.log"; exit 1; }
  # The adapter's rlib bundles the static library when it compiles.
  touch "$s/overlay/data/crypto/src/lib.rs"
  cd "$s/overlay"
  if [ "$mode" = lib ]; then
    if CARGO_TARGET_DIR="$p/target" RUSTFLAGS="-L native=$p" cargo test --release --offline --locked -p exact-data-crypto --lib </dev/null >"$p/run.log" 2>&1; then
      cat "$p/run.log"
      echo "the crate's tests pass with $name changed: the adapter does not reach it" >&2
      exit 1
    fi
    grep -q 'test result: FAILED' "$p/run.log" || { cat "$p/run.log"; exit 1; }
  else
    long=1
    want="$s/ref.rows"
    if [ "$mode" = short ]; then
      long=0
      want="$p/ref.short"
    fi
    CARGO_TARGET_DIR="$p/target" RUSTFLAGS="-L native=$p" PUBLIC_LONG=$long PUBLIC_OUT="$p/rows" \
      cargo test --release --offline --locked -p exact-data-crypto --test k_public </dev/null >"$p/run.log" 2>&1 || { cat "$p/run.log"; exit 1; }
    if cmp -s "$want" "$p/rows"; then
      echo "the public rows equal Rust's with $name changed: the adapter does not reach it" >&2
      exit 1
    fi
  fi
  cd "$here"
  reached=$((reached + 1))
  echo "adapter reaches K: $name changed, the $mode check disagrees with Rust"
done <oracle/skipk.txt
rm -f "$s/overlay/data/crypto/tests/k_public.rs"
echo "$reached of $(wc -l <oracle/skipk.txt | tr -d ' ') K exports shown reached through the adapter"
