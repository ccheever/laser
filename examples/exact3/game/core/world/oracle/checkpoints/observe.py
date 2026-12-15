"""Log the original restore schedule, held checkpoints and first seeded divergences."""
from pathlib import Path
import os
import shutil

tests = Path(os.environ['RUST_TREE']) / 'game/core/tests'
source = (tests/'dense.rs').read_text()
for marker, observe in [
    ('fn same_world(fault: Option<Fault>) -> Check {', '''
    use std::io::Write;
    let suffix = match fault {
        None => "ordinary", Some(Fault::DenseLendShared) => "lent",
        Some(Fault::DenseShortRun) => "short", _ => unreachable!(),
    };
    let mut f = std::fs::File::create(format!("trace-{TICKS}-{suffix}.txt")).unwrap();'''),
    ('a.restore(ca).map_err(|e| e.to_string())?;', '''
                writeln!(f, "restore {} {}", tick, at).unwrap();'''),
    ('held.push((tick, a.checkpoint(), b.checkpoint()));', '''
                writeln!(f, "hold {} {} {}", layout.n, tick, held.len()).unwrap();'''),
    ('if tick == SAVE {', '''
                if fault.is_none() {
                    let path = format!("save-{TICKS}-{}-{tick}", layout.n);
                    std::fs::write(&path, a.save()).unwrap();
                    std::fs::write(format!("{path}.raw"), a.save_uncompressed()).unwrap();
                }'''),
    ('let (ha, hb) = (a.hash(), b.hash());', '''
            writeln!(f, "tick {} {} {} {}", layout.n, tick, ha, hb).unwrap();'''),
]:
    assert source.count(marker) == 1
    source = source.replace(marker, marker + observe)
marker = 'if a.save() != b.save() {'
assert source.count(marker) == 1
source = source.replace(marker, """
        if fault.is_none() {
            let path = format!("save-{TICKS}-{}-{tick}", layout.n);
            std::fs::write(&path, a.save()).unwrap();
            std::fs::write(format!("{path}.raw"), a.save_uncompressed()).unwrap();
        }
        """ + marker)
start = source.index('fn same_world(')
end = source.index('#[test]', start)
small = source[start:end].replace('fn same_world(', 'fn small_world(')
small = small.replace('in LAYOUTS', 'in [Layout::of(1, false, false)]')
small = small.replace('use std::io::Write;', '''
    const TICKS: u32 = 8;
    const SAVE: u32 = 4;
    const RESTORE: u32 = 6;
    const EVERY: u32 = 1;
    use std::io::Write;''')
Path('dense.rs').write_text(source + small + '''
#[test]
fn small_checkpoint() {
    small_world(None).unwrap();
    assert!(small_world(Some(Fault::DenseLendShared)).unwrap_err().contains("tick 5 "));
    assert!(small_world(Some(Fault::DenseShortRun)).unwrap_err().contains("hashes"));
}
''')
shutil.copytree(tests/'dense', 'dense')
