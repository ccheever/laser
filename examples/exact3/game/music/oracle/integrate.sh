python3 "$here/oracle/guard.py" "$K_BINDINGS" >"$dir/probed.rs"
export K_BINDINGS="$dir/probed.rs"
# Isolate the replacement and leave all test and dependent sources unchanged.
tree="$dir/integration"
mkdir -p "$tree"
for dep in "$RUST_TREE"/*; do
  if [[ -d $dep && ${dep##*/} != game && ! -e $tree/${dep##*/} ]]; then ln -s "$dep" "$tree/"; fi
done
if [[ ! -d $tree/game ]]; then cp -R "$RUST_TREE/game" "$tree/game"; fi
base="$RUST_TREE/game/music/src"
{
  sed -n '5,8p;23,/^impl Exm1Header {/ { /^impl Exm1Header {/!p; }' "$base/codec.rs"
  sed -n '4,/^\/\/\/ Exact integer/ { /^\/\/\/ Exact integer/!p; }' "$base/scheduler.rs"
} >"$tree/game/music/src/values.rs"
cp "$here/oracle/adapter/lib.rs" "$tree/game/music/src/lib.rs"
diff -r "$RUST_TREE/game/music/tests" "$tree/game/music/tests"
diff -r "$RUST_TREE/game/player" "$tree/game/player"
cd "$tree/game"
export CARGO_TARGET_DIR="$dir/adapter-target" RUSTFLAGS="-L native=$dir -l static=music"
PORT_OBSERVE=1 cargo test --release --locked --offline -p exact-game-music -p exact-game-audio-player --features music -- --show-output 2>&1 | tee "$dir/primary.log"
# Keep the supplementary cases separate from the original suite.
cp "$here/oracle/refusals.rs" music/tests/port_refusals.rs
trap 'mv music/tests/port_refusals.rs "$dir/port_refusals.rs"' EXIT
PORT_OBSERVE=1 MUSIC_TRACE="$dir/edges-integrated.txt" cargo test --release --locked --offline -p exact-game-music --test port_refusals -- --show-output 2>&1 | tee "$dir/refusals-integrated.log"
cmp "$dir/edges-reference.txt" "$dir/edges-integrated.txt"
# Stop at entry so a disabled clock cannot leave a renderer spinning.
# Run every test executable, then pair each failure with its positive run.
if PORT_SKIP_K=1 PORT_STOP_AT_ENTRY=1 cargo test --release --locked --offline --no-fail-fast -p exact-game-music -p exact-game-audio-player --features music >"$dir/bypass.log" 2>&1; then exit 1; fi
grep -q 'K entry disabled by port test' "$dir/bypass.log"
grep -q 'test result: FAILED' "$dir/bypass.log"
if PORT_SKIP_K=1 cargo test --release --locked --offline -p exact-game-music --test port_refusals clock_fault_order -- --exact >"$dir/skip.log" 2>&1; then exit 1; fi
grep -q 'skipped game_music_checked_tick' "$dir/skip.log"
grep -q 'test result: FAILED' "$dir/skip.log"
PORT_SMALL_LOANS=1 MUSIC_TRACE="$dir/small-loan-edges.txt" cargo test --release --offline --locked -p exact-game-music >"$dir/small-loans.log" 2>&1 || { tail -50 "$dir/small-loans.log"; exit 1; }
cmp "$dir/edges-reference.txt" "$dir/small-loan-edges.txt"
python3 "$here/oracle/entries.py" primary.log refusals-integrated.log

# A correct Rust mix must still fail the disabled-entry check. Swap just
# the mixer in the disposable adapter after the positive suites finish.
if PORT_SKIP_ENTRY=game_music_mix cargo test --release --offline --locked -p exact-game-music --test port_refusals mix_float_classes -- --exact >"$dir/disabled-mix.log" 2>&1; then exit 1; fi
grep -q '^skipped game_music_mix$' "$dir/disabled-mix.log"
grep -q '^test mix_float_classes ... FAILED' "$dir/disabled-mix.log"
(
  trap 'cp "$here/oracle/adapter/lib.rs" music/src/lib.rs' EXIT
  python3 - "$base/scheduler.rs" <<'PY'
from pathlib import Path
import sys
stock=Path(sys.argv[1]).read_text()
p=Path('music/src/lib.rs')
adapter=p.read_text()
marker='pub fn mix_pre_clamp('
p.write_text(adapter[:adapter.index(marker)]+stock[stock.index(marker):]+'\n'+adapter[adapter.index('pub struct MusicScheduler {'):])
PY
  PORT_SKIP_ENTRY=game_music_mix cargo test --release --offline --locked -p exact-game-music --test port_refusals mix_float_classes -- --exact >"$dir/rust-answer.log" 2>&1 || { tail -40 "$dir/rust-answer.log"; exit 1; }
  grep -q '^test mix_float_classes ... ok' "$dir/rust-answer.log"
  if grep -q '^skipped game_music_mix' "$dir/rust-answer.log"; then exit 1; fi
)
