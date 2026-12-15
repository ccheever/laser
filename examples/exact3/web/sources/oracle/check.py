from pathlib import Path
import pages, adapter, refusals, vectors as fixtures
import json, os, platform, re, shlex, shutil, subprocess, sys

env = os.environ
work = Path(env['TMPDIR'])
laser = env['LASER']
mode = sys.argv[1] if len(sys.argv)>1 else 'check'
info = dict(host=platform.platform(),failures=[])
stage = info['rung1'] = {'commands':[]}

def clean(s):
    for k in ('TMPDIR','LASER','RUST_TREE','CARGO_TARGET_DIR','HOME'):
        if env.get(k):
            s=s.replace(env[k],'$'+k)
    return s

def run(*args, reject=False, **kw):
    command=clean(shlex.join(list(map(str,args))))
    stage['commands'].append(command)
    print(command[:150],flush=True)
    p=subprocess.run(args,text=True,capture_output=True,**kw)
    if bool(p.returncode)!=reject:
        raise RuntimeError(command+'\n'+p.stdout[-8000:]+p.stderr[-3000:])
    return p.stdout

def rust():
    root=Path(env['RUST_TREE'])
    info['rustc']=run('rustc','--version').strip()
    assert info['rustc'].split()[1] in (root/'rust-toolchain.toml').read_text()
    src=(root/'web/src/sources.rs').read_text()
    body=src[src.index('#[derive(Clone, Copy, Debug)]\npub(crate) enum Carrier'):src.index('/// Sources that post')]
    if mode=='bench':
        src=work/'bench.rs'
        src.write_text(body+Path('oracle/carrier.rs').read_text().split('fn main')[0]+Path('oracle/bench.rs').read_text())
        run('rustc','--edition=2021','-O',src,'-L',work,'-lstatic=websources','-o',work/'bench',env=dict(env,BINDINGS=str(work/'websources.rs')))
        pairs=run(work/'bench')
        print(pairs)
        info['carrier']=dict(iterations=800000,columns=['rust_ns','k_ns'],pairs=[list(map(int,p.split())) for p in pairs.splitlines()],heap_bytes_per_call=[0,0])
        pages.harvest(root,work,run)
        src=work/'page_bench.rs'
        src.write_text((work/'pages.rs').read_text().replace('fn main()', 'fn vectors()')+Path('oracle/page_bench.rs').read_text())
        run('rustc','--edition=2021','-O',src,'-L',work,'-lstatic=websources','-o',work/'page_bench',env=dict(env,BINDINGS=str(work/'websources.rs')))
        pairs=run(work/'page_bench')
        print(pairs)
        capacities=[list(map(int,p.split()[1:])) for p in pairs.splitlines() if p.startswith('capacity ')]
        samples=[list(map(int,p.split())) for p in pairs.splitlines() if not p.startswith('capacity ')]
        info['page_helpers']=dict(iterations=1000,columns=['rust_ns','k_ns','rust_control_ns','rust_cached_ns'],
            pairs=samples,k_buffer=12288,capacity_columns=['bytes','rust_capacity','rust_clone_capacity'],
            rust_buffers=capacities,k_minus_cached_ns=sorted(k-cached for r,k,c,cached in samples))
        for key in ('carrier','page_helpers'):
            rows=info[key]['pairs']
            info[key]['paired_ns_per_batch']=sorted(k-r for r,k,*_ in rows)
        (work/'baseline.json').write_text(json.dumps(info,indent=2)+'\n')
        return
    src=work/'reference.rs'
    src.write_text(body+Path('oracle/carrier.rs').read_text())
    run('rustc','--edition=2021','-O',src,'-o',work/'reference')
    return run(work/'reference')

def cases():
    lines=[]
    for line in Path('oracle/carrier.tsv').read_text().splitlines():
        tag,msg=line.split('\t')
        lines.append(f'pub fn test_web_sources_carrier_{tag}() -> bool:\n\treturn web_sources_carrier({tag})=={int(bool(msg))}')
        if msg:
            n=len(msg)
            lines.append(f"""pub fn test_web_sources_secret() -> bool:
\tvar buf: FixedArray[u8,{n}]=fixed_new()
\tif web_sources_carrier_error(edit dst: buf.as_mut_slice().take_mut({n-1}))!=-1: return false
\tif web_sources_carrier_error(edit dst: buf.as_mut_slice())!={n}: return false
\treturn buf.as_slice().eq_at(0,b"{msg}")""")
    lines.append('pub fn test_web_sources_invalid() -> bool:\n\treturn web_sources_carrier(8)==-3 and web_sources_carrier(255)==-3')
    return '\n'.join(lines)+'\n'+pages.tests()+fixtures.tests()+refusals.tests()+Path('oracle/boundaries.lsrk').read_text()

