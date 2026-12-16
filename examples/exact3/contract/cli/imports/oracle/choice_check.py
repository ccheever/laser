"""Compare the message and span with unknown() from the unmodified source."""
import csv,json,re,shutil
from group_runner import evidence,run,repo,oracle,work,laser,rust
from choice import prepare

def check(samples):
    for f in ('choices.lsrk','choices_test.lsrk','oracle/choice.py','oracle/choice_cases.rs','oracle/adapter/choice_adapter.rs'):
        shutil.copyfile(repo/f,work/f.split('/')[-1])
    inputs=prepare(work,rust)
    run(1,'choices_build',[laser,'build','choices.lsrk','--release','--lean',
                              '--emit-abi','abi','--static-lib','libchoices.a'])
    run(2,'choices_driver',['rustc','--edition=2024','-Awarnings','-O','choice_cases.rs',
                            '-L','native=.','-l','static=choices','-o','choice_cases'])
    result=run(2,'choices_compare',['./choice_cases',str(samples)])
    assert result.strip()==f'{samples} scopes'
    evidence['rungs']['2'][-1].update(comparisons=samples,seed=73)
    names=re.findall(r'^pub fn (test_cli_\w+)\(',(work/'choices_test.lsrk').read_text(),re.M)
    report=json.loads(run(2,'choices_replay',[laser,'test','choice_tests.lsrk','--json']))
    assert report['ok'] and report['passed']==len(names) and len(report['entries'])==1
    assert report['entries'][0]['status']=='complete'
    evidence['rungs']['2'][-1]['passed']=report['passed']
    run(1,'choices_wasm_build',[laser,'build','choice_tests.lsrk','--release','--lean','--target=wasm32',
                                 *[x for name in names for x in ('--wasm-export','laser_'+name)],'-o','choices.wasm'])
    raw=run(2,'choices_wasm',['node',repo.parent/'shared/oracle/wasm.js','choices.wasm',*names])
    assert raw.splitlines()==names
    evidence['rungs']['2'][-1]['passed']=len(names)
    record=json.loads((oracle/'audits/choices.json').read_text())
    assert record['pin']==evidence['compiler_pin'] and record['inputs']==inputs
    ledger=list(csv.DictReader((repo/'mutation-survivors.tsv').open(),delimiter='\t'))
    assert len(record['mutations'])==40
    for m in record['mutations']:
        if m['result']=='refused': continue
        assert m['result']=='SURVIVED' and any(all(row[k]==m[k] for k in ['file','line','was','became'])
            and row['reason'] for row in ledger),m
    evidence['rungs']['2'].append(dict(name='audit_choices',cwd='$WORK/choices-audit',**record))
