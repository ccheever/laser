"""Rebuild from the lane pins. Only a successful run awards evidence."""
import groups
import csv
import hashlib
import json
import os
from pathlib import Path
import platform
import re
import shlex
import shutil
import subprocess
import sys
import tempfile

src = Path(__file__).resolve().parents[1]
oracle = src / 'oracle'
env = os.environ
pins = Path(env['KPORT'])
rust = Path(env['RUST_TREE'])
laser = env['LASER']
work = Path(tempfile.mkdtemp(prefix="plan.", dir=env['TMPDIR']))
print("Output in", work, flush=True)
evidence = dict(exact3_pin=(pins/'exact3-pin').read_text().strip(),
                compiler_pin=(pins/'compiler-pin').read_text().strip(),
                host=platform.platform(), rustc=env['PLAN_TOOLCHAIN'], rungs={str(i): [] for i in range(1, 4)},
                files={}, ok=False)
receipt = src/'evidence.json'
lead_only = sys.argv[1:]==['lead']
evidence['scope']='lead and envelopes with full joined build' if lead_only else 'all landed groups'

def tool_digest():
    return hashlib.sha256(Path(shutil.which(laser)).read_bytes()).hexdigest()

def input_digest():
    # A merge may land while a long writer replay is running. Do not
    # associate its new coverage ledger with tests from the older sources.
    digest = hashlib.sha256()
    folders = ['oracle','generated','vendor','shared',*groups.landed()]
    paths = list(src.glob('*.lsrk'))+[src/'check.sh',src/'coverage.csv',src/'aggregate.csv',src/'GROUPS.tsv']
    for folder in folders:
        paths.extend(p for p in (src/folder).rglob('*') if p.is_file()
                     and p.name!='evidence.json' and p.suffix not in ('.md','.pyc'))
    for path in sorted(paths):
        digest.update(str(path.relative_to(src)).encode()+b'\0')
        digest.update(hashlib.sha256(path.read_bytes()).digest())
    return digest.hexdigest()

def publish(path, text):
    with tempfile.NamedTemporaryFile('w',dir=path.parent,delete=False) as f:
        f.write(text)
    candidate=Path(f.name)
    candidate.chmod(0o644)
    candidate.replace(path)

def run(rung, *cmd, cwd=work, output=None):
    cmd = list(map(str, cmd))
    name = shlex.join(cmd).replace(str(work), '$WORK').replace(str(rust), '$RUST_TREE').replace(str(src), '$PLAN_SRC').replace(laser,'$LASER').replace(env['PLAN_RUSTC'],'$PLAN_RUSTC')
    print(name, flush=True)
    name=name.replace(env['CARGO_TARGET_DIR'],'$CARGO_TARGET_DIR')
    entry = dict(command=name, cwd=str(cwd).replace(str(work), '$WORK').replace(str(rust), '$RUST_TREE').replace(str(src), '$PLAN_SRC').replace(laser,'$LASER').replace(env['PLAN_RUSTC'],'$PLAN_RUSTC'))
    result = subprocess.run(cmd, cwd=cwd, stdout=subprocess.PIPE, stderr=subprocess.STDOUT, text=True)
    log = result.stdout
    if output:
        (work/output).write_text(log)
    entry['exit'] = result.returncode
    if rung:
        evidence['rungs'][str(rung)].append(entry)
    if result.returncode:
        print(log[-3000:])
        entry['failure'] = log[-3000:]
        raise RuntimeError(name)
    if '--json' in cmd:
        report = json.loads(log)
        assert report['ok']
        if 'passed' in report:
            assert report['passed'] and report['failed'] == 0
            assert set(report['arms']) == {'native-o3', 'native-asan-ubsan', 'pilot'}
            entry.update(passed=report['passed'], arms=report['arms'])
        else:
            assert report['verification_mode'] == 'lean4' and report['lean_certify_ok']
            entry.update(approved=report['lean_approved_sites'], sites=report['lean_total_sites'],
                         residual=len(report['lean_residuals']))
    if 'test result: ok.' in log:
        rows = re.findall(r'test result: ok\. (\d+) passed; 0 failed; (\d+) ignored', log)
        assert rows
        entry.update(passed=sum(int(a) for a,b in rows), ignored=sum(int(b) for a,b in rows))
    if 'mutations rejected' in log:
        passed, total = map(int, re.search(r'(\d+) of (\d+) mutations rejected', log).groups())
        assert passed == total
        entry.update(mutations=passed)
    if 'matched ' in log:
        entry.update(matched={k:int(v) for k,v in re.findall(r'(\w+) matched (\d+)',log)})
    if ' vectors' in log:
        entry.update(vectors={k:int(v) for k,v in re.findall(r'(\w+): (\d+) vectors', log)})
    if len(entry) > 3:
        print({k:v for k,v in entry.items() if k not in ['command','cwd','exit']}, flush=True)
    return log

