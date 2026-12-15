"""Bundle the recorded stages, preserving any nonzero Cargo exits."""
import hashlib, json, os
from pathlib import Path

def publish(report, full):
    for field in ('compiler_pin','rust_pin','rustc'):
        assert full[field]==report[field]
    report['cargo']={k:{f:v for f,v in info.items() if f!='failure'}
                     for k,info in full['suites'].items()}
    report['sample_command']='kmutate FILE --root . --max 8 --seed 1 --run ./check.sh MODE (test for live_reader, mutation otherwise)'
    report['cargo_output']='integration.json'
    report['control_comparison']='controls.json'
    report['complete']=full['complete']
    for key,info in full['suites'].items():
        if 'failure' in info:
            report['failures'].append(f"{key} exited {info['exit']}, see integration.json")
    for name in ['integration.json','controls.json','baseline.json','store-baseline.json','publication-baseline.json','wasm-baseline.json','sweep.tsv']:
        file=Path(name)
        if file.exists():
            report.setdefault('artifacts',{})[name]=hashlib.sha256(file.read_bytes()).hexdigest()
    if Path('sweep.tsv').exists():
        import csv
        with open('sweep.tsv') as f:
            for row in csv.DictReader(f,delimiter='\t'):
                entry=report.setdefault('sampled_mutations',{}).setdefault(row['file'],{})
                result=row['result']
                entry[result]=entry.get(result,0)+1
                if result!='refused':
                    report['complete']=False
                    report['failures'].append(str(row))
    return report['complete']

def collect(directory,run,extra):
    report=json.loads((directory/'integrate.json').read_text())
    assert report['complete']
    report['publication_wasm']=json.loads(run('node','oracle/publication.mjs',directory/'publication.wasm'))
    report['commands'].extend(extra['commands'])
    report['mode']='separate focused and full runs'
    report['full_run_scope']=('The full run predates the capture, guard, staging, cold replay and stream job extraction '
        'and reader predicate refactor, plus the draw, timer and fixed-slot provider calls. The focused run uses the current sources.')
    full=json.loads(Path('integration.json').read_text())
    ok=publish(report,full)
    Path('evidence.json').write_text(json.dumps(report,indent=2)+'\n')
    return ok
