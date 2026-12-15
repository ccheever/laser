"""Run each mutant against the corresponding slice of the committed replay."""
from pathlib import Path
import csv, os, subprocess, shutil, sys
from replay import replay_vectors
from stage import stage_k

def groups(name):
    src=name+'.lsrk'
    if name=='witness_plan':
        return groups('web_decode')+['vendor/base/006/pull.lsrk','vendor/base/006/json.lsrk','lowering.lsrk']+groups('witness_build')+[src]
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
        order=['vendor/plan/code/bytecode.lsrk','expr_helpers.lsrk','lowering.lsrk','lower_print.lsrk']
        return [fn for fn in order if fn!=src]+[src]
    return [src]


def sweep(work, target):
    folder=work/('mut_'+target)
    folder.mkdir(exist_ok=True)
    src=target+'.lsrk'
    relevant={
        'expr_helpers': ['source','map','defs','concat','checked_concat','masks','empty_suffix'],
        'expr_calls': ['map'],
        'expr_finite': ['facts'],
        'web_decode': ['decode_bytes'],
        'witness_plan': ['plan_records'],
        'lowering': ['body'],
        'lower_print': ['body'],
        'lower_stage': ['stage_branch'],
        'finite_visit': ['visit_'],
        'alternative_values': ['alt_'],
        'expr_analysis': ['reuse'],
        'expr_alternatives': ['lift','evidence'],
        'witness_build': ['witness_records','witness_action'],
        'witness': ['sha','bytes','digest','witness_priority'],
    }
    labels=relevant[target]
    staged=stage_k(folder,groups(target)).read_text()
    body=Path(src).read_text()
    impl='\n'.join(line for line in body.expandtabs(2).splitlines() if not line.startswith('from '))
    assert impl in staged
    (folder/'head').write_text(staged.split(impl)[0])
    shutil.copy(src,folder)
    tests=replay_vectors()+'\n'+Path('oracle/private.lsrk').read_text()
    for p in sorted(Path('oracle').glob('*_cases.lsrk')):
        tests+='\n'+p.read_text()
    prefix='pub fn test_web_lower_'
    selected=[prefix+x for x in tests.split(prefix)[1:] if any(x.startswith(label) for label in labels)]
    assert selected
    if 'body' in labels: selected.insert(0,Path('oracle/body_test.lsrk').read_text())
    (folder/'tail').write_text('\n'+'\n'.join(selected).expandtabs(2))
    command=f'''ulimit -t 30; (cat head; sed '/^from /d' {src} | expand -t2; cat tail) > trial.lsrk && "$LASER" test trial.lsrk --json'''
    result=report(target)
    fresh=folder/'results.tsv'
    if fresh.exists(): fresh.unlink()
    subprocess.run(['kmutate',str(folder/src),'--root',str(folder),'--max',str(limit(target)),
                    '--run',command,'--out',str(fresh)])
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
    audit={}
    for name in files:
        if rerun: sweep(work,name)
        with report(name).open() as f:
            rows=list(csv.reader(f,delimiter='\t',quoting=csv.QUOTE_NONE))[1:]
        assert len(rows)==limit(name),name
        source=Path(name+'.lsrk').read_text().splitlines()
        for r in rows:
            assert r[0]==name+'.lsrk' and r[7].strip()==source[int(r[1])-1].strip(),r
            assert r[5]=='refused' or (r[5]=='SURVIVED' and tuple(r[:5]) in reasons),r
        audit[name]={'refused':sum(r[5]=='refused' for r in rows),
                     'equivalent':sum(r[5]=='SURVIVED' for r in rows),'report':str(report(name))}
    return audit


if __name__=='__main__':
    work=Path(os.environ['TMPDIR'])
    if sys.argv[1:]:
        for target in sys.argv[1:]: sweep(work,target)
    else: print(summary(work,True))
