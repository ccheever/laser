set -euo pipefail
export W=$(mktemp -d "$TMPDIR/fast.XXXXXX")
case "$GP_FILE" in
    owner.lsrk|types.lsrk)
        bash oracle/store.sh prepare
        cat oracle/owner_test.lsrk >>"$W/store.lsrk"
        "$LASER" test "$W/store.lsrk" --json ;;
    blend.lsrk)
        sed -n '/^pub fn rc_snippet_blend/,$p' vendor/game/render-core/keys/snippet.lsrk >"$W/blend.lsrk"
        cat blend.lsrk oracle/blend_test.lsrk >>"$W/blend.lsrk"
        "$LASER" test "$W/blend.lsrk" --json ;;
    *) exit 2 ;;
esac
