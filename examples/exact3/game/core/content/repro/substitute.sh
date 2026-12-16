#!/bin/bash
# Give a completed check directory. Exercise the real call and replace
# only its successful result in a separate set of generated bindings.
set -euo pipefail
cd "${1:?pass the work directory printed by check.sh}"
work="$(pwd -P)"
cmp integrated/game/core/tests/content.rs "$RUST_TREE/game/core/tests/content.rs"
export TMPDIR="$(mktemp -d "$work/substitute.XXXXXXXX")"
export CONTENT_ABI="$TMPDIR/substitute.rs" CARGO_TARGET_DIR="$TMPDIR/cargo"
export CARGO_ENCODED_RUSTFLAGS="-Lnative=$work" CARGO_PROFILE_DEV_DEBUG=0
echo "$TMPDIR"
python3 - <<'PY'
from pathlib import Path
import os
src=Path('abi/content.rs').read_text()
for method,change in [('argument_words','if out_ret { dst[..4].copy_from_slice(current); }'),
                      ('owned_digest','out_ret = 42;')]:
    start=src.index('pub fn gc_content_'+method+'(')
    end=src.index('\n}',start)
    pos=src.index('    Ok(out_ret)',start,end)
    assert 'LaserError::from_status(st)?' in src[start:pos]
    src=src[:pos]+f'''    if std::env::var("CONTENT_SUBSTITUTE").as_deref()==Ok("{method}") {{
        eprintln!("replaced {method}");
        {change}
    }}
'''+src[pos:]
Path(os.environ['CONTENT_ABI']).write_text(src)
PY
cd integrated/game
for method in argument_words owned_digest; do
    case "$method" in
        argument_words)
            name=a_save_rebuilds_content_from_the_arguments_that_sealed_it
            diagnostic='its own save loads' ;;
        owned_digest)
            name=a_load_names_changed_content_and_both_digests
            diagnostic='changed content loaded' ;;
    esac
    run_case=(cargo test --offline --locked -p exact-game-core --test content -- "$name" --exact)
    normal="$TMPDIR/$method.pass"
    fault="$TMPDIR/$method.fail"
    CONTENT_SUBSTITUTE= "${run_case[@]}" > "$normal" 2>&1 || { tail -20 "$normal"; exit 1; }
    grep -Fq "test $name ... ok" "$normal"
    if CONTENT_SUBSTITUTE="$method" "${run_case[@]}" > "$fault" 2>&1; then
        echo "The original $name accepted a replaced $method result" >&2
        exit 1
    fi
    grep -Fq "test $name ... FAILED" "$fault"
    grep -Fq "replaced $method" "$fault"
    grep -F "$diagnostic" "$fault"
done
