"""Observe the EntityMap part of cow_paging_020, including the reloaded map."""
from pathlib import Path
import os

here = Path(__file__).parent
text = (Path(os.environ['RUST_TREE'])/'game/core/tests/cow_paging_020.rs').read_text()
for old, after in [
    ('let e0 = w.spawn(Tag);', 'entry("spawn", e0, 0);'),
    ('let e1 = w.spawn(Tag);', 'entry("spawn", e1, 0);'),
    ('notes.map.insert(e0, 100);', 'entry("put", e0, 100);'),
    ('notes.map.insert(e1, 200);', 'entry("put", e1, 200);'),
    ('w.despawn(e0);', 'entry("despawn", e0, 0);'),
    ('let _e0_reused = w.spawn(Tag);', 'entry("spawn", _e0_reused, 0);'),
    ('let saved = sim.save();', 'contents("save", &sim.world().resource::<Notes>().map);'),
    ('assert_eq!(reloaded.hash(), sim.hash());', 'contents("load", &reloaded.world().resource::<Notes>().map);'),
    ('remaining = notes.map.len();', 'log(&format!("prune {pruned_count}")); contents("after", &notes.map);'),
]:
    assert text.count(old) == 1, old
    text = text.replace(old, old + '\n            ' + after)
text = text.replace('    let mut sim = Sim::new::<EntityMapGame>', '    log("begin");\n    let mut sim = Sim::new::<EntityMapGame>')
Path('entities.rs').write_text(text + '\n' + (here/'seed.rs').read_text())
