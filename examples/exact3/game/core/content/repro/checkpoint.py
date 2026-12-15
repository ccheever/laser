"""Verify the positive and negative witnesses for the no-registration game."""
from pathlib import Path
import os,sys
work=Path(sys.argv[1])
case='a_game_without_content_runs_no_setup_when_a_checkpoint_opens'
assert f'test {case} ... ok' in (work/'exact-game-core.log').read_text()
assert f'{case} gc_history_apply_next' in (work/'content.calls').read_text().splitlines()
log=(work/'open-skip.log').read_text()
assert f'test {case} ... FAILED' in log and 'skipped gc_history_apply_next' in log
assert 'restore stopped before publication' in log
path='game/core/tests/content.rs'
assert (work/'integrated'/path).read_bytes()==(Path(os.environ['RUST_TREE'])/path).read_bytes()
provider=Path(__file__).resolve().parents[2]/'history/oracle/adapter/apply.rs'
assert provider.read_text() in (work/'integrated/game/core/src/checkpoints.rs').read_text()
print(case,'passed with History K and failed when the provider was skipped')