def join(name, parts):
    if 'reader' in parts:
        parts=['vendor/base/text',*parts]
    path = work/(name+'.lsrk')
    path.write_text(''.join((src/(p+'.lsrk')).read_text()+'\n' for p in parts))
    return path

def verify(name, target):
    run(1, laser, 'verify', name+'.lsrk', '--target='+target, '--lean', '--json',output=name+'-'+target+'.json')

def build(name):
    verify(name, 'native64')
    run(1, laser, 'build', name+'.lsrk', '--target=native64', '--release', '--lean',
        '--emit-abi', name+'abi', '--static-lib', 'lib'+name+'.a', output=name+'-build.log')

def storage(name, count):
    verify(name,'wasm32')
    run(1,laser,'build',name+'.lsrk','--target=wasm32','--release','--lean','-o',name+'.wasm')
    log=run(2,'node',oracle/'storage.js',name+'.wasm',name)
    assert log.strip()==f'Wasm {name} matched {count}'

def driver(name, lib, rung):
    env['PLAN_BINDINGS'] = str(work/(lib+'abi')/(lib+'.rs'))
    run(rung,env['PLAN_RUSTC'],'--edition=2021','-C','opt-level=3','-C','panic=abort',
        oracle/(name+'.rs'), '-L','.', '-l','static='+lib,'-o',name)

def replay(name, parts, vectors):
    path = join(name, parts)
    block = run(2,'python3',oracle/'embed.py',*vectors)
    path.write_text(path.read_text()+block)
    run(2,laser,'test',path,'--target=native64','--json',output=name+'-test.json')

def symbols(tree,label,rung):
    # The two ignored nm checks require a symbol table on both binaries.
    log=run(rung,'env','CARGO_PROFILE_TEST_STRIP=none','CARGO_PROFILE_TEST_DEBUG=0',
            f'CARGO_TARGET_DIR={work}/sym-{label}','cargo','test','--offline','--locked',
            '-p','exact-plan','--test','list_maxima','--test','collection','--','--ignored',
            cwd=tree,output='symbols-'+label+'.log')
    result=evidence['rungs'][str(rung)][-1]
    assert result['passed']==2 and result['ignored']==0
    assert 'test selected_collection_symbols_are_detected_by_the_link_check ... ok' in log
    assert 'test a_plan_without_a_collection_never_reaches_selected_code ... ok' in log

def suite(log):
    cases=sorted(re.findall(r'^test (.+?) \.\.\. (ok|ignored)\b',log,re.MULTILINE))
    assert cases
    return cases

def integrated(original):
    bridge=[p for p in groups.sources() if (p.parent==src and p.stem in groups.lead)
            or 'vendor' in p.parts or p.parent.name=='envelopes'
            or (p.parent.name=='schema' and p.stem in ['cursor','json','codec','hash','digest'])]
    bridge.extend(oracle/'adapter'/(k+'.lsrk') for k in ['reader','pool','owner'])
    (work/'bridge.lsrk').write_text(groups.combine(bridge))
    run(3,laser,'build','bridge.lsrk','--release','--lean','--owner','PlanBridge',
        '--emit-abi','bridgeabi','--static-lib','libbridge.a')
    run(3,'python3',oracle/'adapter/skip.py',output='skip.log')
    evidence['binding_refusals']=json.loads((work/'skip.json').read_text())
    run(3,'python3',oracle/'adapter/run.py')
    run(2,'python3',oracle/'adapter/pools.py',output='pools.log')
    covered=evidence['rungs']['2'][-1]['vectors']
    assert set(covered)=={f'owned_{i}' for i in range(5)}
    assert min(covered.values())>=1_000_000
    flags = f'--extern plan_k_bindings={work}/libplan_k_bindings.rlib -L dependency={work}'
    env.update(RUSTFLAGS=flags,RUSTDOCFLAGS=flags,CARGO_TARGET_DIR=str(work/'target'),
               CARGO_PROFILE_TEST_DEBUG="0")
    evidence['adapter'] = dict(bypassed=['entry.rs','bytes.rs','pool.rs','build/collection.rs','build/account_origin.rs'],profile_test_debug=0,
                               rustflags=flags.replace(str(work),'$WORK'))
    for package,calls in [
        ('exact-plan',[]),
        ('exact-js-value',['pool','writer']),
        ('contract',['entry']),
    ]:
        args = ['cargo','test','--offline','--locked','-p',package]
        if package == 'contract':
            args.extend(['--lib','--no-default-features','manifest::watch::tests'])
        else:
            args.append('--release')
        if calls:
            args.extend(['--','--show-output'])
        log = run(3,*args,cwd=work/'exact3',output=package+'.log')
        result = evidence['rungs']['3'][-1]
        cases=suite(log)
        assert result['passed']>0 and len(cases)==result['passed']+result['ignored']
        if package=='exact-plan':
            assert cases==original, 'test name or ignore status changed'
        if calls:
            seen = set(re.findall(r'K adapter called: (\w+)',log))
            result.update(observed=sorted(seen))
            assert set(calls) <= seen, (package,calls,seen)
    symbols(work/'exact3','adapted',3)

