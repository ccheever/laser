"""Keep sampling.rs available to the tests that compile the reference apart."""
import os, re, shutil
from pathlib import Path
src=Path(os.environ["RUST_TREE"])
out=Path.cwd()
dst=out/'integrated'
shutil.copytree(src,dst,symlinks=True)
core=dst/'game/core/src'
shutil.copyfile(Path(__file__).with_name('deadlines.rs'),core/'deadlines.rs')
with (core/'sample_adapter.rs').open('w') as stream:
    print('pub const TEXT: &str=include_str!(env!("MOTION_TEXT"));',file=stream)
    functions=re.findall(r'pub fn gc_sampling_(exact_track_\w+)\(([^)]*)\)->(\w+):',Path('sampling.lsrk').read_text())
    assert len(functions)==8
    for name,args,ret in functions:
        vals=','.join(arg.split(':')[0] for arg in args.split(','))
        gate = {
            'exact_track_past': 'accept_past(tick_hi,start_hi)',
            'exact_track_fraction': 'accept_fraction(tick_lo,tick_hi,phase,start_lo,start_hi,start_phase,ticks)'
        }.get(name)
        guard = f'assert!(crate::motion::gc_sampling_{gate}.unwrap(), "attempt to subtract with overflow");' if gate else ''
        print(f'pub fn {name}({args})->{ret}{{ {guard} crate::motion::gc_sampling_{name}({vals}).unwrap() }}',file=stream)
lib=core/'lib.rs'
lib.write_text(lib.read_text().replace('pub mod sampling;', '#[path="sample_adapter.rs"]\npub mod sampling;')+'''
#[cfg(debug_assertions)]
#[allow(dead_code)]
fn motion_check_borrow(s: &Sim) -> impl Iterator<Item=(&Owner, u64, Tick)> + '_ {
    s.running()
}
#[allow(unsafe_code,unused_imports,dead_code)]
mod motion {
    #[link(name="motion", kind="static")]
    extern "C" {}
    include!(env!("MOTION_ABI"));
}
''')
for path in (dst/'game').rglob('*.rs'):
    if 'tests' in path.parts or path.name.endswith('_tests.rs'):
        assert path.read_bytes()==(src/path.relative_to(dst)).read_bytes()
