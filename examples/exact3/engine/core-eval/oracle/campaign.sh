# Run from the crate root. Pass extra setup in KMUTATE_SETUP only when
# the environment needs to be sourced again in the child command.
set -eu
source oracle/env.sh
directory="${KMUTATE_OUT:-$S/campaign}"
mkdir -p "$directory"
if [[ $# == 0 ]]; then
  set -- *.lsrk vendor/route/codec.lsrk
fi
for file do
  case "$file" in
    *_test.lsrk) continue;;
    redirect.lsrk) suite=redirect;;
    shared_api.lsrk) suite=shared;;
    *) suite=core;;
  esac
  report="$directory/${file//\//_}.tsv"
  cmd="${KMUTATE_SETUP:-}python3 oracle/km.py $suite"
  status=0
  kmutate "$file" --root . --seed "${KMUTATE_SEED:-1}" --run "$cmd" --jobs "${KMUTATE_JOBS:-3}" --max "${KMUTATE_MAX:-12}" --out "$report" || status=$?
  test "$status" -le 1 && test -s "$report" || exit 2
done
