"""Insert call observers in a throwaway copy of the Rust staging fixtures."""
from pathlib import Path
import os

here = Path(__file__).parent
src = Path(os.environ['RUST_TREE']) / 'game/core/tests/staged.rs'
s = src.read_text()
assert s.count('#[test]') == 4 and s.count('w.staging(') == 6
for old, new in [
    ('sim.hash()', 'observed_hash(&sim)'),
    ('hand.hash()', 'observed_hash(&hand)'),
    ('sim.save()', 'observed_save(&sim)'),
    ('w.staging(', 'observe_begin(w, '),
    ('staging.commit()', 'after_commit(staging.commit(), w)'),
    ('w.spawn(Transform(Pose::IDENTITY))', 'initial(w.spawn(Transform(Pose::IDENTITY)), w)'),
    ('w.despawn(e)', 'observed_remove(e, w.despawn(e))'),
    *[(f'w.spawn({v})', f'created(w.spawn({v}), w)') for v in ('at(3.0)', 'at(4.0)', '()')],
]:
    assert old in s
    s = s.replace(old, new)
Path('staged.rs').write_text(s + '\n' + (here / 'staged.rs').read_text())
