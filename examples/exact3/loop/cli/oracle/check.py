from common import *
def overlay(name):
    dest = work/name
    dest.mkdir(exist_ok=True)
    for p in tree.iterdir():
        if p.name in ('.git','target','loop'): continue
        link = dest/p.name
        if link.is_symlink(): link.unlink()
        link.symlink_to(p)
    if (dest/'loop').exists(): shutil.rmtree(dest/'loop')
    shutil.copytree(tree/'loop',dest/'loop',symlinks=True)
    return dest

def capture():
    dest = overlay('capture')
    src = dest/'loop/src/main.rs'
    src.write_text(src.read_text().replace("fn largest_unit_costs<","fn stock_rank<")+
                   '\n'+Path('oracle/capture.rs').read_text())
    cmd = cargo + ['--bin','exact-loop','--','--nocapture','--test-threads=1']
    output = run(cmd,dest,CARGO_TARGET_DIR=str(work/'capture-build'))
    data = re.findall(r'RANK (\[.*\])',output)
    assert data
    return data

def test(folder, source):
    from wasm import vectors,test_source
    source=test_source(source)
    (folder/'replay.lsrk').write_text(source+'\n'+vectors('all'))
    report = json.loads(run([laser,'test','replay.lsrk','--json'], folder))
    assert report['ok'] and not report['entry_errors'] and report['passed'] and len(report['arms'])==3
    entry, = report['entries']
    assert entry['status']=='complete' and len(entry['tests'])==report['passed']
    assert Path(entry['path']).name=='replay.lsrk' and not report['failed']
    assert report['passed']==vectors('all').count('pub fn test_lo_cli_')
    assert all(t['status']=='passed' for t in entry['tests'])
    return dict(command='laser test replay.lsrk --json', arms=report['arms'],passed=report['passed'])

def build(folder):
    builds = {}
    for name,flags in [('native',['--static-lib','libcli.a','--emit-abi','abi']),
                       ('wasm',['--target=wasm32','-o','cli.wasm'])]:
        cmd = [laser,'build','cli.lsrk','--release','--lean',*flags,'--json']
        b = json.loads(run(cmd,folder))
        assert b['ok'] and b['verification_mode']=='lean4'
        builds[name]=dict(command='laser '+' '.join(cmd[1:]),approved=b['lean_approved'],
                          residual=b['lean_total']-b['lean_approved'])
    return builds

def overflow(folder):
    shutil.copy('oracle/overflow.rs',folder)
    rows=[]
    for checked,debug in [('yes','no'),('no','yes')]:
        flags=['--cfg','cli_checked'] if checked=='yes' else []
        command=['rustc','--edition=2021','-O','-C','overflow-checks='+checked,
                 '-C','debug-assertions='+debug,*flags,'overflow.rs','-L','.','-lstatic=cli']
        run(command,folder)
        rows.append(dict(command=' '.join(command)+' && ./overflow',cases=int(run(['./overflow'],folder))))
    return rows

