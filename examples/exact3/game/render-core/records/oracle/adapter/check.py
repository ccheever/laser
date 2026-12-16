"""Build the lead's unchanged join. Keep all non-records evidence in scratch."""
import csv
import json
import os
from pathlib import Path
import re
import subprocess
import sys
import tempfile

group = Path.cwd()
root = group.parent
sys.path[:0] = [str(group/'oracle/adapter'), str(root/'oracle'), str(root/'oracle/adapter')]
import join
import overlay
import bypass
import controls

rust = Path(os.environ['RUST_TREE']).resolve()
target = Path(os.environ['CARGO_TARGET_DIR']).resolve()
laser = os.environ['LASER']
work = Path(tempfile.mkdtemp(prefix='records-join.', dir=target))
os.environ['TMPDIR'] = str(work)
print('Combined build in', work, flush=True)
commands = []

def run(*args, cwd=work, label=None, compare=False):
    cmd = list(map(str,args))
    p = subprocess.run(cmd, cwd=cwd, text=True, stdout=subprocess.PIPE, stderr=subprocess.STDOUT)
    log = label or f'log{len(commands)}'
    (work/log).write_text(p.stdout)
    short = ' '.join(cmd).replace(str(work),'$work').replace(str(target),'$CARGO_TARGET_DIR')
    short = short.replace(str(root),'$crate').replace(str(rust),'$RUST_TREE').replace(laser,'$LASER')
    commands.append(dict(command=short,exit=p.returncode,log=log))
    if p.returncode and not compare:
        sys.exit(short+'\n'+p.stdout[-3000:])
    return p.stdout

def layout(tree, name):
    text = run('cargo','test','--offline','--locked','--release','--lib','-p','exact-game-render-core',
               'records::tests::',cwd=tree/'game',label=name+'.log',compare=True)
    tests = dict(re.findall(r'^test records::tests::(\w+) \.\.\. (ok|FAILED)$', text, re.M))
    assert set(tests)=={'a_release_store_carries_no_fault_word',
                        'a_release_store_takes_1_152_bytes_where_a_pointer_is_eight'},text[-2000:]
    assert 'test result:' in text,text[-2000:]
    failures = sorted(k for k,v in tests.items() if v=='FAILED')
    assert bool(failures)==bool(commands[-1]['exit']),text[-2000:]
    print(name,tests,flush=True)
    return dict(tests=tests, failures=failures, sizes=re.findall(r'left: (\d+)\s+right: (\d+)',text))

join.work = work
with (root/'GROUPS.tsv').open() as f:
    groups = {row['group']:row for row in csv.DictReader(f,delimiter='\t')}
with (group/'coverage.csv').open() as f:
    rows = list(csv.DictReader(f))
assert sorted(r['rust_path'] for r in rows)==sorted(groups['records']['paths'].split(','))
for row in rows:
    assert int(row['rust_lines']) == len((rust/row['rust_path']).read_bytes().splitlines()),row
joined = join.join(list(groups))

def suite(tree, name):
    text = run('cargo','test','--offline','--locked','--no-fail-fast','-p','exact-game-render-core',
               '-p','exact-game-2d','--','--test-threads=2', cwd=tree/'game',label=name+'.log', compare=True)
    programs = 0
    packages = {k:dict(passed=0,failed=0,ignored=0) for k in ('exact_game_render_core','exact_game_2d')}
    for line in text.splitlines():
        if 'Running unittests' in line or 'Doc-tests ' in line:
            owner = next(k for k in packages if k in line)
        match = re.match(r'test result: (?:FAILED|ok)\. (\d+) passed; (\d+) failed; (\d+) ignored',line)
        if match:
            programs += 1
            for key,value in zip(packages[owner],match.groups()):
                packages[owner][key] += int(value)
    failures = sorted(re.findall(r'^test (.+) \.\.\. FAILED$',text,re.M))
    assert all(p['passed'] for p in packages.values()) and 'Doc-tests exact_game_render_core' in text,text[-2000:]
    assert sum(p['failed'] for p in packages.values())==len(failures),text[-2000:]
    assert bool(failures)==bool(commands[-1]['exit']),text[-2000:]
    if failures:
        assert failures==['every_test_file_is_registered'] and "workspace's Bun: Os { code: 2" in text,text[-3000:]
    print(name,packages,failures,flush=True)
    return dict(packages=packages,programs=programs,failures=failures),text

