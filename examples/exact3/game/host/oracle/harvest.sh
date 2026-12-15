export GH_INPUT="$GH_WORK/inputs"
python3 "$H/oracle/workspace.py" observed
: > inputs
(cd observed
    python3 "$H/oracle/harvest.py"
    cargo test --locked --offline --target-dir "$GH_WORK/observed-target" -p exact-game-host -- --test-threads=1
) > observed.log 2>&1 || { tail -60 observed.log; exit 1; }
grep 'test result' observed.log
