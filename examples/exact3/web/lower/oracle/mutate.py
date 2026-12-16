"""Run each mutant against the corresponding slice of the committed replay."""
from pathlib import Path
import csv, hashlib, json, os, re, subprocess, shutil, sys
from replay import replay_vectors
from stage import stage_k

def groups(name):
    src=name+'.lsrk'
    if name=='witness_review': return groups('witness_publish')+['witness_check.lsrk',src]
    if name=='witness_map': return ['vendor/base/006/text.lsrk']+groups('witness')+[src]
    if name=='lower_fold': return ['vendor/base/006/text.lsrk','expr_helpers.lsrk']+[p for p in Path('order').read_text().splitlines() if p.startswith('vendor/engine/')]+[src]
    if name=='alternative_fields': return groups('finite_keys')+['expr_alternatives.lsrk','vendor/web/derives/visit.lsrk',src]
    if name=='finite_keys':
        return groups('web_decode')+['vendor/base/006/pull.lsrk','vendor/base/006/json.lsrk']+groups('finite_visit')+[src]
    if name=='lower_walk':
        return list(dict.fromkeys(groups('web_decode')+groups('lower_reasons')+['vendor/web/active/index.lsrk','vendor/web/active/walk.lsrk',src]))
    if name=='lower_reasons': return groups('lower_fold')+['expr_analysis.lsrk','lowering.lsrk',src]
    if name=='witness_check': return groups('witness')+['expr_helpers.lsrk',src]
    if name=='witness_publish': return groups('witness_plan')+[src]
    if name=='witness_plan':
        return groups('lower_fold')[2:]+groups('web_decode')+['vendor/base/006/pull.lsrk','vendor/base/006/json.lsrk','lowering.lsrk']+groups('witness_build')+[src]
    if name=='web_decode': return ['vendor/base/006/text.lsrk','vendor/plan/types.lsrk','vendor/plan/reader.lsrk','vendor/plan/code/layout.lsrk','vendor/plan/code/decode.lsrk',src]
    if name=='expr_helpers': return ['expr_calls.lsrk','vendor/plan/code/bytecode.lsrk',src]
    if name=='expr_calls': return ['expr_helpers.lsrk','vendor/plan/code/bytecode.lsrk',src]
    if name=='witness_build': return ['vendor/base/006/digest.lsrk','vendor/plan/code/bytecode.lsrk','expr_helpers.lsrk','lower_print.lsrk','witness.lsrk',src]
    if name=='witness': return ['vendor/base/006/digest.lsrk',src]
    if name=='lower_stage': return ['vendor/plan/code/bytecode.lsrk','expr_helpers.lsrk','lower_print.lsrk',src]
    if name=='finite_visit': return ['vendor/plan/code/bytecode.lsrk','expr_helpers.lsrk','expr_finite.lsrk','lower_print.lsrk',src]
    if name=='alternative_values': return groups('finite_visit')+['expr_alternatives.lsrk',src]
    if name=='expr_finite': return ['expr_helpers.lsrk',src]
    if name in ('lowering','lower_print'):
        order=groups('lower_fold')+['vendor/base/006/pull.lsrk','vendor/base/006/json.lsrk','vendor/plan/code/bytecode.lsrk','lowering.lsrk','lower_print.lsrk']
        return [fn for fn in order if fn!=src]+[src]
    return [src]


def test_source(target):
    relevant={
        'expr_helpers': ['source','map','defs','concat','checked_concat','masks','empty_suffix'],
        'expr_calls': ['map'],
        'expr_finite': ['facts'],
        'web_decode': ['decode_bytes'],
        'witness_review': ['review_'],
        'witness_map': ['artifact_'],
        'witness_check': ['verify_'],
        'witness_publish': ['publish_'],
        'witness_plan': ['plan_records'],
        'alternative_fields': ['field_'],
        'finite_keys': ['intern_'],
        'lower_walk': ['walk_'],
        'lower_fold': ['fold'],
        'lower_reasons': ['reasons'],
        'lowering': ['body','parameter'],
        'lower_print': ['body'],
        'lower_stage': ['stage_branch'],
        'finite_visit': ['visit_'],
        'alternative_values': ['alt_'],
        'expr_analysis': ['reuse','hint_literal'],
        'expr_alternatives': ['lift','evidence','schedule_'],
        'witness_build': ['witness_records','witness_action'],
        'witness': ['sha','bytes','digest','witness_priority'],
    }
    labels=relevant[target]
    tests=replay_vectors()+'\n'+Path('oracle/private.lsrk').read_text()
    for p in sorted(Path('oracle').glob('*_cases.lsrk')):
        tests+='\n'+p.read_text()
    prefix='pub fn test_web_lower_'
    selected=[prefix+x for x in tests.split(prefix)[1:] if any(x.startswith(label) for label in labels)]
    if target=="expr_calls": selected.append(Path("oracle/unknown.lsrk").read_text())
    assert selected
    if 'body' in labels: selected.insert(0,Path('oracle/body_test.lsrk').read_text())
    return '\n'+'\n'.join(selected).expandtabs(2)


