"""Tap the byte argument at each public load in the pinned fixtures.
All original assertions still run. The separate integrated suite has no taps.
"""
from pathlib import Path
import os
import re

tests = Path(os.environ['RUST_TREE'])/'game/core/tests'
for name in ['save_loading', 'save_evolution_017']:
    body=(tests/(name+'.rs')).read_text()
    body, hits = re.subn(r'(Sim::load(?:_reported)?::<[^\n(]+>\()([&\w.()]+?)(\)\.(?:err|unwrap|is_err)\(\)|\)\s*[,\n])',
                         r'\1crate::capture(\2)\3', body)
    assert hits == body.count('Sim::load'), (hits, body.count('Sim::load'))
    Path(name+'.rs').write_text(body)
with Path('save_loading.rs').open('a') as f:
    f.write('\n#[test] fn project_made(){crate::project(&made());}\n')