def exercise(tree, log, entries):
    cases = {}
    for key,n in [('records::tests',6),('renderer::counted_membership',2),('counted::tests',2),
                  ('counted',11),('lifetimes',6),('order_pose',6),('scopes3',17)]:
        pattern=r'^test '+key+r'::(\w+)(?: - should panic)? \.\.\. ok$'
        cases[key]=sorted(re.findall(pattern,log,re.M))
        assert len(cases[key])==n,(key,cases[key])
    fixture=work/'counted-pages'
    fixture.mkdir()
    extra=run('env','COUNTED_FIXTURE='+str(fixture),'cargo','test','--offline','--locked',
              '-p','exact-game-render-core','--test','suite','counted::','--','--ignored',
              '--show-output','--test-threads=1',cwd=tree/'game',label='counted-extra.log')
    cases['counted_ignored']=sorted(re.findall(r'^test counted::(\w+) \.\.\. ok$',extra,re.M))
    assert len(cases['counted_ignored'])==3
    assert (fixture/'counted.frame').read_bytes()!=(fixture/'seeded/counted.frame').read_bytes()
    # Trace only positive witnesses. Run every original case above, including
    # the workspace registration test even where the Bun process is missing.
    witnesses = {}
    replacements = {}
    for binary in re.findall(r'Running (?:unittests src/lib.rs|tests/(?:suite|screen_hud).rs) \((.*)\)',log):
        exe=Path(binary)
        if not exe.name.startswith(('exact_game_render_core-','suite-','screen_hud-')): continue
        cwd=tree/'game'/('2d' if exe.name.startswith('screen_hud-') else 'render-core')
        args=['--test-threads=1','--show-output']
        if exe.name.startswith('suite-'):
            args.extend(('counted::','lifetimes::','order_pose::','scopes3::','told_pose::',
                         'spatial_bound::','spatial_transition::','blended_depth::','pose_remove_order::'))
        trace=run('env','RC_CHECK_CALL=trace',exe,*args,cwd=cwd)
        passed=set(re.findall(r'^test ([\w:]+) \.\.\. ok$',trace,re.M))
        for case,body in re.findall(r'^---- ([\w:]+) stdout ----\n(.*?)(?=^---- |^successes:|\Z)',trace,re.M|re.S):
            if case not in passed: continue
            for entry in sorted(set(re.findall(r'ENTERED (\w+)',body)) & entries):
                for prefix,marker,found in [('', 'BYPASSED', witnesses),('replace_', 'REPLACED', replacements)]:
                    if entry in found: continue
                    response=run('env','RC_CHECK_CALL='+prefix+entry,exe,'--exact',case,'--test-threads=1',
                                 cwd=cwd,compare=True,label='skip-'+prefix+entry+'.log')
                    if commands[-1]['exit'] and marker+' '+entry in response and 'test result: FAILED' in response:
                        found[entry]=case
    assert entries<=witnesses.keys(),sorted(entries-witnesses.keys())
    assert entries<=replacements.keys(),sorted(entries-replacements.keys())
    return cases,witnesses,replacements

entries = {'gd_tree','rc_payload_extent'}
for path in join.sources(group):
    entries.update(re.findall(r'@export_abi\npub fn (rc_\w+)',path.read_text()))
# These operations moved inside K. No adapter call may bypass the page.
internal={'rc_count_layout','rc_count_select','rc_count_policy','rc_clip_alloc','rc_records_alloc_clip','rc_clip_change','rc_payload_named','rc_next_generation','rc_clip_split','rc_count_next','rc_count_vertices','rc_count_step','rc_count_push'}
body='\n'.join(p.read_text() for p in join.sources(group))
for name in internal:
    assert len(re.findall(r'\b'+name+r'\(',body))>=2,name
entries-=internal
controls.entries=entries
bypass.instrument=controls.install
stock = layout(rust,'stock-release')
control,stock_log = suite(rust,'stock')
tree,digest=overlay.prepare(run,work,rust,target,laser,trace=True)
assert controls.actual(tree)==entries,controls.actual(tree)^entries
# Keep the adapter cache separate from stock. Each run links a fresh
# archive-specific rlib, and every entry must be observed at runtime.
# Cargo releases its build lock before rustdoc and the per-entry
# probes finish. Keep an exclusive loan through the last release test.
import fcntl
cache = target/os.environ.get('RC_RECORDS_CACHE','records-adapter')
cache.mkdir(exist_ok=True)
cache_lock=(cache/'.records.lock').open('a')
fcntl.flock(cache_lock,fcntl.LOCK_EX)
os.environ['CARGO_TARGET_DIR']=str(cache)
result,log=suite(tree,'adapter')
assert control==result,(control,result)
def outcomes(text):
    # Doctest line numbers shift when neighboring Rust bodies are replaced.
    text=re.sub(r' \(line \d+\)', '', text)
    return sorted(re.findall(r'^test (.+) \.\.\. (ok|FAILED|ignored)\b',text,re.M))

assert outcomes(stock_log)==outcomes(log), 'different debug cases or outcomes'
cases,witnesses,replacements=exercise(tree,log,entries)
adapted=layout(tree,'adapter-release')
assert set(adapted['failures'])<=set(stock['failures']),(stock,adapted)
report=json.loads((group/'evidence.json').read_text())
proof=dict(archive_sha256=digest,control=control,adapter=result,cases=cases,
           refused_bypasses=witnesses,refused_replacements=replacements,release_layout=dict(stock=stock,adapter=adapted),commands=commands)
proof['join']=dict(command='python3 oracle/adapter/check.py',sha256=joined['sha256'])
for name in ('native64','wasm32'):
    proof['join'][name]={k:v for k,v in joined[name].items() if isinstance(v,int)}
proof['passed']=not (result['failures'] or stock['failures'] or adapted['failures'])
if proof['passed']:
    report['rungs']['3']=proof
else:
    report['integration_attempt']=proof
(group/'evidence.json').write_text(json.dumps(report,indent=2)+'\n')
print(len(witnesses),'records bypasses refused. Integration passed:',proof['passed'])
print(len(replacements),'post-call replacements refused. No new failures against stock.')
