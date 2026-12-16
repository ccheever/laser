import hashlib, os, json, shutil, platform, subprocess, sys
from pathlib import Path

here = Path.cwd()
work = Path(os.environ["TMPDIR"]).resolve()
rust = Path(os.environ["RUST_TREE"]).resolve() if "RUST_TREE" in os.environ else None
laser = os.environ["LASER"]
commands = []

def run(args, cwd=here, capture=False, ok=True, **opts):
    print(*args, flush=True)
    commands.append(' '.join(map(str, args)).replace(str(work), '$TMPDIR').replace(laser,'$LASER').replace(str(here),'$GROUP'))
    result = subprocess.run(args, cwd=cwd, text=True, stdout=subprocess.PIPE if capture else opts.pop('stdout_file',None), **opts)
    if ok and result.returncode:
        print(result.stdout or '')
        result.check_returncode()
    return result

def harvest():
    if not rust: raise ValueError("Set RUST_TREE to the pinned Rust checkout")
    tree = work/'reference'
    if tree.exists():
        shutil.rmtree(tree)
    shutil.copytree(rust, tree, symlinks=True, ignore=shutil.ignore_patterns('.git','target'))
    src = tree/'web/src'
    with (src/'plan.rs').open('a') as f:
        f.write(Path('oracle/plan.rs').read_text())
    with (src/'lib.rs').open('a') as f:
        f.write(f'\n#[cfg(test)] #[path={json.dumps(str(Path("../shared/adapter/plan_view.rs").resolve()))}] mod records_view;\n')
    (src/'web_records_harvest.rs').write_text(Path('oracle/harvest.rs').read_text()+Path('oracle/fixtures.rs').read_text())
    shutil.copy("oracle/fields.rs", src/"web_records_fields.rs")
    with (src/'provenance.rs').open('a') as f:
        f.write('\n#[cfg(test)] #[path="web_records_harvest.rs"] mod web_records_harvest;\n')
    (src/'web_records_receipt.rs').write_text(Path('oracle/receipt.rs').read_text()+Path('repro/visitors.rs').read_text())
    with (src/'build_record.rs').open('a') as f:
        f.write('\n#[cfg(test)] #[path="web_records_receipt.rs"] pub(crate) mod web_records_receipt;\n')
    from adapter.live import stage
    stage(src)
    vec = work/'vectors.json'
    run(['cargo','test','--offline','--locked','-p','exact-static-web','--lib','web_records_harvest'], tree,
        env=dict(os.environ, WEB_VECTORS=str(vec),WEB_STAGE_TRACE=str(work/'stage.json')))
    assert json.loads(vec.read_bytes()) == json.loads(Path('oracle/vectors.json').read_bytes())

from replay import tests
import laser_test
from join import stage as write_unit, dependencies, build_hashes

def join():
    from join import join as assemble
    return assemble(sorted(here.glob('*.lsrk')))

def negative_controls(evidence,output=Path("evidence.json")):
    from bypass import controls
    assert (work/'librecords.a').read_bytes()==(work/'reference/web/records-k/librecords.a').read_bytes()
    previous=len(commands)
    evidence['negative_controls']=controls(run,work)
    if evidence['commands'] is not commands:
        evidence['commands'].extend(commands[previous:])
    output.write_text(json.dumps(evidence,indent=2)+'\n')

