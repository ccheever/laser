import gzip, hashlib, json, os, platform, re, shutil, subprocess, sys
from pathlib import Path

root = Path.cwd()
env = os.environ
work = Path(env['CARGO_TARGET_DIR']).resolve().parent/'symbols'
work.mkdir(exist_ok=True)
rust = Path(env['RUST_TREE']).resolve()
laser = env['LASER']
report = dict(host=platform.platform(), exact3_pin=env['EXACT3_PIN'], compiler_pin=env['K_PIN'],
              rustc=subprocess.check_output(['rustc','--version'],text=True).strip(),
              laser=subprocess.check_output([laser,'--version'],text=True).strip(),
              rungs={'1':[], '2':[], '3':[]})
assert report['compiler_pin'] in report['laser']

def run(rung, args, cwd=work):
    cmd=' '.join(map(str,args)).replace(laser,'$LASER').replace(str(root),'$GROUP').replace(str(rust),'$RUST_TREE').replace(str(work),'$WORK')
    print(cmd)
    p=subprocess.run(args,cwd=cwd,stdout=subprocess.PIPE,stderr=subprocess.STDOUT,text=True)
    item=dict(command=cmd,exit=p.returncode)
    report['rungs'][str(rung)].append(item)
    if p.returncode:
        item['output']=p.stdout[-2400:]
        print(p.stdout[:1800],p.stdout[-900:])
        raise RuntimeError(cmd)
    return p.stdout

def assemble():
    print(run(1,['python3','../../../base/refresh.py','vendor/base'],root))
    for f in [*Path('vendor/base').glob('*.lsrk'),Path('../shared.lsrk')]:
        shutil.copyfile(f,work/f.name)
    from join import assemble_group
    from extended import source, imports
    shutil.copyfile('namespace_rows.lsrk',work/'namespace_rows.lsrk')
    src=imports()+assemble_group(root)+source()
    (work/'symbols.lsrk').write_text(src)
    report['source_sha256']=hashlib.sha256(src.encode()).hexdigest()
    log=run(1,[laser,'build','symbols.lsrk','--lean','--release','--emit-abi','abi','--static-lib','libsymbols.a'])
    ok,total=map(int,re.search(r'LEAN (\d+)/(\d+)',log).groups())
    report.update(approved=ok,residual=total-ok)
    exports=re.findall(r'@export_abi\s+pub fn (cli_\w+)',src)
    flags=sum((['--wasm-export','laser_'+x] for x in exports),[])
    run(1,[laser,'build','symbols.lsrk','--target=wasm32','--lean','--release',*flags,'-o','symbols.wasm'])
    return src

def libs():
    args=['cargo','build','--release','--offline','--locked','-p','contract','--lib','--message-format=json']
    print(*args)
    with (work/'cargo.jsonl').open('w') as out:
        subprocess.run(args,cwd=rust,stdout=out,check=True)
    report['rungs']['2'].append(dict(command=' '.join(args),exit=0))
    files={}
    dirs=set()
    for line in (work/'cargo.jsonl').read_text().splitlines():
        obj=json.loads(line)
        for name in obj.get('filenames',[]):
            if name.endswith(('.rlib','.so','.dylib')):
                dirs.add(str(Path(name).parent))
                if obj['profile']['opt_level']=='3':
                    files[obj['target']['name']]=name
    args=['--edition=2021','-O','-Cpanic=abort']
    for d in sorted(dirs):
        args+=['-L','dependency='+d]
    for k in ('contract','contract_syntax','contract_types','serde_json'):
        args+=['--extern',k+'='+files[k]]
    (work/'libs.args').write_text('\n'.join(args)+'\n')

def harvest():
    libs()
    run(2,['rustc','@libs.args',root/'oracle/harvest.rs','-o','harvest'])
    raw=run(2,['./harvest',rust/'contract/cli/tests/it/symbols.rs']).encode()
    target=Path('oracle/elements.jsonl.gz')
    assert gzip.decompress(target.read_bytes())==raw
    return [json.loads(s) for s in raw.splitlines()]

def literal(s):
    return 'b"'+''.join(chr(x) if 32<x<127 and x not in (34,92) else '\\x%02x'%x for x in s)+'"'

def replay(src,cases):
    tests=[]
    for i,(kind,p,answer) in enumerate(cases):
        s=answer.encode()
        n=len(s)
        tests.append(f'''pub fn test_cli_sym_{i}() -> bool:
    facets fuel
    let p={literal(p)}
    let want={literal(s)}
    var dst: FixedArray[u8,{max(n,1)}]=fixed_new()
    if cli_{kind}(p:, edit dst: dst.as_mut_slice().take_mut({n}))!={n}: return false
    if not dst.as_slice().eq_at(0,want): return false
    return cli_{kind}(p:, edit dst: dst.as_mut_slice().take_mut({max(0,n-1)}))=={-1 if n else 0}
''')
    (work/'replay.lsrk').write_text(src+'\n'+Path('oracle/private.lsrk').read_text()+'\n'+'\n'.join(tests).replace('    ', '\t'))
    res=json.loads(run(2,[laser,'test','replay.lsrk','--json','--pilot-fuel','20000000']))
    assert res['ok'] and res['passed']==len(tests)+1 and not res['fuel_exhausted']
    assert res['test_report_version']==2 and not res['entry_errors']
    assert len(res['entries'])==1 and res['entries'][0]['status']=='complete'
    assert Path(res['entries'][0]['path']).name=='replay.lsrk'
    from collections import Counter
    report.update(tests=res['passed'],vectors=len(cases),arms=res['arms'],by_entry=Counter(x[0] for x in cases))
    (work/'cases.json').write_text(json.dumps(cases))
    report['wasm']=int(run(2,['node',root/'oracle/wasm.js']))
    assert report['wasm']==len(cases)

def main():
    src=assemble()
    if 'bench' in sys.argv:
        from measure import bench
        libs()
        return bench(work,rust,run)
    cases=harvest()
    from boundary import boundary
    cases.extend(json.loads(line) for line in gzip.decompress(Path('oracle/capture.jsonl.gz').read_bytes()).splitlines())
    extra=boundary(work,rust,run)
    assert extra==json.loads(Path('oracle/boundary.json').read_text())
    cases.extend(extra)
    from extended import vectors, mutants
    from join import assemble_group
    extra=vectors(work,rust,run,report)
    replay(src,cases+extra)
    from gates import audit, suites, require_pass, witnesses
    audit(work,assemble_group(root),cases,run,report)
    mutants(work,extra,report)
    witnesses(work,run,report)
    if 'vectors' not in sys.argv:
        suites(work,rust,report)
        require_pass(report)
    print('Lean',report['approved'],'residual',report['residual'],'passed',report['tests'])

if __name__=='__main__':
    try:
        main()
    except Exception as error:
        report['failure']=str(error)
        raise
    finally:
        if 'bench' not in sys.argv:
            dest=work/'vectors.json' if 'vectors' in sys.argv else Path('evidence.json')
            dest.write_text(json.dumps(report,indent=2)+'\n')
