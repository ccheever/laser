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
    ('let saved = sim.save();', '''contents("save", &sim.world().resource::<Notes>().map);
        std::fs::write("notes.save", &saved).unwrap();'''),
    ('assert_eq!(reloaded.hash(), sim.hash());', '''contents("load", &reloaded.world().resource::<Notes>().map);
        std::fs::write("notes.hashes", format!("{} {}\\n", sim.hash(), reloaded.hash())).unwrap();'''),
    ('remaining = notes.map.len();', 'log(&format!("prune {pruned_count}")); contents("after", &notes.map);'),
]:
    assert text.count(old) == 1, old
    text = text.replace(old, old + '\n            ' + after)
text = text.replace('    let mut sim = Sim::new::<EntityMapGame>', '    log("begin");\n    let mut sim = Sim::new::<EntityMapGame>')
for old, after in [
    ('assert_eq!(changed, vec![1234]);', """
    map_event(&[2000, 1234, 0, *before.get(&1234).unwrap(), *map.get(&1234).unwrap(),
        map.directory_work().counters().pages_copied() as u64,
        map.digest(true), map.digest(false), u64::from(changed[0])]);"""),
    ('assert_eq!(map.get(&5000), Some(&50_000));',
     'map_event(&[*map.get(&1234).unwrap(), *map.get(&5000).unwrap()]);'),
    ('assert_eq!(map.len(), 10);', 'retained(&map);'),
    ('assert!(set.contains_key(&1) && !set.contains_key(&2) && set.contains_key(&3));', """
    map_event(&[ran as u64, set.len() as u64, set.digest(true), set.digest(false)]);"""),
    ('// 5. Panic inside', None),
    ('assert_eq!(clean.get(&2), Some(&20));', """
    map_event(&[clean.len() as u64, *clean.get(&1).unwrap() as u64,
                *clean.get(&2).unwrap() as u64, clean.digest(false),
                init_failure.is_err() as u64, pred_failure.is_err() as u64,
                u64::from(visits[0]), u64::from(visits[1])]);"""),
]:
    assert text.count(old) == 1, old
    if after is None:
        text = text.replace(old, 'map_event(&[res.is_err() as u64, check_contains.is_err() as u64]);\n    ' + old)
    else:
        text = text.replace(old, old + '\n    ' + after)
attempt = 'let _ = std::panic::catch_unwind'
assert text.count(attempt) == 2
text = text.replace(attempt, 'let init_failure = std::panic::catch_unwind', 1)
text = text.replace(attempt, 'let mut visits = Vec::new();\n    let pred_failure = std::panic::catch_unwind', 1)
text = text.replace('clean.retain(|k, _| {', 'clean.retain(|k, _| {\n            visits.push(*k);')
text += '\n' + (here.parent/'ergonomics/seed.rs').read_text()
Path('entities.rs').write_text(text + '\n' + (here/'seed.rs').read_text())
