#!/bin/bash
# Optional extended sampling. The default check also runs named faults.
set -euo pipefail
export PRELUDE="$TMPDIR/prelude.lsrk"
root=$(mktemp -d "$TMPDIR/mutation.XXXXXX")
mkdir -p "$root/oracle"
cp oracle/{test.sh,replay.py} "$root/oracle/"
for file in "$@"; do
    cat ../types.lsrk > "$PRELUDE"
    if [[ $file == around.lsrk ]]; then sed -n '/^record GcHistoryFrame:/,/^[[:space:]]*return GcHistoryFrame(/p' ../history/control.lsrk >> "$PRELUDE"; fi
    cp "$file" "$root/"
    echo "$file" > "$root/join"
    op=${file%.lsrk}
    n=40
    case $op in
        lens|pixels|around|audit)
            if [[ $file == audit.lsrk ]]; then cat ../world/vendor/game/store/{types,base/column_stats}.lsrk >> "$PRELUDE"; fi
            sed -n "/^fn gc_views_replay_${op}(/,/^$/p" oracle/replay.lsrk > "$root/oracle/replay.lsrk"
            if [[ $file == around.lsrk ]]; then sed -n '/^pub fn test_gc_views_around_/,/^$/p' oracle/replay.lsrk >> "$root/oracle/replay.lsrk"; fi
            if [[ $file == audit.lsrk ]]; then sed -n '/^fn gc_views_replay_findings(/,/^$/p' oracle/replay.lsrk >> "$root/oracle/replay.lsrk"; fi
            grep "^${op} " oracle/vectors > "$root/oracle/vectors"
            ;;
        *)
            prelude=()
            while IFS= read -r part; do prelude+=("$part"); done < deps
            cat "${prelude[@]/#/../}" > "$PRELUDE"
            grep -vE '^(audit|around)\.' join > "$root/join"
            while read -r part; do cp "$part" "$root/"; done < "$root/join"
            cat oracle/{rig,overlay,private}.lsrk > "$root/oracle/replay.lsrk"
            grep -Ev '^(around|pixels|audit|lens|batch|rollback|install|boundary|future|branch|rewind|edited|chase|ids) ' oracle/vectors > "$root/oracle/vectors"
            n=10
            ;;
    esac
    # kmutate uses /bin/sh. Preserve the environment when run outside the lane.
    kmutate "$root/$file" --root "$root" --max "$n" --run 'bash -c "if [[ -f \$LANE_ROOT/lane-env.sh ]]; then source \$LANE_ROOT/lane-env.sh; fi; source oracle/test.sh"' --out "$TMPDIR/$file.tsv" --timeout 120 --jobs 1 || test $? = 1
    test -s "$TMPDIR/$file.tsv"
done
