"""@ref LLP 0046.045.007#revision-after-panel-review — inspect existing controls."""
from pathlib import Path
import shutil
import subprocess as sp
import sys

if not __debug__:
    raise RuntimeError('Use Python with assertions enabled')

src = Path(__file__).resolve().parents[2]/'ibex3/bytecode'
sys.path.insert(0,str(src))
import cache_trial
import imports


def invoke(d,*args,output):
    with (d/output).open('w') as log:
        sp.run(args,cwd=d,stdout=log,check=True)


def supplement(d):
    def replace(file,before,after):
        p=d/file
        code=p.read_text()
        assert code.count(before)==1
        p.write_text(code.replace(before,after))

    # Match the defensive status on invalid *successful* widths as well.
    replace('main.rs','assert!(n != 0 && n <= code.len() - pc);',
            '''if n==0 || n>code.len()-pc {
            return CacheUse {pc:pc as u32,status:5,wire,distinct:false};
        }''')
    replace('imports.rs','    compare!(copied, copied);','''
    compare!(copied, copied);
    compare!(direct, copied);
    pairs::pair(action, name, "tuned-copied",
        || {for &code in black_box(codes) { black_box(direct_rust(black_box(code))); }},
        walk!(copied));
    pairs::pair(action, name, "tuned-direct",
        || {for &code in black_box(codes) { black_box(direct_rust(black_box(code))); }},
        walk!(direct));''')
    cmd=['cargo','+1.99.1','build','--release','--offline','--quiet','--features']
    apps=sorted(d.glob('*.ibc'))
    assert len(apps)==2
    for name,features in [('timed','imports'),('count','imports,memory')]:
        sp.run([*cmd,features],cwd=d,check=True)
        exe=d/name
        shutil.copy(d/'target/release/compare',exe)
        invoke(d,exe,'check',*apps,output=name+'.check')
        if name=='timed':
            for symbol in ['_laser_cache_use','_copied_cache_use','_direct_cache_use']:
                invoke(d,'llvm-objdump','-d','--disassemble-symbols='+symbol,exe,output=symbol+'.s')
        else:
            invoke(d,exe,'memory',*apps,output='memory.log')


if __name__=='__main__':
    root,work = [Path(p).resolve() for p in sys.argv[1:]]
    work.mkdir()
    for order in ('normal','reverse'):
        d=work/order
        d.mkdir()
        cache_trial.run(root,d,True,imports,order=='reverse')
        supplement(d)
