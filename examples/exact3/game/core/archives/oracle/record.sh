set -eu
python3 "$AR_DIR/oracle/harvest.py"
cp "$AR_DIR/oracle/record.rs" .
# When recording the integrated crate, exercise the exact source copy
# Cargo consumed, even if a developer edits the checkout during the run.
save="$out/integrated/game/core/src/save"
if [[ -f "$save/autosave/reader.rs" ]]; then
    export READER_ADAPTER="$save/autosave/reader.rs" COMPACT_ADAPTER="$save/frozen/compact.rs"
else
    export READER_ADAPTER="$AR_DIR/oracle/adapter/reader.rs" COMPACT_ADAPTER="$AR_DIR/oracle/adapter/compact.rs"
fi
mkdir trace
CARGO_PKG_NAME=exact-game-core rustc "${flags[@]}" -Lnative="$out" -lstatic=archive --test record.rs -o record
python3 "$AR_DIR/oracle/limit.py" --both 900 record.log ./record --test-threads=1 || { cut -c1-240 record.log | tail -50; exit 1; }
tail -3 record.log

CARGO_PKG_NAME=exact-game-core rustc "${flags[@]}" -Lnative="$out" "$AR_DIR/oracle/regressions.rs" -o regressions
python3 "$AR_DIR/oracle/limit.py" 900 regressions.log ./regressions 2> scaling.log || { cat scaling.log; exit 1; }
cat scaling.log
