set -eu
driver="$EXACT3_DIR/engine/wire/oracle"
src=$PWD
bash "$driver/check.sh" generator oracle/generator
(
  cd "$K_WORK/generator"
  clang -std=c11 -ffp-contract=off -O1 -I. generator.c "$src/oracle/generate.c" -o emit -lm
  ./emit <"$src/actor_v2.toml"
  cmp schema.lsrk "$src/schema.lsrk"
  cmp wire.mjs "$src/wire.mjs"
  python3 "$src/oracle/host.py" "$src"
)
bash "$driver/check.sh" wire oracle/sources

# Compile a second schema with a non-contiguous id and twelve fields.
# The Rust oracle independently compares its JS bytes in the table tests.
mkdir -p "$K_WORK/wide"
(
  cd "$K_WORK/wide"
  python3 - "$src/actor_v2.toml" <<'PY'
import sys
from pathlib import Path
base=Path(sys.argv[1]).read_text()
fields=','.join(f'"f{i}:u8"' for i in range(12))
Path("wide.toml").write_text(base+f'\n[message.Wide]\nid = 9\nfields = [{fields}]\n')
PY
  ../generator/emit < wide.toml
  cp "$src/records.lsrk" "$src/budget.lsrk" "$src/vendor/base/text.lsrk" "$src/utf8.lsrk" "$src/codec.lsrk" "$src/oracle/wide.lsrk" "$src/oracle/base_tests.lsrk" .
  mv wide.lsrk probe.lsrk
  echo 'records.lsrk schema.lsrk budget.lsrk text.lsrk utf8.lsrk codec.lsrk base_tests.lsrk probe.lsrk' > sources
  bash "$driver/check.sh" wide sources
)
