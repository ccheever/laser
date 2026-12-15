# The no-registration game never initializes Content. Its restored tick
# and typed argument roots depend on History's K publication protocol.
case_name=a_game_without_content_runs_no_setup_when_a_checkpoint_opens
log="$TMPDIR/open-skip.log"
if GC_CONTENT_SKIP=gc_history_apply_next cargo test --offline --locked -p exact-game-core \
    --test content -- "$case_name" --exact > "$log" 2>&1; then
    echo "The checkpoint opened without the K apply protocol" >&2
    exit 1
fi
grep -Fq "test $case_name ... FAILED" "$log"
grep -Fq 'skipped gc_history_apply_next' "$log"
grep -Fq 'restore stopped before publication' "$log"
