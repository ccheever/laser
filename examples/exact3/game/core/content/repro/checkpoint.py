"""Run after check.sh, passing the scratch directory printed on its first line."""
from pathlib import Path
import os
import sys

work = Path(sys.argv[1])
case = 'a_game_without_content_runs_no_setup_when_a_checkpoint_opens'
assert f'test {case} ... ok' in (work / 'exact-game-core.log').read_text()
assert all(line.rpartition(' ')[0] != case
           for line in (work / 'content.calls').read_text().splitlines())
path = 'game/core/src/checkpoints.rs'
assert (work / 'integrated' / path).read_bytes() == (Path(os.environ['RUST_TREE']) / path).read_bytes()
print(f'{case} passed without entering a Content binding. The adapter kept {path} unchanged.')
