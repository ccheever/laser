"""Log the Anchor case without changing the order, panic or assertion code."""
from pathlib import Path
import os

here = Path(__file__).parent
fixture = Path(os.environ['RUST_TREE']) / 'game/core/tests/miri.rs'
source = fixture.read_text()
for old, after in [
    ('let mut held = w.require_mut::<Anchor>(entities[0]);',
     'record(1, entities[0], held.0, 0);'),
    ('held.0 = 9;', 'record(2, entities[0], held.0, 0);'),
    ('assert!(why.contains("`Anchor` is written by the borrow"), "{why}");',
     'record(6, entities[0], 0, 2); std::fs::write("page.txt", why.replace(file!(), "miri.rs")).unwrap();'),
    ('held.0 = 10;', 'record(2, entities[0], held.0, 0);'),
    ('drop(held);\n        // A query', None),
    ('"two mutable terms over one column iterated"\n            );',
     'record(7, entities[0], 0, 2);'),
    ('assert_eq!(w.require::<Anchor>(entities[0]).0, 10);',
     'record(4, entities[0], w.require::<Anchor>(entities[0]).0, 0);'),
]:
    assert source.count(old) == 1, old
    if after is None:
        source = source.replace(old, 'drop(held);\n        record(3, entities[0], 0, 0);\n        // A query')
    else:
        source = source.replace(old, old + '\n        ' + after)
start = 'fn a_held_row_refuses_a_page_read_and_a_refused_query_is_refused_again() {'
source = source.replace(start, start + '\n    record(0, Entity::default(), 0, 0);')
# Keep all original assertions. Take a separate uncached digest before
# restoring the checkpoint to observe generation reuse and Anchor(9).
observations = [
    ('    assert_eq!(sim.hash(), sim.hash_uncached());\n    free(&mut sim, &entities);',
     '    anchor_hash(0, sim.hash(), sim.hash_uncached());\n', True),
    ('    let (checkpoint, before) = (sim.checkpoint(), sim.hash());',
     '\n    anchor_hash(1, before, sim.hash_uncached());', False),
    ('    sim.restore(&checkpoint).unwrap();\n    let w = sim.world();',
     '    anchor_hash(2, sim.hash(), sim.hash_uncached());\n', True),
    ('    assert_eq!((sim.hash(), sim.hash_uncached()), (before, before));\n}\n\n#[path = "lending.rs"]',
     '    anchor_hash(3, sim.hash(), sim.hash_uncached());\n', True),
]
for line, extra, prefix in observations:
    assert source.count(line) == 1, line
    source = source.replace(line, extra + line if prefix else line + extra)
source += """
fn anchor_hash(tag: u32, cached: u64, uncached: u64) {
    use std::io::Write;
    assert_eq!(cached, uncached);
    writeln!(std::fs::OpenOptions::new().create(true).append(true)
        .open("anchors.txt").unwrap(), "{tag} {} {cached} {uncached}", Anchor::ID).unwrap();
}
"""
Path('miri.rs').write_text(source + '\n' + (here / 'seed.rs').read_text())
