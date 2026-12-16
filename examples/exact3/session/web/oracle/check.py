import hashlib, json, os, platform, re, shlex, shutil, subprocess, sys
from pathlib import Path
from deps import join, verify_sources, inspect_join
from audit import audit, EQUIVALENT, reasons
from mutations import mutations, reviewer_faults
from replay import literal,build_cases,lookup_cases,carrier_cases,undo_cases,transition_cases,session_cases,command_cases,adopt_cases,receive_cases,restart_cases,shift_cases,restore_cases

root = Path.cwd()
env = os.environ
work = Path(env['CARGO_TARGET_DIR']).resolve() / 'session-web'
laser = env['LASER']
report = dict(compiler_pin=env['K_PIN'], rust_pin=env['EXACT3_PIN'],
              host=platform.platform(), rustc=subprocess.check_output(['rustc','-V'],text=True).strip())
phase = 'rung1'

def run(*args, cwd=root, fail=True):
    cmd = shlex.join(list(map(str,args)))
    for k in ('LASER','CARGO_TARGET_DIR','RUST_TREE'):
        if env.get(k):
            cmd = cmd.replace(env[k], '$'+k)
    section = report.setdefault(phase, {})
    section.setdefault('commands', []).append(re.sub(r'(-L dependency=\S+ )+', '-L <cargo-artifact-dirs> ',cmd))
    child = env.copy()
    if Path(args[0]).parent==work:
        child['HOME']=str(work/'home')
    if sys.platform == 'darwin' and args[:2] == (laser,'test'):
        child['CCC_OVERRIDE_OPTIONS']='x-fuse-ld=lld'
        report['native_test_linker']='Apple ld'
    p = subprocess.run(args, cwd=cwd, env=child, stdout=subprocess.PIPE,stderr=subprocess.PIPE,text=True)
    if fail and p.returncode:
        section['failure'] = (p.stdout+p.stderr)[-3000:]
        raise RuntimeError(section['failure'])
    return p

def artifacts():
    return run('cargo','test','--offline','--locked','--release','--no-run','-p','exact-session-web',
               '-p','exact-studio','--message-format=json',cwd=Path(env['RUST_TREE']).resolve()).stdout

def rust(output):
    tree = Path(env['RUST_TREE']).resolve()
    link, dirs = {}, set()
    for line in output.splitlines():
        row=json.loads(line)
        if row['reason']!='compiler-artifact': continue
        for name in row['filenames']:
            file=Path(name)
            if file.suffix in ('.rlib','.so','.dylib'):
                dirs.add(file.parent)
                if row.get('profile',{}).get('opt_level','3')=='3': link[row['target']['name']]=name
    args=['rustc','--edition=2021','-O']
    for d in sorted(dirs): args.extend(['-L','dependency='+str(d)])
    for lib in ('exact_session_web','exact_session_host','serde_json','sha2','contract_lower','exact_session'):
        args.extend(['--extern',lib+'='+link[lib]])
    shutil.copyfile(tree/'session/web/src/build.rs',work/'build.rs')
    if sys.argv[1:]==['bench']:
        shutil.copyfile('oracle/bench.rs',work/'bench.rs')
        run(*args,work/'bench.rs','-L',work,'-lstatic=sw','-o',work/'benchmark')
        pairs=run(work/'benchmark').stdout.splitlines()
        report[phase].update(workload='100000 owned receipt results',string_capacity_bytes=json.loads(pairs[0]),rust_k_ns=list(map(json.loads,pairs[1:])))
        print(*pairs,sep='\n')
        return
    shutil.copyfile('oracle/adapter/restore.rs',work/'restore.rs')
    shutil.copyfile('oracle/fuzz_restore.rs',work/'fuzz_restore.rs')
    shutil.copyfile('oracle/fuzz_extra.rs',work/'fuzz_extra.rs')
    shutil.copyfile('oracle/fuzz_controls.rs',work/'fuzz_controls.rs')
    shutil.copyfile('oracle/fuzz_wire.rs',work/'fuzz_wire.rs')
    shutil.copyfile('oracle/fuzz_payload.rs',work/'fuzz_payload.rs')
    shutil.copyfile('oracle/fuzz_paths.rs',work/'fuzz_paths.rs')
    shutil.copyfile('oracle/adapter/paths.rs',work/'paths.rs')
    shutil.copyfile('oracle/fuzz.rs',work/'fuzz.rs')
    run(*args,work/'fuzz.rs','-L',work,'-lstatic=sw','-o',work/'fuzz')
    report[phase].update(json.loads(run(work/'fuzz').stdout))
    shutil.copyfile('oracle/changes.rs',work/'changes.rs')
    shutil.copyfile('oracle/keys.rs',work/'keys.rs')
    run(*args,work/'keys.rs','-o',work/'reference')
    count,table=json.loads(run(work/'reference','--roles').stdout)
    assert Path('generated/roles.lsrk').read_text().splitlines()[-1]=='const SW_ROLES: Slice[u8]='+literal(bytes(table))
    report[phase]['forma_roles']=dict(count=count,bytes=len(table),sha256=hashlib.sha256(bytes(table)).hexdigest())
    result=run(work/'reference').stdout
    for lib in ('exact_diag','exact_static_web','contract','contract_syntax'):
        args.extend(['--extern',lib+'='+link[lib]])
    src=tree/'session/web/src'
    env['CARGO_MANIFEST_DIR']=str(src.parent)
    env['RUSTUP_HOME']=env.get('RUSTUP_HOME',str(Path.home()/'.rustup'))
    (work/'home').mkdir(exist_ok=True)
    env['SW_ORACLE']=str(root/'oracle')
    for file in ('lookup.rs','stock.rs','pipe.rs','undo_cases.rs','restore_cases.rs'):
        shutil.copyfile('oracle/'+file,work/file)
    shutil.copyfile(src/'undo.rs',work/'undo.rs')
    (work/'stock_main.rs').write_text((src/'lib.rs').read_text()+'\n'+Path('oracle/stock.rs').read_text())
    run(*args,work/'stock_main.rs','-o',work/'stock')
    stock=run(work/'stock').stdout
    from adapter.run import compare
    report[phase]['adapter_rows'],report[phase]['elision_differing_rows']=compare(work,src,args,run,stock)
    from adapter.records import records
    report[phase]['record_probes']=records(work/'overlay',work,args,run,result)
    return result+stock


