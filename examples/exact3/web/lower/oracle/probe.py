"""Verify actual adapter dispatch with a disabled binding at each call site."""
import json, os, re, subprocess
from pathlib import Path
from integration import adapter, patch, shared_module


def probe(work,rust):
    tree=work/'probe'
    src=tree/'web/src'
    src.mkdir(parents=True,exist_ok=True)
    patch(tree,rust)
    paths=tree/'modules.rs'
    paths.write_text(shared_module('file_map')+''.join(f'#[path={json.dumps(str(src/("expr_"+name+".rs")))}] mod {name};\n'
                             for name in ['calls','helpers']))
    bindings=tree/'observed.rs'
    data=(work/'weblower.rs').read_text()
    names=set()
    for file in ['calls','helpers','files','reasons','fold','closure','facts','fields','publish','validate','analysis']:
        names.update(re.findall(r'lower_abi::(\w+)', (adapter/(file+'.rs')).read_text()))
    for name in sorted(names):
        fault=f'if std::env::var("SKIP_LOWER").as_deref()==Ok("{name}") {{ eprintln!("skipped {name}"); return Err(LaserError::OverflowTrap); }}'
        data,n=re.subn(r'(?m)^pub fn '+name+r'\([^\n]+ \{$',lambda m:m[0]+'\n    '+fault,data)
        assert n==1,name
    bindings.write_text(data)
    binary=tree/'probe'
    env=dict(os.environ,PROBE_BINDINGS=str(bindings),PROBE_PATHS=str(paths))
    args=['rustc','--edition=2021','-O','-Cpanic=abort','@'+str(work/'link.args'),
          'oracle/probe.rs','-L',str(work),'-lstatic=weblower','-o',str(binary)]
    subprocess.run(args,env=env,check=True)
    checked=int(subprocess.check_output([binary],cwd=tree))
    assert checked==sum(row.split()[0] in ('source','call','defs','concat','file','reuse')
                        for row in Path('oracle/vectors.txt').read_text().splitlines())+sum(
                            row.startswith(('reasons ','fold ','field ','publish ','validation ','hint ')) for row in Path('oracle/vectors.extra').read_text().splitlines())
    for name in sorted(names):
        p=subprocess.run([binary],cwd=tree,env=dict(env,SKIP_LOWER=name),capture_output=True,text=True)
        assert p.returncode==91 and f'skipped {name}' in p.stderr,name
    result={'command':'./check.sh probe','compiler_pin':os.environ['K_PIN'],
            'vectors':checked,'refused_skips':sorted(names)}
    Path('oracle/probe.json').write_text(json.dumps(result,indent=2)+'\n')
    return result


if __name__=='__main__':
    print(probe(Path(os.environ['TMPDIR']),Path(os.environ['RUST_TREE'])))
