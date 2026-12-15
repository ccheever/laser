"""Preserve original checkpoint assertions and insert whole-column observations."""
from pathlib import Path
import os

here = Path(__file__).parent
text = (Path(os.environ['RUST_TREE'])/'game/core/tests/miri.rs').read_text()
a = text.index('fn a_checkpoint_guards')
b = text.index('mod owning {')
case = text[a:b]
for tag, (marker, name) in enumerate([
    ('sim.hold_confirmation();', 'sim'),
    ('sim.step(2);', 'sim'),
    ('    });\n    sim.step(1);', 'edit'),
    ('assert_ne!(sim.hash(), before);', 'sim'),
    ('early.step(2);', 'early'),
    ('late.step(1);\n    // A fork', 'first_late'),
    ('sim.present(&Settings::default());', 'sim'),
    ('sim.restore(&checkpoint).unwrap();', 'sim'),
    ('assert_eq!(wide.hash(), before);', 'wide'),
    ('wide.step(1);', 'wide'),
    ('assert_eq!(wide.hash(), sim.hash());', 'sim'),
    ('assert_eq!(late.hash(), late.hash_uncached());', 'late'),
]):
    assert case.count(marker) == 1, marker
    if name == 'edit':
        case = case.replace(marker, '    });\n    body_snapshot(&sim, 2);\n    sim.step(1);')
    elif name == 'first_late':
        case = case.replace(marker, 'late.step(1);\n    body_snapshot(&late, 5);\n    // A fork')
    else:
        case = case.replace(marker, marker + f'\n    body_snapshot(&{name}, {tag});')
case = case.replace('    sim.present(&Settings::default());',
                    '    let report = sim.present(&Settings::default());\n    published(&sim, &report);')
Path('miri.rs').write_text(text[:a] + case + text[b:] + (here/'observe.rs').read_text())