def replay(vectors):
    rows=[json.loads(line) for line in vectors.splitlines()]
    lines=['pub fn test_sw_receipt() -> bool:', '\tfacets no_gc, fuel','\tvar dst: FixedArray[u8,96]=fixed_new()']
    receipts=[r[1:] if r[0]=='adapter_key' else r for r in rows]
    for v,res in (r for r in receipts if len(r)==2 and isinstance(r[1],dict) and set(r[1]) in ({"Ok"},{"Err"})):
        s=v if isinstance(v,str) else ''
        answer=next(iter(res.values()))
        n=len(answer) if 'Ok' in res else -len(answer)
        lines.append(f'\tif sw_receipt(value: {literal(s)}, edit dst: dst.as_mut_slice()) != {n}: return false')
        lines.append(f'\tif not dst.as_slice().eq_at(0,{literal(answer)}): return false')
    return '\n'.join(lines+['\treturn true',''])+build_cases(rows)+lookup_cases(rows)+carrier_cases(rows)+undo_cases(rows)+transition_cases()+session_cases(rows)+command_cases(rows)+adopt_cases()+receive_cases(rows)+restart_cases(rows)+shift_cases(rows)+restore_cases(rows)

def extra_tests():
    files=[Path('oracle/capacity.lsrk'),Path('oracle/invariants.lsrk'),Path('repro/lib.lsrk'),Path('repro/undo.lsrk')]
    return '\n'.join(p.read_text() for p in files)

def port_tests():
    files=['oracle/payload.lsrk','repro/complex.lsrk','oracle/overlay_paths.lsrk','repro/browser.lsrk']
    return '\n'.join(Path(f).read_text() for f in files)

def complete(result,path):
    data=json.loads(result.stdout)
    assert data['test_report_version']==2 and data['entry_errors']==0,data
    entry,=data['entries']
    assert entry['status']=='complete' and Path(entry['path']).resolve()==path.resolve(),entry
    statuses=[t['status'] for t in entry['tests']]
    assert statuses and not entry['imported_tests'] and not data['fuel_exhausted'],data
    assert statuses.count('passed')==data['passed'] and statuses.count('failed')==data['failed'],data
    assert data['passed']+data['failed']==len(statuses),data
    assert data['ok']==(result.returncode==0)==(data['failed']==0),data
    entry['path']=path.name
    return data

