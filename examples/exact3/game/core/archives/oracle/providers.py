"""Additional skip controls for the caller's typed providers. Run after check.sh."""
import os
from pathlib import Path
import subprocess
import sys

out = Path(sys.argv[1]).resolve()
paired = out / 'paired'
os.chdir(paired)
os.environ['CARGO_PKG_NAME'] = 'exact-game-core'
fixture = Path(os.environ['RUST_TREE'], 'game/core/tests/frozen_snapshot_018.rs').read_text()
game = fixture[fixture.index('mod content_and_paged_game'):fixture.index('#[test]')]
Path('providers.rs').write_text('''
use exact_game_core::{components, Component, Content, Data, Game, Identity, Input,
    PagedMap, PagedVec, Registration, Sim, World, AutosaveTracker, assemble_autosave};
use exact_game_durable::FaultStore;
''' + game + '''
fn main() {
    use content_and_paged_game::{G, Palette};
    let content = Content::default();
    let digest = content.add(exact_game_core::data::encode(&Palette {
        entries: [1,2,3,4,5,6,7,8]
    }));
    let mut sim = Sim::new_with::<G>(128,9,Identity {logic:7,content:3},
        &content,&[(Palette::ID,digest)]).unwrap();
    let frozen = sim.freeze();
    println!("{:?}",frozen.supplied_content());
    println!("{}",frozen.open::<G>().unwrap().hash());
    let mut store = FaultStore::default();
    let mut tracker = AutosaveTracker::new("x").unwrap();
    for _ in 0..2 {
        let d = tracker.capture_delta(&sim);
        println!("{} {}",d.rows_encoded(),d.spans_encoded());
        println!("{:?}",tracker.commit(&mut store,d));
        println!("{:?}",assemble_autosave(&store,"x"));
        sim.step(1);
    }
}
''')
common = ['rustc','--edition','2021','-Lnative='+str(out),
          *Path('../libs').read_text().splitlines(), *Path('externs').read_text().splitlines()]
stock = Path(os.environ['CARGO_TARGET_DIR'])/'debug/libexact_game_core.rlib'
for name, lib in [('stock', stock), ('archive', 'libbackend.rlib')]:
    subprocess.run([*common, '--extern', 'exact_game_core='+str(lib),
                    'providers.rs','-o','providers-'+name], check=True)
expected = subprocess.check_output(['./providers-stock'])
assert subprocess.check_output(['./providers-archive']) == expected
for op in ['pin', 'page', 'resource_reply', 'count_span', 'resource', 'header', 'expand', 'ack']:
    entry = 'gc_archives_'+op
    r = subprocess.run(['./providers-archive'], env={**os.environ,'SKIP_ENTRY':entry},
                       capture_output=True, timeout=30)
    assert ('skipped '+entry).encode() in r.stderr, entry
    assert r.returncode or r.stdout != expected, entry
    print(entry,'refused')
