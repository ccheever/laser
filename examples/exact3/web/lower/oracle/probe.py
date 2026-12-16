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
    names=sorted({name for file in adapter.glob('*.rs')
                  for name in re.findall(r'lower_abi::(\w+)',file.read_text())})
    assert names
    for name in sorted(names):
        fault=f'if std::env::var("SKIP_LOWER").as_deref()==Ok("{name}") {{ eprintln!("skipped {name}"); return Err(LaserError::OverflowTrap); }}'
        data,n=re.subn(r'(?m)^pub fn '+name+r'\([^\n]+ \{$',lambda m:m[0]+'\n    '+fault,data)
        assert n==1,name
    # Corrupt the first byte after a successful K write. These checks
    # also fail if Rust calls K but returns its own reconstructed answer.
    writers=['web_lower_artifact','web_lower_publish','web_lower_review','web_lower_sha256']
    for name in names:
        start=data.index('pub fn '+name+'(')
        end=data.index('\n}',start)
        at=data.index('    Ok(out_ret)',start,end)
        fault=f'    if out_ret>0 && std::env::var("SKIP_LOWER").as_deref()==Ok("replace-{name}") {{ eprintln!("replaced {name}"); dst[0]^=1; }}\n'
        if name not in writers:
            marker=f'eprintln!("replaced {name}");'
            rettype=re.search(r'-> Result<(\w+), LaserError>',data[start:end])[1]
            changed='!out_ret' if rettype=='bool' else 'out_ret ^ 1'
            # Truncating at capacity+1 leaves a Vec unchanged. Remove one
            # byte for a positive length to guarantee a different value.
            if rettype=='i64': changed='if out_ret>0 {out_ret-1} else {out_ret ^ 1}'
            fault=f'    if std::env::var("SKIP_LOWER").as_deref()==Ok("replace-{name}") {{ {marker} return Ok({changed}); }}\n'
        data=data[:at]+fault+data[at:]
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
    for name in names:
        p=subprocess.run([binary],cwd=tree,env=dict(env,SKIP_LOWER='replace-'+name),capture_output=True,text=True)
        assert p.returncode==91 and f'replaced {name}' in p.stderr,name
    result={'refused_replacements':names,'command':'./check.sh probe','compiler_pin':os.environ['K_PIN'],
            'vectors':checked,'refused_skips':sorted(names)}
    Path('oracle/probe.json').write_text(json.dumps(result,indent=2)+'\n')
    return result


if __name__=='__main__':
    print(probe(Path(os.environ['TMPDIR']),Path(os.environ['RUST_TREE'])))
