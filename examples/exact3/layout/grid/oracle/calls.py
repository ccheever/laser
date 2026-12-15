"""Count entries in generated Rust bindings, in a separate untimed comparison."""
import csv
import os
import re
from pathlib import Path


def add_counters(bindings):
    names = []
    # All generated entry definitions have a one-line signature. Imported
    # symbols have a semicolon and no body. Exclude error translation.
    pattern = re.compile(r'(?m)^[ \t]*pub fn (?:r#)?(\w+)\([^\n;]*\)[^\n;{]*\{')
    for file in sorted(bindings.glob('*.rs')):
        if file.name == 'build.rs':
            continue
        group = 'names' if file.stem == 'lib' else file.stem

        def enter(match):
            if match[1] == 'from_status':
                return match[0]
            n = len(names)
            names.append((group, match[1]))
            return match[0] + f'\ncrate::CALLS[{n}].fetch_add(1, core::sync::atomic::Ordering::Relaxed);'

        file.write_text(pattern.sub(enter, file.read_text()))
    assert names and len(names) == len(set(names)), 'binding names must be unambiguous'
    with (bindings/'lib.rs').open('a') as out:
        out.write(f"""
use core::sync::atomic::AtomicU64;
pub static CALLS: [AtomicU64; {len(names)}] = [const {{AtomicU64::new(0)}}; {len(names)}];
""")
    return names


def profile(run, root, rust, work, flags, libs, names):
    lanes = (rust/'layout/grid/tests/grid_lanes.rs').read_text().split('#[test]')[0]
    (work/'lane_fixture.rs').write_text(lanes[lanes.index('use core::pin'):])
    os.environ['GRID_REF'] = str(rust/'layout/grid')
    rows = []
    for group, modes in [
        ('geometry', ['joined-solve']),
        ('lanes', ['lane-resume', 'lane-cold']),
        ('lane_updates', ['joined-append', 'joined-resize']),
        ('patch', ['joined-sparse', 'joined-dense']),
        ('position', ['joined-position']),
        ('simple', ['joined-fixed', 'joined-flex']),
    ]:
        source = root/group/'oracle'/('joined.rs' if group=='lanes' else 'bench.rs')
        code = source.read_text()
        assert code.count('fn main() {') == 1
        code = code.replace('fn main() {', 'fn exercise() {')
        code = code.replace('include!("adapter/style.rs")', f'include!(r"{source.parent}/adapter/style.rs")')
        code += """
fn main() {
    exercise();
    for (index, n) in gd_native::CALLS.iter().enumerate() {
        let count = n.load(core::sync::atomic::Ordering::Relaxed);
        if count != 0 { println!("{index},{count}"); }
    }
}
"""
        test = work/(group+'_calls.rs')
        test.write_text(code)
        exe = test.with_suffix('')
        extra = ['--extern=exact_layout_block='+str(libs['exact_layout_block'])] if group in ('patch','simple') else []
        run('rustc',test,*flags,*extra,'-o',exe,cwd=rust)
        for mode in modes:
            expected = run(exe,mode,'rust').splitlines()
            actual = run(exe,mode,'k').splitlines()
            assert len(expected)==1 and expected[0]==actual[0] and len(actual)>1,mode
            total = 0
            for row in actual[1:]:
                index,count = map(int,row.split(','))
                rows.append((mode,*names[index],count))
                total += count
            print(mode, total, 'binding entries', flush=True)
    with (root/'oracle/binding-calls.csv').open('w') as output:
        writer = csv.writer(output,lineterminator='\n')
        writer.writerow(['workload','module','function','entries'])
        writer.writerows(sorted(rows))
