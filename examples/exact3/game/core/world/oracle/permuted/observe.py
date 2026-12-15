"""Preserve the two Rust order assertions. Record the unmodified Twins control."""
import os
from pathlib import Path

here = Path(__file__).parent
tests = Path(os.environ['RUST_TREE']) / 'game/core/tests'
source = (tests/'dense.rs').read_text()
call = 'first_order_dependence(&a, &b, &script).is_some()'
assert source.count(call) == 1
source = source.replace(call, 'observe_twins(&a, &b, &script, seed)')
Path('dense.rs').write_text(source + '\n' + (here/'record.rs').read_text())
twins = (tests/'dense/twins.rs').read_text()
for old, after in [
    ('let panics = l.panic_at != 0 && w.tick().0 == l.panic_at as u64;',
     'super::observe_start(l.n, w.tick().0);'),
    ('heat.0 = heat.0.wrapping_add(count.0 >> 7);',
     'super::observe_values(&[step.0, count.0, heat.0], false);'),
    ('t.0.translation.y += 0.25;', '''let q = t.0.rotation;
    super::observe_values(&[t.0.translation.y.to_bits(), q.x.to_bits(), q.y.to_bits(),
                            q.z.to_bits(), q.w.to_bits()], true);'''),
]:
    assert twins.count(old) == 1, old
    twins = twins.replace(old, old + '\n    ' + after)
Path('dense').mkdir()
Path('dense/twins.rs').write_text(twins)
