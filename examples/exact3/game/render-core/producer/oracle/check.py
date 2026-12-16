"""Run the production join and original suites without writing sibling evidence."""
import csv
import json
import os
from pathlib import Path
import re
import shutil
import subprocess
import sys
import tempfile

group = Path.cwd()
root = group.parent
target = Path(os.environ['CARGO_TARGET_DIR']).resolve()
work = Path(tempfile.mkdtemp(prefix='producer-join.', dir=target))
os.environ['TMPDIR'] = str(work)
rust = Path(os.environ['RUST_TREE']).resolve()
laser = os.environ['LASER']
print('Producer work in', work, flush=True)
mode = sys.argv[1]
# The parent join owns its provider list. Stage the union until the lead
# includes the new contracts centrally. Never publish other groups' outputs.
staged = work/'core'
shutil.copytree(root, staged)
order = staged/'shared/sources.order'
for name in ('declarations', 'passes'):
    path = f'contracts/{name}.lsrk'
    if path not in order.read_text().splitlines():
        with order.open('a') as f:
            f.write(path+'\n')

sys.path[:0] = [str(staged/'oracle'), str(staged/'oracle/adapter')]
import join
import overlay
import bypass
import routes
import compare
import producer_audit as audit

def inventory():
    expected = {row['rust_path']:(row['rust_lines'],row['kind']) for row in
                csv.DictReader((root/'inventory.csv').open()) if row['group']=='producer'}
    ledger=list(csv.DictReader((group/'coverage.csv').open()))
    assert len(ledger)==len(expected) and expected=={
        r['rust_path']:(r['rust_lines'],r['kind']) for r in ledger}
    for name,(lines,_) in expected.items():
        assert len((rust/name).read_bytes().split(b'\n'))==int(lines),name
    # In the lead's aggregate staging area base is outside the copy.
    snapshots=root.parents[1]/'base/snapshot'
    if snapshots.is_dir():
        current=max(p for p in snapshots.iterdir() if p.is_dir() and p.name.isdigit())
        for f in (root/'vendor/base').glob('*.lsrk'):
            assert f.read_bytes()==(current/f.name).read_bytes(),f
            print(f.name,'matches base',current.name,flush=True)
        return current.name
    if os.getenv('RC_JOIN_CHECK')!='1':
        raise FileNotFoundError(snapshots)

def mutations():
    import modules as sweep
    report=sweep.run(group,work,staged,False)
    keys=('file','line','was','became')
    def key(r):
        return tuple(r[k] for k in keys)
    expected={key(r) for r in csv.DictReader((group/'mutation-survivors.tsv').open(),delimiter=chr(9)) if r['reason']}
    survivors=[key(r) for path in (group/'oracle/sweeps').glob('*.tsv')
               for r in csv.DictReader(path.open(),delimiter=chr(9)) if r['result']=='SURVIVED']
    assert len(survivors)==len(expected) and set(survivors)==expected,survivors
    return report

def differential():
    # Only the standalone group lacks the records provider from the join.
    # Stage it unchanged for this invocation and restore the production order.
    provider=staged/'shared/records_provider.lsrk'
    shutil.copyfile(staged/'records/records.lsrk',provider)
    prior=order.read_text()
    try:
        order.write_text(prior+'records_provider.lsrk\n')
        replay()
    finally:
        order.write_text(prior)
        provider.unlink()

def replay():
    command=[sys.executable, '../oracle/group.py', mode]
    if mode=='bench':
        result=subprocess.run(command,cwd=staged/'producer',text=True,stdout=subprocess.PIPE,check=True)
        print(result.stdout,end='')
        folder=Path(result.stdout.splitlines()[0].split("Logs in ",1)[1])
        expected=result.stdout.splitlines()[2].split(',')[-1]
        print('process_sample,first,rust_peak_rss,k_peak_rss,flat_peak_rss,digest')
        for i in range(9):
            sizes=[0]*3
            for j in range(3):
                arm=(i+j)%3
                output=folder/'digest'
                with output.open('w') as f:
                    p=subprocess.Popen([folder/'bench',str(arm)],cwd=folder,stdout=f)
                    _,status,usage=os.wait4(p.pid,0)
                    p.returncode=os.waitstatus_to_exitcode(status)
                assert p.returncode==0 and output.read_text().strip()==expected
                sizes[arm]=usage.ru_maxrss
            print(i,i%3,*sizes,expected,sep=',')
        return
    subprocess.run(command,cwd=staged/'producer',check=True)
    if mode == 'record':
        shutil.copyfile(staged/'producer/oracle/vectors.txt', group/'oracle/vectors.txt')

