"""Stage each file's reachable K tests, then verify or refresh bounded samples."""
import csv, hashlib, json, os, re, shlex, shutil, subprocess, sys
from pathlib import Path
from services import digest, fault_cases

FOCUS={'shapes':'shape_types','static':'static_data','assertions':'asserts',
       'tagged':'tagged_enums','statements':'stmts'}
SOURCE='if [ -n "${K_SHELL_ENV:-}" ]; then . "$K_SHELL_ENV"; fi; '


def inputs(root,graph):
    # Hash source inputs as well as the assembled modules. In particular
    # no change to a dependency hidden by a join can silently carry over.
    paths=[root/f for f in ('base.txt','sources.txt','check.sh','oracle/vectors.tsv')]
    for folder in (root,root/'repro',root/'oracle',root.parent/'foundation'):
        paths.extend(folder.glob('*.lsrk'))
    paths.extend((root/'vendor').rglob('*.lsrk'))
    paths.extend((root/'oracle').glob('*.py'))
    paths.extend(root.parent/'oracle'/f for f in ('join.py','cli.py','shared.py','parity_report.py'))
    paths.append(root.parent/'types.lsrk')
    paths.extend(root.parent/'shared'/f for f in graph if (root.parent/'shared'/f).is_file())
    paths.extend(root.parent/'vendor/base'/(f+'.lsrk') for f in
                 ('fields','text','checksum','radix','cursor','number','table'))
    paths.append(root.parent/'vendor/num/records.lsrk')
    paths.extend(root.parent/'vendor/plan/shared'/(f+'.lsrk') for f in ('builder','records','tables','rows'))
    paths.extend(root.parent/'vendor/contract/types/shared'/(f+'.lsrk') for f in
                 ('checked','checked_shapes','ternaries','lexical','inferred'))
    from shared import PLAN_ROWS
    paths.extend(root.parent/'vendor'/(f+'.lsrk') for f in PLAN_ROWS)
    pin=os.environ['K_PIN']
    assert ('git='+pin) in subprocess.check_output([os.environ['LASER'],'--version'],text=True)
    return dict(compiler=pin,compiler_pin_sha256=hashlib.sha256(pin.encode()).hexdigest(),
                files={os.path.relpath(p,root):digest(p) for p in sorted(set(paths))},modules=graph)


def focused(source,part):
    # Follow references from each test back to the production declarations.
    # Select whole functions, including their annotations, before seeding.
    from cli import declarations
    _,defs=declarations(source)
    _,owned=declarations(part)
    direct={k:set(re.findall(r'\b\w+\b',re.sub(r'"(?:[^"\\]|\\.)*"|//[^\n]*','',s)))&defs.keys()
            for k,s in defs.items()}
    def closure(keys):
        todo=list(keys)
        seen=set()
        while todo:
            key=todo.pop()
            if key not in seen:
                seen.add(key)
                todo.extend(direct[key]-seen)
        return seen
    cases=[k for k in defs if k.startswith('test_') and closure([k])&owned.keys()]
    assert cases,owned.keys()
    keep=closure(set(cases)|owned.keys())-owned.keys()
    return '\n'.join(v for k,v in defs.items() if k in keep),cases


def prepare(root,work,graph,name,source):
    folder=work/'trials'/name[:-5]
    if folder.exists(): shutil.rmtree(folder)
    folder.mkdir(parents=True)
    shutil.copyfile(root/name,folder/name)
    part=(root/name).read_text()
    if name=='visits.lsrk':
        for key in graph: shutil.copyfile(work/key,folder/key)
        fault_cases(root,folder)
        tests=(folder/'visits_test.lsrk').read_text()
        cases=re.findall(r'^pub fn (test_cl_expressions_\w+)\(',tests,re.M)
        fast=full=tests
        join='cat '+name+' '
    else:
        from join import joined
        body=joined(root/name).expandtabs(2)
        assert source.count(body)==1
        full=source.replace(body,'')
        fast,cases=focused(source,part)
        join='grep -hv "^from " '+name+' '
    assert cases and len(cases)==len(set(cases))
    runner='\npub fn replay_fast(x: u32) -> u32:\n  facets fuel\n'
    runner+=''.join('  if not '+case+'(): return 0\n' for case in cases)
    (folder/'fast').write_text(fast+runner+'  return x\n')
    (folder/'full').write_text(full)
    quick=SOURCE+join+'fast > trial.lsrk && result=$("$LASER" run trial.lsrk --entry replay_fast -- 1) && test "$result" = 1'
    replay=SOURCE+join+'full > trial.lsrk && "$LASER" test trial.lsrk'
    return folder,quick,replay,len(cases)


