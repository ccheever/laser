# kmutate sets cwd to a copy of the entire group. Only the sibling
# providers in PRELUDE are shared with the original build.
set -euo pipefail
d=$(mktemp -d "$CARGO_TARGET_DIR/vtest.XXXXXXXX")
trap 'rm -rf "$d"' EXIT
op=${MUTANT%.lsrk}
replay_args=()
case "$op" in
    layer|snapshot|scene|directory|pending|reading)
        cp "$LOOK_SHARED"/{look_buffer,boxes,equality,declaration,typed,payload,instance,arguments,calls,presentation,proof,scopeloans,owner,simread,change,overlayroot}.lsrk "$d/"
        if [[ $op == directory ]]; then
            cp "$LOOK_SHARED/held.lsrk" "$d/"
            (cd "$d" && python3 "$LOOK_SHARED/../oracle/base/shape.py" "$LOOK_SHARED/..")
        fi
        if [[ $op == pending ]]; then
            cp "$LOOK_SHARED/breaks.lsrk" "$d/"
            (cd "$d" && python3 "$LOOK_SHARED/../oracle/base/breaks_provider.py" "$LOOK_SHARED/..")
        fi
        cat "$MUTANT" > "$d/test.lsrk"
        if [[ $op == layer ]]; then python3 oracle/layer_faults.py "$MUTANT" >> "$d/test.lsrk"; fi
        cat "oracle/${op}_test.lsrk" >> "$d/test.lsrk"
        if [[ $op == snapshot ]]; then python3 oracle/snapshot_faults.py "$MUTANT" >> "$d/test.lsrk"; fi
        if [[ $op == scene ]]; then python3 oracle/scene_faults.py "$MUTANT" >> "$d/test.lsrk"; fi
        if [[ $op == directory ]]; then python3 oracle/directory_faults.py "$MUTANT" >> "$d/test.lsrk"; fi
        if [[ $op == pending ]]; then python3 oracle/pending_faults.py "$MUTANT" >> "$d/test.lsrk"; fi
        "$LASER" test "$d/test.lsrk" --target=native64
        exit
        ;;
    difference)
        cat "$PRELUDE" "$MUTANT" oracle/difference.lsrk > "$d/test.lsrk"
        "$LASER" test "$d/test.lsrk"
        exit
        ;;
    effects)
        grep '^audit ' oracle/vectors > "$d/vectors"
        cat "$PRELUDE" "$MUTANT" oracle/effects.lsrk > "$d/test.lsrk"
        sed -n '/^fn gc_views_replay_audit(/,/^$/p; /^fn gc_views_replay_findings(/,/^$/p' oracle/replay.lsrk >> "$d/test.lsrk"
        replay_args+=(--effects)
        ;;
    anchors)
        grep '^extent ' oracle/vectors > "$d/vectors"
        cat "$PRELUDE" "$MUTANT" oracle/anchors.lsrk > "$d/test.lsrk"
        sed -n '/^fn gc_views_replay_extent(/,/^$/p' oracle/replay.lsrk >> "$d/test.lsrk"
        replay_args+=(--anchors)
        ;;
    lens|pixels|audit|around)
        grep "^$op " oracle/vectors > "$d/vectors"
        if [[ $op == audit ]]; then grep "^overflow " oracle/vectors >> "$d/vectors"; fi
        {
            cat "$PRELUDE" "$MUTANT"
            sed -n "/^fn gc_views_replay_${op}(/,/^$/p" oracle/replay.lsrk
            if [[ $op == audit ]]; then sed -n '/^fn gc_views_replay_findings(/,/^$/p' oracle/replay.lsrk; fi
            if [[ $op == audit ]]; then sed -n '/^fn gc_views_replay_overflow(/,/^$/p' oracle/replay.lsrk; fi
            if [[ $op == around ]]; then sed -n '/^pub fn test_gc_views_around_/,/^$/p' oracle/replay.lsrk; fi
        } > "$d/test.lsrk"
        ;;
    *)
        grep -Ev '^(around|pixels|audit|overflow|lens|batch|rollback|install|boundary|future|branch|rewind|edited|chase|ids) ' oracle/vectors > "$d/vectors"
        {
            cat "$PRELUDE"
            while IFS= read -r part; do
                case "$part" in audit.lsrk|around.lsrk|effects.lsrk) continue;; esac
                cat "$part"
            done < join
            sed -n '/^fn gc_views_replay_extent(/,/^$/p' oracle/replay.lsrk
            cat oracle/{rig,overlay,private,live}.lsrk
        } > "$d/test.lsrk"
        ;;
esac
python3 oracle/replay.py "$d/vectors" "${replay_args[@]}" >> "$d/test.lsrk"
"$LASER" test "$d/test.lsrk"