def main(mode):
    if not __debug__ or mode not in ('fault','record','bench','full','check'):
        raise RuntimeError('Run with assertions and a supported check mode')
    vec=Path('oracle/rank.jsonl')
    with tempfile.TemporaryDirectory(dir=work) as tmp:
        folder=Path(tmp)
        source=stage(folder)
        if mode=='fault':
            test(folder,source)
            return
        snapshot=max(Path('../../base/snapshot').glob('[0-9]*'))
        for src in Path('vendor/base').rglob('*.lsrk'):
            assert src.read_bytes()==(snapshot/src.relative_to('vendor/base')).read_bytes()
            print(src.name,'snapshot',snapshot.name)
        pin=run(['git','rev-parse','HEAD'],tree).strip() if (tree/'.git').exists() else env['EXACT3_PIN']
        evidence=dict(exact3=pin,laser=env['K_PIN'],host=platform.platform(),
                      rustc=run(['rustc','--version']).strip(),rung1=build(folder))
        pinned=re.search(r'channel\s*=\s*"([^"]+)"',(tree/'rust-toolchain.toml').read_text())[1]
        assert evidence['rustc'].startswith('rustc '+pinned+' ')
        if mode=='bench':
            from bench import bench
            return bench(run,folder,tree)
        from generate import generate,historical
        from wasm import execute,vectors
        fixed,measurement,traces,responses,stats=generate(run,overlay,folder)
        for name,content in [('args',fixed),('measurements',measurement),('traces',traces),('responses',responses),('historical',historical(tree))]:
            path=Path('oracle/'+name+'.json')
            if mode=='record': path.write_text(content+'\n')
            assert path.read_text()==content+'\n',path
        assert all(stats[n]>=1_000_000 for n in ('argv','drift','document','quote','historical'))
        assert all(stats['diagnostics'][key]>0 for key in ('finish','hourly','queue','timings'))
        from audit import inventory,mutations
        from bypass import controls
        evidence['inventory']=inventory(tree,run)
        assert not evidence['inventory']['dependents']
        fresh=capture()
        if mode=='record': vec.write_text('\n'.join(fresh)+'\n')
        assert fresh==vec.read_text().splitlines()
        evidence['rung2']=dict(vectors=len(fresh),capture=' '.join(cargo+['--bin','exact-loop','--','--nocapture','--test-threads=1']),**test(folder,source))
        evidence['rung2'].update(generated=stats,generate='cargo rustc --release --offline --locked -p exact-loop --example generate --message-format=json -- -L $BUILD -lstatic=cli && generate',wasm=execute(folder,source,vectors('all')))
        evidence['rung2']['test_library']='laser build cli.lsrk --release --lean --static-lib libcli.a --emit-abi abi (including test-only historical.lsrk)'
        evidence['rung2']['vectors_by_source']=dict(responses=len(json.loads(responses)))
        argv,quotes=json.loads(Path('oracle/args.json').read_text())
        docs,logs,times=json.loads(Path('oracle/measurements.json').read_text())
        counts=evidence['rung2']['vectors_by_source']
        counts.update(ranking=len(fresh),args=len(argv),quote=len(quotes),documents=len(docs),drift=len(logs),milliseconds=len(times),sampling=len(json.loads(traces)[1]),historical=len(json.loads(historical(tree))[-1]))
        evidence['rung2']['vectors']=sum(counts.values())
        evidence['rung2']['wasm_command']='laser build fault.lsrk --release --lean --target=wasm32 -o check.wasm && node oracle/wasm.js check.wasm'
        verify=[laser,'build','fault.lsrk','--release','--lean','--target=wasm32','-o','check.wasm','--json']
        replay=json.loads(run(verify,folder))
        assert replay['ok'] and replay['verification_mode']=='lean4'
        evidence['rung1']['wasm_with_tests']=dict(command='laser '+' '.join(verify[1:]),
            approved=replay['lean_approved'],residual=replay['lean_total']-replay['lean_approved'])
        evidence['rung2']['mutations']=mutations()
        evidence['rung2']['controls']=controls(folder,run)
        evidence['rung2']['overflow']=overflow(folder)
        evidence['rung3']=dict(claimed=False,reason='No dependent at this pin')
        from integrate import suites
        lib=work/'focus-lib'
        lib.mkdir(exist_ok=True)
        shutil.copytree(folder/'abi',lib/'abi',dirs_exist_ok=True)
        shutil.copy(folder/'libcli.a',lib)
        evidence['rung3']['suites']=suites(cargo,overlay,lib)
        from operation import operation
        projection=operation(cargo,overlay,lib)
        cases=set(re.findall(r'^fn (\w+)\(\) \{', (tree/'loop/tests/operation.rs').read_text(), re.M))
        for label in ('stock','adapter'):
            native=evidence['rung3']['suites'][label][0]
            assert not native['failures']
            replayed=cases.intersection(native['cases'])
            if 'results' in projection: replayed.update(projection['results'][label])
            assert replayed==cases and cases
        evidence['rung2']['operation']=dict(projection,covered=sorted(cases))
        if mode=='full':
            from full import full
            evidence['rung3']['full']=full(tree,work,lib,cargo)
        else:
            evidence['rung3']['full_run']='See oracle/full.json and research.md for the separate indexed package comparison. Use bash check.sh full to repeat.'
        print('Differential',counts,'checks',evidence['rung2']['passed'])
        print('Adapter controls',evidence['rung2']['controls']['counts'])
        Path('evidence.json').write_text(json.dumps(evidence,indent=2)+'\n')
        if mode=='full':
            results=evidence['rung3']['full']
            assert not results['only_adapter'] and not results['only_stock'], 'Full suite failure sets differ'
            for field in ('passed','ignored','targets'):
                assert results['stock'][field]==results['adapter'][field]
if __name__=='__main__':
    main(sys.argv[1] if len(sys.argv)>1 else 'check')
