"""Insert observations only into the original owning row test."""
import os
from pathlib import Path

here = Path(__file__).resolve().parent
source = (Path(os.environ['RUST_TREE'])/'game/core/tests/miri.rs').read_text()
setup = '                w.spawn((Anchor(i), Loose(ManuallyDrop::new(loose)), Fragile(fragile)));'
assert source.count(setup) == 1
source = source.replace(setup, '''                owned_log(&format!("put 0 0 {i} {loose}"));
                owned_log(&format!("put 0 1 {i} {fragile}"));
''' + setup)
begin = source.index('fn a_component_that_is_not_copy')
end = source.index('\n}', begin)
body = source[begin:end]
for before, extra in [
    ('    let (mut sim, entities) = owning();', '''
    owned_view!(0, sim.world());'''),
    ('    let mut fork = sim.fork(ForkBudget { ticks: 1, bytes: 0 }).unwrap();', '''
    owned_log("share 0 1");
    owned_aliases(sim.world(), fork.world(), &entities);'''),
    ("    fork.edit(|w| w.require_mut::<Loose>(entities[1]).0.push('!'));", '''
    owned_log(&format!("push 1 0 {} !", entities[1].index));
    owned_aliases(sim.world(), fork.world(), &entities);
    owned_view!(0, sim.world());
    owned_view!(1, fork.world());'''),
    ('    free(&mut sim, &entities);', '''
    owned_freed(0, sim.world(), &entities);'''),
    ('    free(&mut fork, &entities);', '''
    owned_freed(1, fork.world(), &entities);'''),
    ('    let (checkpoint, before) = (sim.checkpoint(), sim.hash());', '''
    owned_log("share 0 2");'''),
    ('        w.despawn(entities[2]);', '''
        owned_log(&format!("take 0 1 {}", entities[2].index));
        owned_view!(0, &*w);'''),
    ('        w.spawn((Anchor(9), Fragile("late".to_string())));', '''
        w.query::<&Anchor>().for_each_entity(|e, a| {
            if a.0 == 9 { owned_log(&format!("put 0 1 {} late", e.index)); }
        });
        owned_view!(0, &*w);'''),
    ("        w.require_mut::<Fragile>(entities[0]).0.push('!');", '''
        owned_log(&format!("push 0 1 {} !", entities[0].index));
        owned_view!(0, &*w);'''),
    ('    sim.restore(&checkpoint).unwrap();', '''
    owned_log("share 2 0");
    owned_view!(0, sim.world());
    owned_view!(1, fork.world());
    owned_aliases(sim.world(), fork.world(), &entities);'''),
]:
    assert body.count(before) == 1, before
    body = body.replace(before, before + extra)
body = body.replace('    let (mut sim, entities) = owning();',
                    '    owned_log("start");\n    let (mut sim, entities) = owning();')
body += '\n    owned_log("end");'
Path('miri.rs').write_text(source[:begin].removesuffix('#[test]\n') + (here/'record.rs').read_text() + '\n#[test]\n' + body + source[end:])