def bench():
    print('entry_identifier: 200000 calls per sample on five fixed inputs',flush=True)
    run(0,'cargo','build','--release','--offline','--locked','-p','exact-plan',cwd=rust)
    join('entry',['entry'])
    build('entry')
    env['PLAN_BINDINGS'] = str(work/'entryabi/entry.rs')
    release = Path(env['CARGO_TARGET_DIR'])/'release'
    dirs = sorted({str(p.parent) for p in release.rglob("*.rlib")})
    run(0,env['PLAN_RUSTC'],'--edition=2021','-C','opt-level=3','-C','panic=abort',
        '-C','codegen-units=1',oracle/'bench.rs','--extern','exact_plan='+str(release/'libexact_plan.rlib'),
        *['-Ldependency='+p for p in dirs],'-L','.', '-l','static=entry','-o','bench')
    print(run(0,'./bench'))

def combined():
    evidence["base_snapshots"]=groups.base_snapshot.check(src,groups.landed())
    paths=groups.sources()
    evidence['joined_sources']=[str(p.relative_to(src)) for p in paths]
    target=work/'all.lsrk'
    target.write_text(groups.combine(paths))
    run(1,'python3',oracle/'records.py',target,output='imports.log')
    imports=json.loads((work/'imports.json').read_text())
    evidence['imports']={k:imports[k] for k in ['supported','rejected','used','check','build','page','page_functions','probes']}
    run(1,laser,'verify','imported.lsrk','--target=native64','--lean','--json',output='imported.json')
    run(1,laser,'build','imported.lsrk','--target=native64','--release','--lean','--static-lib','libimported.a',
        '--emit-abi','importedabi',output='imported.log')
    build('all')
    verify('all','wasm32')
    run(1,laser,'build','all.lsrk','--target=wasm32','--release','--lean','-o','all.wasm')
    # The shared records imported in place of the join, on wasm32 too.
    run(1,laser,'build','imported.lsrk','--target=wasm32','--release','--lean','-o','imported.wasm')
    run(1,laser,'build','page_user.lsrk','--target=native64','--release','--lean','--static-lib','libpage.a','--emit-abi','pageabi')
    run(1,laser,'build','page_user.lsrk','--target=wasm32','--release','--lean','-o','page.wasm')
    # The published K modules (shared/): fresh, Lean-verified and tested
    # by a separate importing module on both targets, with R9 skips (all
    # row functions, every tenth table; shared/README.md has the full sweep).
    log=run(2,'env','SHARED_SKIPS=sample','bash',src/'shared/check.sh',output='shared.log')
    evidence['shared']=json.loads(log.strip().splitlines()[-1])
    results=groups.checks(work, ['envelopes'] if lead_only else None)
    evidence['groups']=results
    for g,r in results.items():
        if 'evidence' in r:
            assert r['evidence']['exact3_pin']==evidence['exact3_pin'],g
            assert r['compiler_pin']==evidence['compiler_pin'],g
            if 'compiler_sha256' in r['evidence']:
                assert r['compiler_sha256']==r['evidence']['compiler_sha256'],g
            assert r['evidence']['compiler_pin']==r['compiler_pin'],g
    return results