def validate(key,result,known):
    rows=result['edits']
    default=key.endswith('_default')
    name=key.removesuffix('_default')
    assert len(rows)==result['sampled']==(40 if default else 4)
    pending=[r for r in rows if r[-1]=='SURVIVED']
    assert all(r[-1] in ('refused','SURVIVED') for r in rows)
    assert result['refused']==len(rows)-len(pending)
    expected=[(r['line'],r['was'],r['became']) for r in known if
              r['file']==name and r.get('seed','1')==('1' if default else '1243') and r['reason'].strip()]
    assert sorted(tuple(r[:3]) for r in pending)==sorted(expected),(key,pending,expected)


def mutations(root,work,graph,mode):
    sys.path.insert(0,str(root.parent/'oracle'))
    try:
        stamp=inputs(root,graph)
        saved=json.loads((root/'oracle/prior-mutations.json').read_text())
        files=sorted(p.name for p in root.glob('*.lsrk'))
        with (root/'mutation-survivors.tsv').open() as f: known=list(csv.DictReader(f,delimiter='\t'))
        assert all(r['file'] in files for r in known)
        keys={name+suffix for name in files for suffix in ('','_default')}
        if mode=='full':
            assert all(saved.get(k)==v for k,v in stamp.items()),'stale mutation inputs: run ./check.sh mutate'
            assert set(saved['results'])==keys
            for key,row in saved['results'].items(): validate(key,row,known)
            print('Verified',len(keys),'samples on',stamp['compiler'],flush=True)
            return saved
        source=(work/'parity.lsrk').read_text()
        if mode in FOCUS: files=[FOCUS[mode]+'.lsrk']
        record=work/'prior-mutations.json'
        results={}
        for path in (record,root/'oracle/prior-mutations.json'):
            if not path.exists(): continue
            previous=json.loads(path.read_text())
            if all(previous.get(k)==v for k,v in stamp.items()):
                results.update(previous['results'])
        for name in files:
            if all(name+s in results for s in ('','_default')): continue
            folder,fast,run,count=prepare(root,work,graph,name,source)
            print(name,count,'focused tests',flush=True)
            for suffix,seed,n in [('',1243,4),('_default',1,40)]:
                key=name+suffix
                if key in results: continue
                dest=work/(key+'.tsv')
                dest.unlink(missing_ok=True)
                cmd=['kmutate',name,'--root','.','--fast',fast,'--run',run,
                     '--max',str(n),'--seed',str(seed),'--jobs','2','--out','../../'+dest.name]
                proc=subprocess.run(cmd,cwd=folder)
                assert dest.is_file(),(key,proc.returncode)
                with dest.open() as f: rows=list(csv.DictReader(f,delimiter='\t'))
                edits=[[r[k] for k in ('line','was','became','result')] for r in rows]
                refused=sum(r[-1]=='refused' for r in edits)
                assert all(r['file']==name for r in rows) and proc.returncode==int(refused!=len(rows))
                row=dict(command=shlex.join(cmd),focused_tests=count,sampled=len(rows),refused=refused,edits=edits)
                validate(key,row,known)
                results[key]=row
                record.write_text(json.dumps(dict(stamp,results=results),indent=2)+'\n')
        if mode=='mutate': assert set(results)==keys
        for key,row in results.items(): validate(key,row,known)
        print('Verified',len(results),'samples',flush=True)
        return dict(stamp,results=results)
    finally:
        sys.path.pop(0)
