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
for binding in gc_content_setup_word gc_content_argument_words gc_content_owned_digest; do
    case "$binding" in
        gc_content_setup_word|gc_content_argument_words) case_name=a_save_rebuilds_content_from_the_arguments_that_sealed_it ;;
        gc_content_owned_digest) case_name=a_load_names_changed_content_and_both_digests ;;
    esac
    log="$TMPDIR/$binding-skip.log"
    if GC_CONTENT_SKIP="$binding" cargo test --offline --locked -p exact-game-core \
        --test content -- "$case_name" --exact > "$log" 2>&1; then
        echo "The original $case_name passed with $binding bypassed"
        exit 1
    fi
    grep -Fq "test $case_name ... FAILED" "$log"
    grep -Fq "skipped $binding" "$log"
done
