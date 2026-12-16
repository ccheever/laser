"""Bundle the recorded stages, preserving any nonzero Cargo exits."""
import hashlib, json, os
from pathlib import Path

def publish(report, full, controls):
    for field in ('compiler_pin','rust_pin','rustc'):
        assert full[field]==report[field]
    report['cargo']={k:{f:v for f,v in info.items() if f!='failure'}
                     for k,info in full['suites'].items()}
    report['sample_command']='kmutate FILE --root . --max 8 --seed 1 --run ./check.sh MODE (test for live_reader, mutation otherwise)'
    report['cargo_output']='integration.json'
    report['control_comparison']='controls.json'
    report['stock_comparison']=controls
    report['complete']=len(full['suites'])==5 and len(controls)==2 and all(x['ok'] for x in controls.values())
    for key,info in full['suites'].items():
        if key in ('web','dependent'):
            if not controls[{'web':'exact-static-web','dependent':'exact-web-routes-check'}[key]]['ok']:
                report['failures'].append(f"{key} differs from stock, see controls.json")
        elif 'failure' in info:
            report['complete']=False
            report['failures'].append(f"{key} exited {info['exit']}, see integration.json")
    for name in ['integration.json','controls.json','baseline.json','store-baseline.json','publication-baseline.json','wasm-baseline.json','sweep.tsv','sweep.json','oracle/calls.tsv','oracle/reply-calls.tsv','oracle/auth-calls.tsv','oracle/auth-cases.jsonl','oracle/build-errors.tsv','mutation-survivors.tsv']:
        file=Path(name)
        if file.exists():
            report.setdefault('artifacts',{})[name]=hashlib.sha256(file.read_bytes()).hexdigest()
    if Path('sweep.tsv').exists():
        import csv,sweep
        with open('sweep.tsv') as f:
            for row in csv.DictReader(f,delimiter='\t'):
                entry=report.setdefault('sampled_mutations',{}).setdefault(row['file'],{})
                result=row['result']
                entry[result]=entry.get(result,0)+1
                if not sweep.explained(row):
                    report['complete']=False
                    report['failures'].append(str(row))
    return report['complete']

def collect(directory,run,extra):
    report=json.loads((directory/'integrate.json').read_text())
    assert report['complete']
    report['publication_wasm']=json.loads(run('node','oracle/publication.mjs',directory/'publication.wasm'))
    report['commands'].extend(extra['commands'])
    report['mode']='separate focused and full runs'
    report['full_run_scope']='Separate runs. Verify the saved integration receipt against the intended adapter revision before using it.'
    full=json.loads(Path('integration.json').read_text())
    ok=publish(report,full,json.loads(Path("controls.json").read_text()))
    Path('evidence.json').write_text(json.dumps(report,indent=2)+'\n')
    return ok
