"""Run after the full check. Emit paired visitor timings and per-process RSS."""
from check import *

def compare(work,oracle,tree):
    d=work/'wide'
    (d/'wc').mkdir(parents=True,exist_ok=True)
    folder=tree/'contract/lower/src/warnings'
    for f in ['states.rs','svg.rs']:
        shutil.copyfile(folder/f,d/f)
    helpers=folder.with_suffix('.rs').read_text()
    (d/'literal.inc').write_text(original(helpers,"fn literal<'a>","\n}")+"\n}\n")
    adapter=oracle/'adapter'
    shutil.copyfile(adapter/'tree.rs',d/'wc/tree.rs')
    prefix,body=(adapter/'mod.rs').read_text().split('// HARVEST')
    bridge=prefix+body.split('// ADAPTER')[1]
    (d/'wc/mod.rs').write_text(bridge.replace('mod counts;','').replace('use wc_ffi as api','use crate::wc_ffi as api'))
    shutil.copyfile(oracle/'wide.rs',d/'wide.rs')
    libs={r['target']['name']:Path(f) for r in map(json.loads,(work/'artifacts.jsonl').read_text().splitlines())
          if r['reason']=='compiler-artifact' for f in r['filenames'] if f.endswith(('.rlib','.so','.dylib'))}
    args=['rustc','--edition=2021','-Cpanic=abort','-O','-Awarnings','wide.rs','-L..','-lstatic=content']
    for directory in sorted({p.parent for p in libs.values()}):
        args+=['-L','dependency='+str(directory)]
    for name in ['contract_lower','contract_syntax','contract_types']:
        args+=['--extern',name+'='+str(libs[name])]
    run(args,d)
    print(run(['./wide'],d),end='')
    answers=[]
    for arm in ['Rust','K']:
        with (d/'counts.txt').open('w') as stream:
            child=subprocess.Popen(['./wide',arm],cwd=d,stdout=stream)
            _,code,usage=os.wait4(child.pid,0)
            child.returncode=os.waitstatus_to_exitcode(code)
        assert child.returncode==0
        answers.append((d/'counts.txt').read_text())
        print(arm,'peak RSS',usage.ru_maxrss*(1 if sys.platform=='darwin' else 1024),file=sys.stderr)
    assert answers[0]==answers[1]

if __name__=='__main__':
    assert (work/'content.lsrk').read_text()==library.join(work)
    compare(work,oracle,Path(env['RUST_TREE']))
