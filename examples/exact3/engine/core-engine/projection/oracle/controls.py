"""Run the export comparisons against a scratch build of the real bindings.

The binding-level controls substitute the Rust result at the ABI boundary.
A matching scalar alone cannot prove the call happened. Record a completed
foreign call too. No counters or substitutions enter the production library.
"""
from pathlib import Path as P
import json, re, subprocess
from harvest import work, tree, src, package, env

def entries():
    paths = [src / (name+'.rs') for name in ('publication','publication/structure','routing','image_sizes','publish','state','native')]
    text = '\n'.join(p.read_text() for p in paths)
    names = set(re.findall(r'ce_bindings::(ce_\w+)',text))
    for abi in ['projection','ledger']:
        methods = set(re.findall(r'pub fn r#(\w+)\(', (work/'abi'/(abi+'.rs')).read_text()))
        names.update(name for name in methods if re.search(r'\.'+name+r'\(0[,)]',text))
    return names

def instrument(text,names):
    result=[]
    active=None
    for line in text.splitlines():
        m=re.search(r'pub fn (?:r#)?(\w+)\(.*-> Result<(u32|u64|bool),',line)
        if m:
            active=m.groups() if m[1] in names else None
        if active and re.search(r'(let (st|pair) = |status\()unsafe \{',line):
            name,ty=active
            cast='v != 0' if ty=='bool' else 'v as '+ty
            result.append(f'    if let Some(v)=crate::substitute("{name}") {{ return Ok({cast}); }}')
            result.extend([line,f'    crate::observed("{name}");'])
            active=None
        else:
            result.append(line)
    return '\n'.join(result)+'\n'

def run():
    names=entries()
    baseline=set(P("oracle/adapter-entries.txt").read_text().split())
    assert names==baseline, (names-baseline,baseline-names)
    exported=set()
    for f in P('join.list').read_text().splitlines():
        if not f.startswith('vendor/'):
            exported.update(re.findall(r'@export_abi\s+pub fn (ce_\w+)', P(f).read_text()))
    all_names=names|exported
    test=package/'tests'/'projection_exports.rs'
    bindings=[instrument((work/'abi'/(name+'.rs')).read_text(),all_names) for name in ['projection','ledger']]
    body=P('oracle/exports.rs').read_text()
    test.write_text(body+'\nmod k {\n'+bindings[0]+'\npub mod ledger {\n'+bindings[1]+'\n}}\n')
    cmd=['cargo','test','--offline','--locked','-p','exact-core-engine','--test','projection_exports','--no-run','--message-format=json']
    print(' '.join(cmd),flush=True)
    log=work/'exports.log'
    try:
        result=subprocess.run(cmd,cwd=tree,env=env,text=True,capture_output=True)
        messages=[json.loads(s) for s in result.stdout.splitlines()]
        log.write_text(result.stderr+''.join(m['message']['rendered'] for m in messages if m['reason']=='compiler-message'))
        assert not result.returncode,log.read_text()[-2500:]
        binary,=[m['executable'] for m in messages if m.get('executable') and m['target']['name']=='projection_exports']
    finally:
        test.unlink()
    def trial(name):
        r=subprocess.run([binary,'--nocapture','--test-threads=1'],cwd=tree,env=dict(env,SKIP_EXPORT=name),
                         text=True,stdout=subprocess.PIPE,stderr=subprocess.STDOUT)
        if name:
            assert r.returncode==101 and 'skipped ABI '+name+'!' in r.stdout,r.stdout[-1400:]
        else:
            assert not r.returncode,r.stdout[-1700:]
        return r.stdout
    output=trial('')
    (work/'exports-run.log').write_text(output)
    counts={k:int(v) for k,v in re.findall(r'compared (\w+) (\d+)',output)}
    assert all_names==set(counts), (all_names-counts.keys(),counts.keys()-all_names)
    refused=[]
    for key in sorted(names):
        trial(key)
        refused.append(key)
    print('Rust comparisons',len(counts),sum(counts.values()),'adapter bypasses refused',len(refused),flush=True)
    return dict(build=' '.join(cmd),run='projection_exports --nocapture --test-threads=1',
                comparisons=counts,adapter_entries=sorted(names),refused=refused)