def integration():
    # The shared writer is used only by the joined GPU consumer.
    path='contracts/writer.lsrk'
    if path not in order.read_text().splitlines():
        with order.open('a') as f:
            f.write(path+'\n')
    join.work = work
    groups = [row['group'] for row in csv.DictReader((staged/'GROUPS.tsv').open(),delimiter=chr(9))]
    linked = join.join(groups)
    commands = []
    def run(*args, cwd=work, label=None):
        cmd = list(map(str,args))
        log = work/(label or f'build{len(commands)}.log')
        with log.open('w') as f:
            p = subprocess.run(cmd, cwd=cwd, stdout=f, stderr=subprocess.STDOUT)
        pretty = ' '.join(cmd).replace(str(work),'$work').replace(str(target),'$target').replace(str(rust),'$RUST_TREE')
        commands.append(dict(command=pretty,exit=p.returncode))
        data = log.read_text()
        if label in ('stock.log','adapter.log'):
            failures = compare.check_status(p.returncode, data)
            if failures:
                print(label,failures,compare.MISSING,flush=True)
            return data
        if p.returncode:
            print(data[-5000:])
            sys.exit(f'{pretty} failed. See {log}')
        return data
    test=('cargo','test','--offline','--locked','--no-fail-fast','-p','exact-game-render-core',
          '-p','exact-game-2d','--','--test-threads=2')
    stock=run(*test,cwd=rust/'game',label='stock.log')
    bypass.replacements.update(audit.FAULTS)
    try:
        tree, digest = overlay.prepare(run, work, rust, target, laser, trace=True)
    finally:
        for name in audit.FAULTS: del bypass.replacements[name]
    reviewed=audit.check(tree/'game/render-core/src',group,rust/'game/render-core/src')
    os.environ['CARGO_TARGET_DIR'] = os.getenv('RC_PRODUCER_TARGET',str(work/'adapter-target'))
    print('Running render-core and 2d in',tree,flush=True)
    log = run(*test,cwd=tree/'game',label='adapter.log')
    expected,actual=compare.outcomes(stock),compare.outcomes(log)
    assert expected and expected==actual, (expected-actual,actual-expected)
    failures=compare.check_status(commands[-1]['exit'],log)
    packages = {}
    programs = 0
    for line in log.splitlines():
        if 'Running unittests' in line or 'Doc-tests ' in line:
            package = next(n for n in ('exact_game_render_core','exact_game_2d') if n in line)
            packages.setdefault(package,dict(passed=0,ignored=0,failed=0))
        result = re.match(r'test result: (?:ok|FAILED). (\d+) passed; (\d+) failed; (\d+) ignored',line)
        if result:
            programs += 1
            packages[package]['passed'] += int(result[1])
            packages[package]['failed'] += int(result[2])
            packages[package]['ignored'] += int(result[3])
    assert 'Doc-tests' in log and len(packages)==2 and all(p['passed'] for p in packages.values())
    cases = {}
    for r in csv.DictReader((group/'coverage.csv').open()):
        if r['kind']!='test': continue
        file = Path(r['rust_path'])
        name = file.stem
        names = re.findall(r'^test '+name+r'::(\w+)(?: - should panic)? \.\.\. ok$',log,re.M)
        assert len(names)==(rust/file).read_text().count('#[test]') and names, (name,names)
        cases[name]=names
    print(packages,flush=True)
    post=run('cargo','test','--offline','--locked','-p','exact-game-post','--test','suite',
        'cinematic_post::depth_steps_and_bloom_coexist_with_time_and_validate_in_naga',
        '--','--exact',cwd=tree/'game',label='post.log')
    assert 'test result: ok. 1 passed' in post
    witnesses = compare.trace(work,tree,log,post,failures,bypass)
    trace = routes.check(work)
    probe = staged/'oracle/adapter/direct.rs'
    probe.write_text(probe.read_text().replace('fn main() {','fn main() {\n    include!("../../producer/oracle/adapter/direct.rs");'))
    direct = routes.direct(work,witnesses)
    audit.direct_results(work,direct)
    assert set(reviewed['entries']) <= set(witnesses) | set(direct['refused'])
    return dict(caller_review=reviewed,stock_and_adapter_failures=failures,diagnostic=compare.MISSING if failures else None,archive_sha256=digest,commands=commands,programs=programs,packages=packages,cases=cases,
                joined=linked['sha256'],trace=trace,direct=direct,refused_bypasses=witnesses,
                refused_replacements=sorted(bypass.replacements))

if mode == "sweep":
    import modules as sweep
    print(sweep.run(group,work,staged,True))
    sys.exit(0)
if mode=='check':
    snapshot=inventory()
    sweeps=mutations()
if mode != 'integrate':
    differential()
if mode == 'check':
    result = json.loads((staged/'producer/evidence.json').read_text())
    result['base_snapshot']=snapshot
    result['rungs']['2']['kmutate']=sweeps
    if os.getenv('RC_JOIN_CHECK')!='1':
        data=integration()
        if data['stock_and_adapter_failures']:
            result['integration_attempt']=data
        else:
            result['rungs']['3']=data
    (group/'evidence.json').write_text(json.dumps(result,indent=2)+'\n')
elif mode == 'integrate':
    (work/'integration.json').write_text(json.dumps(integration(),indent=2)+'\n')
