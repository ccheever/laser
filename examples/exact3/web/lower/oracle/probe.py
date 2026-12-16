"""Verify actual adapter dispatch with a disabled binding at each call site."""
import csv, json, os, re, subprocess
from pathlib import Path
from integration import adapter, patch, shared_module


def inventory():
    with Path('oracle/entries.tsv').open() as f:
        claims=list(csv.DictReader(f,delimiter='\t'))
    coverage={r['rust_path']:r for r in csv.DictReader(Path('coverage.csv').open()) if r['kind']=='src'}
    assert set(coverage)=={r['rust_path'] for r in claims}
    names=sorted(r['binding'] for r in claims)
    assert len(names)==len(set(names))
    assert len(set(names)-{'web_lower_concat_chunk'})==30
    assert set(names)==set(re.findall(r'require_call!\((\w+),',Path('oracle/dispatch.rs').read_text()))
    for row in claims:
        owner=row['k_path']
        assert owner in coverage[row['rust_path']]['k_paths'].split(),row
        assert 'pub fn '+row['binding']+'(' in Path(owner).read_text(),row
    for file in adapter.glob('*.rs'):
        expected={r['binding'] for r in claims if r['adapter']==file.name}
        found=set(re.findall(r'lower_abi::(\w+)',file.read_text()))
        assert found==expected,(file,'missing',expected-found,'extra',found-expected)
    assert all((adapter/r['adapter']).is_file() for r in claims)
    return names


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
    names=inventory()
    original=tree/'original_concat.rs'
    h=(rust/'web/src/expr_helpers.rs').read_text()
    original.write_text(h[h.index('pub(crate) fn concat_fits'):])
    paths.write_text(paths.read_text()+''.join(f'#[path={json.dumps(str(path))}] mod {name};\n'
        for name,path in [('original_calls',rust/'web/src/expr_calls.rs'),('original_concat',original)]))
    for name in sorted(names):
        fault=f'if std::env::var("SKIP_LOWER").as_deref()==Ok("{name}") {{ eprintln!("skipped {name}"); return Err(LaserError::OverflowTrap); }}'
        fault+=f'\n    crate::observed("{name}");'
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
    for name in names:
        p=subprocess.run([binary],cwd=tree,env=dict(env,RUST_ANSWER=name),capture_output=True,text=True)
        assert p.returncode==92 and f'missing K call {name} with correct result' in p.stderr,(name,p.stderr)
    result={'refused_rust_answers':names,'refused_replacements':names,'command':'./check.sh probe','compiler_pin':os.environ['K_PIN'],
            'vectors':checked,'refused_skips':sorted(names)}
    Path('oracle/probe.json').write_text(json.dumps(result,indent=2)+'\n')
    return result


if __name__=='__main__':
    print(probe(Path(os.environ['TMPDIR']),Path(os.environ['RUST_TREE'])))
