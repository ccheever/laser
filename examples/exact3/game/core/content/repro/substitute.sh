#!/bin/bash
# Give a completed check directory. Exercise the real call and replace
# only its successful result in a separate set of generated bindings.
set -euo pipefail
export GROUP="$(cd "$(dirname "$0")/.." && pwd -P)"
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
for method,change in [('registered','if out_ret != 0 { settings[0] += 1; }'),
                      ('ordinary','if out_ret == 1 { trace[3] ^= 1; }'),
                      ('setup_word','if out_ret { dst[0] = 3; }'),
                      ('argument_words','if out_ret { dst[..4].copy_from_slice(current); }'),
                      ('resource_info','if out_ret != 0 { names[0] ^= 1; }'),
                      ('look_error','if out_ret != 0 { dst[0] ^= 1; }'),
                      ('record_look','if out_ret == 1 { *entries.last_mut().unwrap() ^= 1; }'),
                      ('style_rows','if !data.is_empty() { data.fill(0); }'),
                      ('decode_style','out_ret = 0;'),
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
for method in argument_words owned_digest setup_word record_look; do
    target=content
    case "$method" in
        record_look)
            target=suite
            name=look_rows::one_changed_reader_and_no_row_walk_at_rest
            diagnostic='assertion `left == right` failed' ;;
        setup_word)
            name=a_save_rebuilds_content_from_the_arguments_that_sealed_it
            diagnostic='assertion `left == right` failed' ;;
        argument_words)
            name=a_save_rebuilds_content_from_the_arguments_that_sealed_it
            diagnostic='its own save loads' ;;
        owned_digest)
            name=a_load_names_changed_content_and_both_digests
            diagnostic='changed content loaded' ;;
    esac
    run_case=(cargo test --offline --locked -p exact-game-core --test "$target" -- "$name" --exact)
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
# The closed game has explicit bindings in the separate stock-fixture
# replay. Keep the Cargo tests above unchanged.
cargo build --offline --locked -p exact-game-core --message-format=json > "$TMPDIR/artifacts"
libs=("-Lnative=$work")
while IFS= read -r item; do libs+=("$item"); done < <(python3 -c 'import sys,json,os;print(*sorted({"-Ldependency="+os.path.dirname(f) for l in sys.stdin for f in json.loads(l).get("filenames",[])}),sep="\n")' < "$TMPDIR/artifacts")
CONTENT_ADAPTER=1 . "$GROUP/oracle/harvest.sh"
cd "$TMPDIR"
CONTENT_SUBSTITUTE= ./reference > positive
cmp "$work/vectors" positive
for method in ordinary registered resource_info look_error; do
    CONTENT_SUBSTITUTE="$method" ./reference > "$method.rows" 2> "$method.log"
    grep -Fq "replaced $method" "$method.log"
    if cmp -s positive "$method.rows"; then exit 1; fi
    cmp <(grep -v "^$method " positive) <(grep -v "^$method " "$method.rows")
    echo "Detected replacement of $method"
done

for method in style_rows decode_style; do
    if CONTENT_SUBSTITUTE="$method" ./reference > "$method.rows" 2> "$method.log"; then
        echo "The presentation accepted an erased $method output" >&2
        exit 1
    fi
    grep -Fq "replaced $method" "$method.log"
    echo "Detected replacement of $method"
done