def fixtures():
    pinned=json.loads((oracle/'fixture_hashes.json').read_text())
    run(0,'python3',oracle/'format_inputs.py',output='format-inputs.log')
    rows=json.loads((work/'format-inputs/report.json').read_text())
    for name,accepted,refused in [('query',3,9),('list_maxima',5,3),('format',32,1900),
                                  ('collection',328,574),('served_extended',10,9),
                                  ('collection_add_id',6,9),('collection_allocation',1,3)]:
        counts=rows[name]['counts']
        assert counts['accepted']==accepted and counts['refused']==refused, (name,counts)
    assert rows['launch_set']['counts']==dict(tests_with_calls=20,launch=116,readonly=8)
    extra=rows['format']['counts']
    assert extra['tests_with_calls']==32 and extra['extra_errors']==3127
    assert sum(extra[k] for k in ('finish','structure','validate','value','read_value',
                                  'conforms','jump','count','digest'))==3430
    costs=json.loads((work/'format-inputs/costs.json').read_text())
    assert costs==pinned['launch_work']
    evidence['launch_work']=costs
    evidence['fixture_harvest']=rows
    report=run(2,'python3',oracle/'collection_blocks.py',output='blocks.json')
    blocks=json.loads(report)
    assert blocks['total']==251 and blocks['distinct']==32
    assert blocks['counts']==dict(DIGEST=235,ORIGIN_ORDER_DIGEST=3,SERVED_DIGEST=9,SERVED_EXTENDED_DIGEST=4)
    assert pinned['exact3_pin']==evidence['exact3_pin']
    assert rows.keys()==pinned['fixtures'].keys()
    for group in pinned['fixtures']:
        assert rows[group]==pinned['fixtures'][group],group
    assert pinned['declaration_blocks']==blocks
    projected=json.loads((work/'projections.json').read_text())
    assert projected==pinned['projections']
    assert projected['counts']['matched']==blocks['total']
    evidence['projections']=projected
    evidence['declaration_blocks']=blocks
    assert hashlib.sha256((work/'blocks.bin').read_bytes()).hexdigest()==blocks['sha256']
    build('blocks')
    driver('blocks','blocks',2)
    assert 'declarations matched 251' in run(2,'./blocks')
    run(2,laser,'test','declarations.lsrk','--target=native64','--json',output='blocks-test.json')
    assert evidence['rungs']['2'][-1]['passed']==blocks['distinct']