def fingerprint(target):
    digest=hashlib.sha256()
    def add(key,data):
        digest.update(key.encode()+b"\0"+hashlib.sha256(data).digest())
    add("compiler",os.environ["K_PIN"].encode())
    add("selected tests and Rust answers",test_source(target).encode())
    scripts=["mutate","replay","bodies","extra","stage","mutations"]
    paths=[Path("oracle",s+".py") for s in scripts]
    paths.extend(map(Path,["order","../types.lsrk","../shared/file_map.lsrk",*groups(target)]))
    paths.extend(sorted(Path("vendor/base").rglob("*.lsrk")))
    if target=="expr_calls": paths.append(Path("oracle/roster.tsv"))
    for p in paths: add(str(p),p.read_bytes())
    return digest.hexdigest()


def fast_entry(tests):
    names=re.findall(r"(?m)^pub fn (test_\w+)\(",tests)
    assert names
    return ("\npub fn web_lower_fast() -> u32:\n  facets fuel\n"+
            "".join(f"  if not {n}(): return 1\n" for n in names)+"  return 0\n")


def sweep(work, target):
    folder=work/('mut_'+target)
    folder.mkdir(exist_ok=True)
    src=target+'.lsrk'
    staged=stage_k(folder,groups(target)).read_text()
    body=Path(src).read_text()
    impl='\n'.join(line for line in body.expandtabs(2).splitlines() if not line.startswith('from '))
    assert impl in staged
    (folder/'head').write_text(staged.split(impl)[0])
    shutil.copy(src,folder)
    tests=test_source(target)
    (folder/'tail').write_text(tests)
    (folder/'fast').write_text(fast_entry(tests))
    join=f"(cat head; sed '/^from /d' {src} | expand -t2; cat tail) > trial.lsrk"
    quick=join+' && cat fast >> trial.lsrk && "$LASER" run trial.lsrk --entry web_lower_fast > answer && grep -qx 0 answer'
    command=join+' && "$LASER" test trial.lsrk --json'
    result=report(target)
    fresh=folder/'results.tsv'
    if fresh.exists(): fresh.unlink()
    subprocess.run(['kmutate',str(folder/src),'--root',str(folder),'--max',str(limit(target)),
                    '--jobs','1','--fast',quick,'--run',command,'--out',str(fresh)])
    assert fresh.is_file(),target
    shutil.copyfile(fresh,result)


def limit(target):
    return 40 if target in ('expr_helpers','expr_alternatives','expr_calls') else 8


def report(target):
    if target=='expr_calls': target='call'
    return Path('oracle')/(target+'_mutations.tsv')


def summary(work,rerun):
    files=[Path(x).stem for x in Path('order').read_text().splitlines() if '/' not in x]
    assert set(files)=={p.stem for p in Path('.').glob('*.lsrk')}
    with Path('mutation-survivors.tsv').open() as f:
        reasons={tuple(r[:5]) for r in list(csv.reader(f,delimiter='\t',quoting=csv.QUOTE_NONE))[1:] if r[-1]}
    path=Path('oracle/audit.json')
    previous=json.loads(path.read_text()) if path.exists() else {}
    audit={}
    unclassified=[]
    for name in files:
        signature=fingerprint(name)
        old=previous.get(name,{})
        current=old.get('reuse_sha256',old.get('input_sha256'))==signature and report(name).is_file()
        if current:
            current=old.get('report_sha256')==hashlib.sha256(report(name).read_bytes()).hexdigest()
        if not current:
            assert rerun, name+' needs a mutation sweep'
            sweep(work,name)
        pin=old['compiler_pin'] if current else os.environ['K_PIN']
        with report(name).open() as f:
            rows=list(csv.reader(f,delimiter='\t',quoting=csv.QUOTE_NONE))[1:]
        assert len(rows)==limit(name),name
        source=Path(name+'.lsrk').read_text().splitlines()
        for r in rows:
            assert r[0]==name+'.lsrk' and r[7].strip()==source[int(r[1])-1].strip(),r
            assert r[5] in ('refused','SURVIVED'),r
            if r[5]=='SURVIVED' and tuple(r[:5]) not in reasons: unclassified.append(r)
        audit[name]={'compiler_pin':pin,'input_sha256':signature,
                     'report_sha256':hashlib.sha256(report(name).read_bytes()).hexdigest(),
                     'refused':sum(r[5]=='refused' for r in rows),
                     'equivalent':sum(r[5]=='SURVIVED' and tuple(r[:5]) in reasons for r in rows),'report':str(report(name))}
        if current and 'reuse_sha256' in old:
            # Explicit one-time retention, never update a historical guard.
            assert old['retained_at_pin']==os.environ['K_PIN']
            audit[name].update({k:old[k] for k in ('input_sha256','reuse_sha256','retained_at_pin')})
        if rerun and not current: path.write_text(json.dumps(previous|audit,indent=2)+'\n')
    if rerun: path.write_text(json.dumps(audit,indent=2)+'\n')
    assert not unclassified,unclassified
    return audit


if __name__=='__main__':
    work=Path(os.environ['TMPDIR'])
    if sys.argv[1:]:
        for target in sys.argv[1:]: sweep(work,target)
    else: print(summary(work,True))