def replay(code):
    p=work/'replay.lsrk'
    p.write_text(code+'\n'+cases())
    result=json.loads(run(laser,'test',p,'--json'))
    assert result['ok'] and result['passed']==cases().count('pub fn test_')
    assert result['arms']==['native-o3','native-asan-ubsan','pilot']
    stage.update(passed=result['passed'],arms=result['arms'])

def unique(code):
    names=re.findall(r'^(?:pub )?(?:fn|struct|record|const|enum) (\w+)',code,re.M)
    duplicates=sorted({n for n in names if names.count(n)>1})
    if duplicates: raise ValueError(duplicates)

def main():
    global stage
    version=run(laser,'--version').strip()
    info['compiler_pin']=re.search(r'\bgit=([0-9a-f]+)',version)[1]
    if env.get("K_PIN"): assert info['compiler_pin']==env["K_PIN"]
    if mode not in ('k','replay'):
        info['rust_pin']=env['EXACT3_PIN']
    src=work/'websources.lsrk'
    code='\n'.join(f.read_text() for f in sorted(Path('.').glob('*.lsrk')))
    import resources
    code=resources.joined(code)
    unique(code)
    src.write_text(code)
    for file in Path('vendor/base/006').glob('*.lsrk'):
        if mode!='replay':
            assert file.read_bytes()==(Path('../../base/snapshot/006')/file.name).read_bytes()
            print(file.name,'matches base 006')
        shutil.copyfile(file,work/file.name)
    if mode=='replay':
        if Path('../types.lsrk').exists(): shutil.copyfile('../types.lsrk',work/'types.lsrk')
        replay(code)
        return
    shutil.copyfile('../types.lsrk',work/'types.lsrk')
    if mode=='fixtures':
        (work/'vectors.jsonl').write_text(adapter.harvest(Path(env['RUST_TREE']),work,run))
        return
    if mode=='integrate':
        return adapter.integrate(Path(env['RUST_TREE']),work,run,stage)
    if mode=='pages':
        (work/'pages.tsv').write_text(pages.harvest(Path(env['RUST_TREE']),work,run))
        return replay(code)
    for target,flags in [('native64',['--emit-abi',work,'--static-lib',work/'libwebsources.a']),
                          ('wasm32',['--target=wasm32','-o',work/'websources.wasm'])]:
        log=run(laser,'build',src,'--release','--lean',*flags)
        v=json.loads(run(laser,'verify',src,'--target='+target,'--lean','--json'))
        assert v['ok'] and v['lean_certify_ok']
        a,t=v['lean_approved_sites'],v['lean_total_sites']
        stage[target]=dict(approved=a,residual=t-a)
    stage=info['rung2']={'commands':[]}
    if mode=="bench": return rust()
    stage['wasm_passed']=int(run('node','oracle/wasm.js',work/'websources.wasm'))
    assert stage['wasm_passed']==sum(len(Path('oracle/'+n+'.tsv').read_text().splitlines()) for n in ('carrier','pages'))
    vectors=Path('oracle/carrier.tsv')
    if mode!='k':
        page_rows=pages.harvest(Path(env['RUST_TREE']),work,run)
        assert page_rows==Path('oracle/pages.tsv').read_text()
        stage['page_vectors']=len(page_rows.splitlines())
        data=rust()
        if mode=='harvest':
            (work/'carrier.tsv').write_text(data)
        assert vectors.read_text()==data
        stage['carrier_vectors']=len(data.splitlines())
    replay(code)
    import faults
    stage['refused']=faults.check(code,cases(),run,laser,work)
    if mode=='k':
        adapter.dependencies(work,run,info['rung1'])
    else:
        root=Path(env['RUST_TREE'])
        source_rows=adapter.harvest(root,work,run)
        assert source_rows==Path('oracle/vectors.jsonl').read_text()
        stage['fixture_vectors']=len(source_rows.splitlines())
        stage=info['rung3']={'commands':[], 'passed':0}
        adapter.integrate(root,work,run,stage)
        import generated
        stage=info['rung2']
        stage['generated']=generated.check(root,work,run,stage)
        linked=info['rung3']
        entries=set(linked['linked_entries']) | set(stage['generated_entries'])
        public=set(re.findall(r'^pub fn (web_sources_\w+)\(',code,re.M))
        assert not public-entries,sorted(public-entries)
        stage['observed_public_entries']=len(public & entries)

try:
    main()
except Exception as e:
    info['failures'].append(clean(str(e) or repr(e)))
    raise
finally:
    if mode in ['check','harvest','k']:
        (work/'evidence.json').write_text(json.dumps(info,indent=2)+'\n')
    print('Scratch outputs in',work)
