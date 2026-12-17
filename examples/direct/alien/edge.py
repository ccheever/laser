"""@ref LLP 0046.045.008#revision-after-panel-review — checked placement only.
Reuse the Ibex3 paired harness. No changes to the engine or installed compiler.
"""
import json
from pathlib import Path
import shutil
import subprocess as sp
import sys

if not __debug__:
    raise RuntimeError('Use Python with assertions enabled')

here = Path(__file__).resolve().parent
sys.path.insert(0,str(here.parents[1]/'ibex3/bytecode'))
import walk
from walk import LASER, HERE


def once(src, old, new):
    if src.count(old)!=1:
        raise ValueError(old)
    return src.replace(old,new)


def extracted():
    src = (HERE/'carry.lsrk').read_text()
    helper = """record Right:
  a: u64
  b: u64
  c: u64
  d: u64

fn right_row(words:Slice[u64], at:u32)->Right:
  facets no_gc, fuel
  certify no_alloc
  let row=words.tail(at)
  let a=row[0]
  let b=row[1]
  let c=row[2]
  let d=row[3]
  return Right(a:,b:,c:,d:)

"""
    src = once(src,'const NONE:',helper+'const NONE:')
    old = '          let right=incoming.tail(b)\n'
    new = '          let right=right_row(words:incoming,at:b)\n'
    for i,f in enumerate('abcd'):
        old += f'          m{i}=m{i}|right[{i}]\n'
        new += f'          m{i}=m{i}|right.{f}\n'
    return once(src,old,new)


def emit(w, name, src, force=False):
    d = w/name
    f = w/'walk.lsrk'
    f.write_text(src)
    flags = ['--force-all-checks'] if force else []
    report = sp.check_output([LASER,'build',f,'--release','--lean',
        *(['--portable-blocks'] if 'unsafe asm' in src else []),
        '--emit-abi',d,'--symbol-prefix',name+'_','--static-lib',d/f'lib{name}.a',
        *flags,'--json'],text=True)
    (d/'source.lsrk').write_text(src)
    (d/'status.json').write_text(report)
    (d/'walk.rs').rename(w/(name+'.rs'))
    (d/f'lib{name}.a').rename(w/f'lib{name}.a')
    r = json.loads(report)
    print(name, r.get('lean_ir'), r.get('checks_emitted'), r.get('elapsed_ms'),flush=True)
    return r


def compile_k(w):
    # Keep one front-end and one C command. Only disposition of the
    # helper changes within plain/carry/portable. The conventional
    # names allow reuse of walk.rs's malformed and partial-pass tests.
    original = (HERE/'carry.lsrk').read_text()
    helper = extracted()
    masks = set()
    for name, source, hint in [
        ('plain',helper,'noinline'), ('carry',helper,''), ('portable',helper,'always_inline'),
        ('exact',original,''), ('replay',helper,''), ('prior',walk.carry_sources()['carry'],'')]:
        r = emit(w,name,source,name=='replay')
        if name in ('plain','carry','portable'):
            masks.add(tuple(r[k+'_blake3'] for k in ('ir','witness','mask')))
        d = w/name
        c = (d/'walk.c').read_text()
        if hint:
            start = f'static uint32_t {name}_right_row('
            assert c.count(start)==2
            c = c.replace(start,f'static __attribute__(({hint})) uint32_t {name}_right_row(')
        (d/'timed.c').write_text(c)
        sp.run(['clang','-std=c11','-O3','-ffp-contract=off','-fno-fast-math',
                '-fno-strict-aliasing','-Werror=unknown-attributes','-c',d/'timed.c',
                '-o',d/'timed.o'],check=True)
        archive = w/f'lib{name}.a'
        archive.rename(d/'original.a')
        sp.run(['ar','rcs',archive,d/'timed.o'],check=True)
    assert len(masks)==1, masks


def controls(w):
    # Reuse the existing checked solver and engine comparison in
    # isolation. Keep four change accumulators in both Rust versions.
    # Use CARRY only to control the right-hand call in broad mode.
    src = w/'sources'
    src.mkdir()
    for f in ['walk.rs','walk_checks.rs','walk_snapshots.rs','walk_graph.rs',
              'walk_compact.rs','pairs.rs']:
        shutil.copy(HERE/f,src)
    path = src/'walk_graph.rs'
    graph = once(path.read_text(),'(broad && CARRY) ||', 'broad ||')
    graph = once(graph,'let other = get(b);',
        'let other = if CARRY { get(b) } else { outside(incoming, b) };')
    path.write_text(graph + """
#[inline(never)]
fn outside(rows: &[Row], at: u32) -> Row {
    rows[(at / 4) as usize]
}
""")
    main = src/'walk.rs'
    text = once(main.read_text(),'let mut histogram =', '''let (mut left,mut right,mut exceptions)=(0usize,0usize,0usize);
            let mut histogram =''')
    text = once(text,'if a != u32::MAX && b == u32::MAX && s == e {','''
                    left += usize::from(a != u32::MAX && a as usize != 4*(i+1))*log.len();
                    right += usize::from(b != u32::MAX)*log.len();
                    exceptions += (e-s) as usize/2*log.len();
                    if a != u32::MAX && b == u32::MAX && s == e {''')
    text = once(text,'let graph_bytes: usize', '''println!("visits {name} nonadjacent={left} right={right} handlers={exceptions}");
            let graph_bytes: usize''')
    text = once(text,'("rows_noise", flat as Solver, flat as Solver),','''
            ("rows_noise", flat as Solver, flat as Solver),
            ("rows_boundary", plain as Solver, portable as Solver),
            ("rows_ordinary", carry as Solver, portable as Solver),
            ("rows_extraction", exact as Solver, carry as Solver),
            ("rows_rust_call", flat as Solver, carried as Solver),
            ("rows_unchanged", carried as Solver, exact as Solver),''')
    text = once(text,'evaluate!(kplain, flat);','''evaluate!(kplain, flat);
        if !check {
            let outline=ids.clone().map(|i|kplain::analyze::analyze_function(&m,i).unwrap()).collect::<Vec<_>>();
            let inline=ids.clone().map(|i|kportable::analyze::analyze_function(&m,i).unwrap()).collect::<Vec<_>>();
            measure!("live_boundary",live!(kplain,&outline),live!(kportable,&inline));
            measure!("analysis_boundary",analysis!(kplain),analysis!(kportable));
        }''')
    main.write_text(text)
    walk.HERE = src


def main(root,w):
    w.mkdir()
    compile_k(w)
    controls(w)
    libs = walk.engine(root)
    apps = []
    for name in ('mini-react-runtime','sloppy-react-dashboard'):
        app = w/(name+'.ibc')
        sp.run([libs['ibex3c'],root/f'bench/apps/{name}.tsx','-o',app],check=True)
        apps.append(app)
    walk.compile_engines(root,w,libs,True)
    for order in ('normal','reverse','memory'):
        exe=walk.link(w,libs,order,True)
        with (w/(order+'.check')).open('w') as out:
            sp.run([exe,'check',*apps],check=True,stdout=out)
        print(order,flush=True)


if __name__=='__main__':
    main(*[Path(p).resolve() for p in sys.argv[1:]])
