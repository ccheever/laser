# A historical build may select a different pair from the shared one.
# Record its declared revision and check both executables independently.
compiler_pair() {
    python3 - "$(command -v "$LASER")" "$(command -v "$LASER_LEAN_CHECK")" <<'PY'
import hashlib
from pathlib import Path
import sys
for path in sys.argv[1:]:
    if not path or not Path(path).is_file():
        raise SystemExit('Missing compiler or Lean checker while reading tool hashes')
    print(hashlib.sha256(Path(path).read_bytes()).hexdigest())
PY
}

pin() {
    if [[ -n ${K_PIN:-} ]]; then
        printf '%s\n' "$K_PIN"
    elif [[ -n ${KPORT:-} && -f $KPORT/compiler-pin ]]; then
        cat "$KPORT/compiler-pin"
    elif [[ -n ${LASER_PIN:-${COMPILER_PIN:-}} ]]; then
        printf '%s\n' "${LASER_PIN:-$COMPILER_PIN}"
    else
        printf 'binary-sha256-%s\n' "$(compiler_pair | sed -n '1p')"
    fi
}

record_compiler() {
    pin > compiler-pin
    compiler_pair > compiler-pair
}

verify_compiler() {
    cmp compiler-pin <(pin) || return 1
    cmp compiler-pair <(compiler_pair)
}
