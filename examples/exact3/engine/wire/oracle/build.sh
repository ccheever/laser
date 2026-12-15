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
)
bash "$driver/check.sh" wire oracle/sources