def main():
    initial=input_digest()
    evidence['compiler_sha256']=tool_digest()
    results=combined()
    run(2,'bash',oracle/'harvest.sh',work,output='harvest.log')
    evidence['vectors_sha256'] = {p.name:hashlib.sha256(p.read_bytes()).hexdigest() for p in sorted(work.glob('*.bin'))}
    expected = {'entry':10521,'reader':14077,'pool':336,'write':269}
    assert evidence['rungs']['2'][-1]['vectors'] == expected
    env['PLAN_PAGE_BINDINGS']=str(work/'pageabi/page_user.rs')
    release=Path(env['CARGO_TARGET_DIR'])/'release'
    deps=['-Ldependency='+p for p in sorted({str(p.parent) for p in release.rglob("*.rlib")})]
    run(2,env['PLAN_RUSTC'],'--edition=2021','-O','-Cpanic=abort',oracle/'page.rs',
        '--extern','exact_plan='+str(release/'libexact_plan.rlib'),*deps,'-L.','-lstatic=page','-o','page')
    for platform,cmd in [('Native',['./page']),('Wasm',['node',oracle/'page.js'])]:
        line=run(2,*cmd)
        count=(work/'page.bin').stat().st_size
        assert count>0 and line.strip()==f'{platform} page matched {count}'
        evidence['rungs']['2'][-1]['vectors']={'page':count}
    join('arena_probe',['oracle/arena_probe'])
    storage('arena_probe',1)
    evidence['wasm_storage_probe']=dict(evidence['rungs']['2'][-1])
    portable = ['types','entry','reader','oracle/types_test','oracle/entry_test','oracle/read_test']
    replay('portable_vectors',portable+['oracle/replay'],['entry','read'])
    join('read',portable)
    run(2,'python3',oracle/'mutate.py','read')
    build('read')
    verify('read', 'wasm32')
    run(1,laser,'build','read.lsrk','--target=wasm32','--release','--lean','-o','read.wasm')
    driver('native','read',2)
    run(2,'./native')
    run(2,env['PLAN_RUSTC'],'--edition=2021','-O','-Cpanic=abort',oracle/'generated.rs',
        '--extern','exact_plan='+str(release/'libexact_plan.rlib'),*deps,'-L.','-lstatic=read','-o','generated')
    run(2,'./generated',output='generated.log')
    generated=evidence['rungs']['2'][-1]['vectors']
    required={'entry'}|{f'read_{n}' for n in range(9)}|{f'sticky_{n}' for n in range(1,7)}
    assert set(generated)==required and min(generated.values())>=1_000_000
    run(2,'node',oracle/'wasm.js','read.wasm','entry.bin')
    run(2,'node',oracle/'wasm.js','all.wasm','entry.bin')
    run(2,'node',oracle/'wasm.js','imported.wasm','entry.bin')
    run(2,'node',oracle/'read.js')
    writer = ['types','reader','writer','oracle/write_test']
    replay('write_vectors',writer,['write'])
    storage('write_vectors',evidence['rungs']['2'][-1]['passed'])
    join('write',writer)
    run(2,'python3',oracle/'mutate.py','write_vectors')
    build('write')
    run(2,env['PLAN_RUSTC'],'--edition=2021','-O',oracle/'debug_table.rs','-o','table')
    assert run(2,'./table') == (src/'debug.lsrk').read_text()
    pool = ['types','reader','writer','debug','pool','oracle/pool_test']
    replay('pool_vectors',pool,['pool'])
    storage('pool_vectors',evidence['rungs']['2'][-1]['passed'])
    join('pool',pool)
    run(2,'python3',oracle/'mutate.py','pool_vectors')
    build('pool')
    stock_log=run(2,'cargo','test','--offline','--locked','--release','-p','exact-plan',cwd=rust,output='stock.log')
    original=suite(stock_log)
    counts=evidence['rungs']['2'][-1]
    assert counts['passed']>0 and len(original)==counts['passed']+counts['ignored']
    symbols(rust,'stock',2)
    fixtures()
    stock=Path(env["CARGO_TARGET_DIR"])
    integrated(original)
    evidence['files'] = {k:3 for k,g in groups.assignment().items() if g=='lead'}
    if not lead_only:
        evidence['files']['plan/src/lib.rs']=1
    generated=[]
    for name in ['collection.rs','account_collection.rs','paged_collection.rs']:
        expected=list((stock/'release/build/exact-plan').glob('*/out/'+name))
        actual=list((work/'target/release/build/exact-plan').glob('*/out/'+name))
        assert actual and expected and all(p.read_bytes()==expected[0].read_bytes() for p in actual),name
        generated.append(dict(name=name,bytes=actual[0].stat().st_size,
                              sha256=hashlib.sha256(actual[0].read_bytes()).hexdigest()))
    evidence['adapter']['generated']=generated
    staged = work/'aggregate.csv'
    groups.aggregate(results,evidence['files'],staged)
    with staged.open() as f:
        rows = list(csv.DictReader(f))
    assert len({r['rust_path'] for r in rows}) == len(rows) == 41
    owners=groups.assignment()
    for row in rows:
        path = row['rust_path']
        assert len((rust/path).read_bytes().split(b'\n')) == int(row['rust_lines'])
        if lead_only and owners[path] not in ('lead','envelopes'):
            continue
        assert int(row['rung']) == evidence['files'].get(path, 0), path
    assert evidence['compiler_pin'] == (pins/'compiler-pin').read_text().strip(), 'Compiler changed during run'
    assert tool_digest()==evidence['compiler_sha256'], 'Compiler binary changed during run'
    assert initial==input_digest(), 'Sources changed during run'
    if not lead_only:
        publish(src/'aggregate.csv',staged.read_text())
    publish(src/'envelopes/evidence.json',json.dumps(results['envelopes']['evidence'],indent=2)+'\n')
    evidence['ok'] = True

if sys.argv[1:] == ['bench']:
    bench()
elif sys.argv[1:] == ['damaged']:
    sys.exit(subprocess.call([sys.executable,oracle/'damaged.py'],cwd=work))
elif sys.argv[1:] in (['fixtures'], ['builder']):
    # The probes link the top-level release rlib explicitly. Cargo test
    # alone can leave it absent in a clean target directory.
    run(0,'cargo','build','--offline','--locked','--release','-p','exact-plan',cwd=rust)
    run(0,'cargo','test','--offline','--locked','--release','-p','exact-plan','--no-run',cwd=rust)
    if sys.argv[1]=='builder':
        print(run(0,'python3',oracle/'format_inputs.py','builder',output='builder-inputs.log'))
    else:
        fixtures()
        print(evidence['fixture_harvest'])
elif len(sys.argv) == 1 or lead_only:
    try:
        main()
    finally:
        report=json.dumps(evidence,indent=2)+'\n'
        (work/'evidence.json').write_text(report)
        if evidence['ok']:
            publish(receipt,report)
        else:
            print('Failed run retained in',work/'evidence.json',flush=True)
else:
    raise SystemExit('usage: ./check.sh [bench|build|lead|fixtures|builder|damaged]')