def finish(evidence,output):
    native=evidence['native']
    for key in ('generated_c_sha256','header_lsri'):
        assert native[key]==native['rebuilt'][key]
    assert native['generated_c_sha256']['records.lsrk']!=native['prefix_control']['generated_c_sha256']['records.lsrk']
    assert native['archive_sha256']!=native['prefix_control']['archive_sha256']
    result=evidence['integration']
    import re
    # Match the complete source's public API and the joined ABI separately.
    entries=set(re.findall(r'^@export_abi\n(?:pub )?fn (web_\w+)\(',join(),re.M))
    abi=evidence['negative_controls']
    assert entries==set(abi['rejected']) and len(entries)==abi['passed']
    carriers=result['carriers']
    answers={'plan','table','inputs','parts'}
    assert carriers['seams-marked']==dict.fromkeys(answers,'ok')
    assert carriers['seams-original']==dict.fromkeys(answers,'FAILED')
    if rust:
        source=(rust/'web/src/diagnostic.rs').read_text()
        api=set(re.findall(r'^pub(?:\(crate\))? fn (\w+)\(',source,re.M))
        assert api and api==set(carriers['rejected_rust_bypasses'])
        assert carriers['marked']==dict.fromkeys(api,'ok')
        assert carriers['discard']==dict.fromkeys(api,'FAILED')
        evidence['diagnostic_controls']=dict(entries=sorted(api),skipped=len(api),discarded=len(api))
    suites={'exact-static-web','exact-sdui-server','stock-exact-sdui-server'}
    calls=result['provenance']['calls']
    assert calls['web_records_plan']>0 and calls['web_records_table']>0
    assert result['differential']['matched']['inputs']==1000000
    assert result['differential']['matched']['diagnostic_parts']==1000000
    if not result['provenance']['all_cases_reached_k'] or any(
            item['exit'] for name,item in result.items() if name not in suites):
        raise SystemExit('Integration incomplete. See evidence and failure logs.')
    if suites.intersection(result):
        from adapter.stock import assess
        gate=evidence['stock_gate']=assess(result)
        output.write_text(json.dumps(evidence,indent=2)+'\n')
        print('Stock comparison',gate,flush=True)
        if not gate['passed']:
            raise SystemExit('New failures relative to stock. See evidence.json.')
        if not gate['suites_passed']:
            print('Package suites have stock failures. No rung 3.')