def test(src, tests, path):
    path.write_text(src+'\n'+tests)
    return run(laser,'test',path,'--json',fail=False)

def main():
    global phase
    base=run('python3','-B','../../base/refresh.py','vendor/base')
    report[phase]['vendor_base']={Path(line.split('\t')[0]).name:line.split('\t')[1] for line in base.stdout.splitlines() if '\t' in line}
    print('Verified base snapshots',report[phase]['vendor_base'],flush=True)
    host={}
    for f in sorted(Path('vendor/host').glob('*.lsrk')):
        source=Path('../host')/('vendor/diag/sha.lsrk' if f.name=='sha.lsrk' else f.name)
        assert source.read_bytes()==f.read_bytes(),f
        host[f.name]=hashlib.sha256(f.read_bytes()).hexdigest()
    report[phase]['vendor_host_sha256']=host
    verify_sources()
    src=join('\n'.join(p.read_text() for p in sorted(root.glob('*.lsrk'))))
    report[phase]['source_scan']=inspect_join(src)
    path=work/'sw.lsrk'
    path.write_text(src)
    report['source_sha256']=hashlib.sha256(src.encode()).hexdigest()
    proof=json.loads(run(laser,'verify',path,'--lean','--json').stdout)
    assert proof['ok'] and proof['lean_certify_ok']
    a=proof['lean_approved_sites']
    report[phase].update(approved=a,residual=proof['lean_total_sites']-a)
    run(laser,'build',path,'--lean','--release','--emit-abi',work,'--static-lib',work/'libsw.a')
    if sys.argv[1:]==['k-only']: return
    if sys.argv[1:]==['bench']:
        phase='bench'
        rust(artifacts())
        return
    phase='rung2'
    output=artifacts()
    vectors=rust(output)
    saved=Path('oracle/vectors.jsonl')
    if sys.argv[1:]==['trace']: return
    if sys.argv[1:]==['harvest']: saved.write_text(vectors)
    assert saved.read_text()==vectors, 'reference vectors changed'
    tests=replay(vectors)+extra_tests()+port_tests()
    result=test(src,tests,work/'cases.lsrk')
    print(result.stdout[-1200:],result.stderr[-800:],flush=True)
    assert result.returncode==0
    report[phase].update(vectors=len(vectors.splitlines()),result=complete(result,work/'cases.lsrk'))
    exports=[]
    for name in re.findall(r'^pub fn (test_sw_\w+)\(',tests,re.M):
        exports+=['--wasm-export','laser_'+name]
    run(laser,'build',work/'cases.lsrk','--lean','--release','--target=wasm32',*exports,'-o',work/'test.wasm')
    report[phase]['wasm_passed']=int(run('node','oracle/wasm.mjs',work/'test.wasm').stdout)
    assert report[phase]['wasm_passed']==report[phase]['result']['passed']
    refused=[]
    for name,before,after in mutations()+reviewer_faults():
        assert src.count(before)==1, before
        rejected=test(src.replace(before,after),tests,work/'broken.lsrk')
        assert rejected.returncode!=0 and complete(rejected,work/'broken.lsrk')['failed']>0, name
        refused.append(name)
    report[phase]['mutations_refused']=refused
    if sys.argv[1:]==['harvest']: return
    equivalent=[]
    for file,line,before,after in EQUIVALENT:
        assert (file,line,before,after) in reasons()
        original=Path(file).read_text().splitlines()[int(line)-1]
        assert original.count(before)==1 and src.count(original)==1
        unchanged=test(src.replace(original,original.replace(before,after)),tests,work/'equivalent.lsrk')
        assert unchanged.returncode==0 and complete(unchanged,work/'equivalent.lsrk')['passed']==report[phase]['result']['passed']
        equivalent.append((file,line,before,after))
    report[phase]['equivalent_review_faults']=equivalent
    phase='mutation_audit'
    report.setdefault(phase,{}).update(audit(run))
    phase='integration_attempt'
    from adapter.units import units
    tree=Path(env['RUST_TREE']).resolve()
    report.setdefault(phase,{}).update(units(tree,work,run,output))

if __name__=='__main__':
    try:
        main()
    finally:
        if sys.argv[1:] not in (['k-only'],['trace'],['harvest']):
            Path('bench.json' if phase=='bench' else 'evidence.json').write_text(json.dumps(report,indent=2)+'\n')
