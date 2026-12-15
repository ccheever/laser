"""Log the as_any calls made by the unmodified World, including the final downcast."""
from pathlib import Path
import os

here = Path(__file__).parent
text = (Path(os.environ['RUST_TREE'])/'game/core/tests/boundary.rs').read_text()
for result, access in [('Any', 'false'), ('mut Any', 'true')]:
    signature = ('fn as_any(&self) -> &dyn Any {' if result == 'Any' else
                 'fn as_any_mut(&mut self) -> &mut dyn Any {')
    assert text.count(signature) == 1
    text = text.replace(signature, signature + '\n                visited(stringify!($t), ' + access + ');')
for expr in ('w.capability::<Probe>().ticks.clone()', 'w.capability_mut::<Probe>().write = true',
             'w.capability_mut::<Probe>().panic = true'):
    assert text.count(expr) == 1
    write = 'true' if '_mut' in expr else 'false'
    text = text.replace(expr, f'traced("Probe,Dropper", "Probe", {write}, || {expr})')
Path('lookup.rs').write_text(text + '\n' + (here/'seed.rs').read_text())