def main():
    run(['python3','../../base/refresh.py','vendor/base'])
    from join import integrated
    integrated()
    from sweep_inputs import verify
    sweeps=verify()
    if 'compare' in sys.argv:
        output=Path('evidence.json')
        data=json.loads(output.read_text())
        assert data['compiler']==os.environ['LASER_PIN'] and data['exact3']==os.environ['EXACT3_PIN']
        assert data['native']['joined_sha256']==hashlib.sha256(join().encode()).hexdigest()
        assert data['native']['shared_sha256']==dependencies()
        assert data['sweeps']==sweeps
        assert 'exact-static-web' in data['integration']
        command='./check.sh compare'
        if command not in data['commands']: data['commands'].append(command)
        finish(data,output)
        return
    if 'seeds' in sys.argv:
        run(['python3','-B','oracle/seeds.py'])
        return
    if 'controls' in sys.argv:
        data=json.loads(Path('evidence.json').read_text())
        assert data['compiler']==os.environ['LASER_PIN']
        assert (work/'records.lsrk').read_text()==join()
        negative_controls(data)
        return
    if 'bench' in sys.argv:
        from bench import bench
        src = work/'records.lsrk'
        write_unit(src,join())
        run([laser,'build',src,'--release','--lean','--emit-abi',work/'abi','--static-lib',work/'librecords.a'])
        bench(run,rust,work)
        return
    rung2='rung2' in sys.argv
    output=work/'rung2.json' if rung2 else Path('evidence.json')
    replay_only='replay' in sys.argv
    if replay_only:
        assert json.loads((work/'vectors.json').read_bytes())==json.loads(Path('oracle/vectors.json').read_bytes())
        assert (work/'records.lsrk').read_text()==join()
    else:
        harvest()
    rows = json.loads(Path('oracle/vectors.json').read_text())
    src = work/'records.lsrk'
    write_unit(src,join()+'\n'+tests(rows))
    arm=laser_test.report(run(laser_test.command(laser,src),capture=True,timeout=600),src)
    assert arm['ok']
    print('Laser replay',arm['passed'],arm['arms'],flush=True)
    wasm = json.loads(run([laser,'build',src,'--release','--lean','--target=wasm32','-o',work/'records.wasm','--json'],capture=True).stdout)
    wasm.pop('out')
    wasm['passed'] = int(run(['node','oracle/wasm.js',work/'records.wasm'],capture=True).stdout)
    assert wasm['passed'] == arm['passed']
    bad = work/'broken.lsrk'
    from faults import faults
    broken=src.read_text()
    for before,after,_ in faults:
        assert before in broken,before
        broken=broken.replace(before,after,1)
    bad.write_text(broken)
    reject=run(laser_test.command(laser,bad),capture=True,timeout=600,ok=False)
    failures=laser_test.report(reject,bad)['failures']
    assert reject.returncode==1 and failures
    print(str(failures)[:350])
    for _,_,tag in faults: assert 'test_web_records_'+tag in str(failures),tag
    audit=json.loads(run(['python3','-B','oracle/seeds.py','audit'],capture=True).stdout.splitlines()[-1])
    write_unit(src,join())
    native = json.loads(run([laser,'build',src,'--release','--lean','--emit-abi',work/'abi','--static-lib',work/'librecords.a','--json'], capture=True).stdout)
    assert native['modules']==len(dependencies())+1
    native = {k:native[k] for k in ['modules','verification_mode','lean_approved','lean_total','ok']}
    native['residual']=native['lean_total']-native['lean_approved']
    other=work/'rebuild'
    other.mkdir(exist_ok=True)
    again=other/src.name
    write_unit(again,join())
    assert again.read_bytes()==src.read_bytes()
    repeat=json.loads(run([laser,'build',again,'--release','--lean','--emit-abi',other/'abi','--static-lib',other/'librecords.a','--json'],capture=True).stdout)
    native['joined_sha256']=hashlib.sha256(src.read_bytes()).hexdigest()
    native['types_sha256']=hashlib.sha256(Path('../types.lsrk').read_bytes()).hexdigest()
    native['shared_sha256']=dependencies()
    native.update(build_hashes(work/'abi'))
    rebuilt=native['rebuilt']=build_hashes(other/'abi')
    assert repeat['ok'] and all(native[k]==rebuilt[k] for k in ('header_lsri','generated_c_sha256')),repeat
    # F7. Build the auditor's one-line body change independently. A header
    # collision must never count as a successful reproduction of the code.
    from faults import audit_faults
    before,after,tag=next(f for f in audit_faults if f[2]=='compiler_id')
    mutant=work/'prefix'
    mutant.mkdir(exist_ok=True)
    assert join().count(before)==1
    write_unit(mutant/src.name,join().replace(before,after))
    run([laser,'build',mutant/src.name,'--release','--lean','--emit-abi',mutant/'abi','--static-lib',mutant/'librecords.a','--json'],capture=True)
    changed=native['prefix_control']=build_hashes(mutant/'abi')
    assert changed['generated_c_sha256'][src.name]!=native['generated_c_sha256'][src.name]
    assert changed['archive_sha256']!=native['archive_sha256']
    print(native,flush=True)
    evidence = dict(compiler=os.environ["LASER_PIN"], exact3=os.environ["EXACT3_PIN"],
                    rustc=run(['rustc','--version'],capture=True).stdout.strip(),
                    host=platform.platform(), commands=commands, sweeps=sweeps, native=native, audit_faults=audit, wasm=wasm, replay=arm, faults=[x[0] for x in faults], rejected_tests=len(failures), vectors=len(rows))
    if replay_only:
        # Keep integration from the same binary when adding test-only cases.
        original=json.loads(Path('evidence.json').read_text())
        for field in ('compiler','exact3','rustc','host','native','vectors','sweeps'):
            assert evidence[field]==original[field],field
        original.update(audit_faults=audit,replay=arm,wasm=wasm,faults=evidence['faults'],rejected_tests=len(failures))
        original['commands'].extend(commands)
        negative_controls(original)
        return
    def record():
        output.write_text(json.dumps(evidence, indent=2)+"\n")
    record()
    from adapter.run import integration
    result=integration(work,rust,run,full=not rung2)
    evidence['integration']=result
    observed=result['provenance']['observed']
    traced=len(observed)>0 and len(observed)==result['provenance'].get('passed')
    evidence['integration']['provenance']['all_cases_reached_k']=traced
    record()
    negative_controls(evidence,output)
    finish(evidence,output)

if __name__ == '__main__':
    main()
