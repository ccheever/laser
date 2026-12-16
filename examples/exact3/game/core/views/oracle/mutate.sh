#!/bin/bash
# Keep the compiler inputs outside the tree copied by kmutate.
set -euo pipefail
export LOOK_SHARED="$(realpath ../shared)"
export PRELUDE="$(mktemp "$TMPDIR/prelude.XXXXXXXX")"
for file in "$@"; do
    export MUTANT="$file"
    n=${VIEWS_MAX:-40}
    cat ../types.lsrk > "$PRELUDE"
    case "$file" in
        layer.lsrk|snapshot.lsrk|scene.lsrk|directory.lsrk|pending.lsrk|reading.lsrk) ;;
        difference.lsrk)
            while IFS= read -r part; do cat "../$part"; done < deps > "$PRELUDE"
            ;;
        around.lsrk)
            n=200
            sed -n '/^record GcHistoryFrame:/,/^[[:space:]]*return GcHistoryFrame(/p' ../history/control.lsrk >> "$PRELUDE"
            ;;
        audit.lsrk) cat ../world/vendor/game/store/{types,base/column_stats}.lsrk >> "$PRELUDE";;
        effects.lsrk)
            cat ../world/vendor/game/store/{types,base/column_stats}.lsrk audit.lsrk >> "$PRELUDE"
            sed -n '/^const GC_VIEWS_CLONE:/,/^fn gc_sim_looks(/{ /^fn gc_sim_looks(/!p; }' presentation.lsrk >> "$PRELUDE"
            sed -n '/^pub fn gc_views_run_mode(/,/^\/\/ The caller lends a schema/p' presentation.lsrk >> "$PRELUDE"
            ;;
        anchors.lsrk)
            cat ../vendor/game/data/text.lsrk >> "$PRELUDE"
            sed -n '/^fn gc_views_match(/,/^$/p' view.lsrk >> "$PRELUDE"
            cat policy.lsrk >> "$PRELUDE"
            ;;
        lens.lsrk|pixels.lsrk) ;;
        *)
            while IFS= read -r part; do cat "../$part"; done < deps > "$PRELUDE"
            sed -n '/^pub fn gc_frames_since(/,/^$/p' ../frames/scopes.lsrk >> "$PRELUDE"
            ;;
    esac
    kmutate "$file" --root "$PWD" --max "$n" --run 'bash -c "if [[ -n \$MUTATION_ENV ]]; then source \$MUTATION_ENV; fi; source oracle/mutant.sh"' --out "$TMPDIR/$file.tsv" --timeout 120 --jobs 1 || test $? = 1
    test -s "$TMPDIR/$file.tsv"
done
