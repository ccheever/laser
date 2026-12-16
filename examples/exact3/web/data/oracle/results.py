"""Read individual phase outputs without converting a skipped check to a pass."""
import csv, hashlib, json, os
from pathlib import Path


def vectors(work,stage,rewrite=False):
    stage['harvest']={}
    for name in ['entry.jsonl','esm.jsonl','args.jsonl']:
        actual=(work/name).read_bytes()
        if rewrite:
            Path('oracle',name).write_bytes(actual)
        assert actual==Path('oracle',name).read_bytes(),name
        stage['harvest'][name]=len(actual.splitlines())


def audit(work,report,files=None):
    stage=report['rung2']
    results=json.loads((work/'audit/audit.json').read_text())
    stage['mutations']=results
    equivalent=list(csv.DictReader(Path('mutation-survivors.tsv').open(),delimiter='\t'))
    stage['mutation_counts']=counts={'refused':0,'build_errors':0,'control_errors':0,'equivalent':0,'unresolved':0}
    for path in sorted(Path('.').glob('*.lsrk')):
        name=str(path)
        if files and name not in files: continue
        info=results.get(name,{})
        if info.get('compiler_pin')!=os.environ['K_PIN']:
            report['failures'].append('Stale mutation compiler for '+name)
        if not info.get('control_passed'):
            counts['control_errors']+=1
            report['failures'].append('Missing passing control for '+name)
        if info.get('attempts')!=info.get('limit') or not info.get('rows'):
            report['failures'].append('Missing mutation run for '+name)
        for row in info.get('rows',[]):
            if row['result']=='build_error':
                counts['build_errors']+=1
                report['failures'].append('Mutation failed to build or run at '+name+' line '+row['line'])
                continue
            if row['result']=='refused' and row.get('failed_tests'):
                counts['refused']+=1
                continue
            matched=[e for e in equivalent if all(e[k]==row[k] for k in ('file','line','was','became'))]
            if row['result']=='SURVIVED' and len(matched)==1:
                row['reason']=matched[0]['reason']
                counts['equivalent']+=1
            else:
                counts['unresolved']+=1
                report['failures'].append('Mutation '+row['result']+' at '+name+' line '+row['line'])


def native(work,stage):
    import re
    limits=json.loads((work/'limits.json').read_text())
    bypass=json.loads((work/'bypass.json').read_text())
    assert limits['archive_sha256']==stage['archive_sha256']
    stage['list_diagnostics']=limits['matched']
    stage['generated']=limits['generated']
    stage['early_returns_refused']=bypass['refused']
    stage['replaced_answers_refused']=bypass['replaced']
    assert bypass['replaced']==bypass['refused']
    stage['cargo_artifacts']=limits['artifacts']
    assert stage['generated'] and min(stage['generated'].values())>=1_000_000
    probes=re.findall(r'probe!\((web_\w+)',Path('oracle/bypass.rs').read_text())
    assert probes and stage['early_returns_refused']==probes
    for cmd in [limits['command'],bypass['command']]:
        if cmd not in stage['commands']: stage['commands'].append(cmd)


def collect(work):
    report=json.loads((work/'vectors.json').read_text())
    assert report['compiler_pin']==os.environ['K_PIN'] and report['rust_pin']==os.environ['EXACT3_PIN']
    stage=report['rung2']
    stage['commands'].append('python3 -B oracle/harvest.py')
    vectors(work,stage)
    native(work,stage)
    assert stage['passed']==Path(work/'production/replay.lsrk').read_text().count('pub fn test_web_data_')
    from replay import cases
    assert Path(work/'production/replay.lsrk').read_text().endswith(cases().replace('\t','  '))
    audit(work,report)
    stage['commands'].extend(m['command'] for m in stage['mutations'].values() if 'command' in m)
    suite=report['rung3']=json.loads((work/'suite.json').read_text())
    linked=work/'libwebdata.a'
    stage['archive_sha256']=hashlib.sha256((work/'libwebdata.a').read_bytes()).hexdigest()
    if suite.get('compiler_pin')!=report['compiler_pin'] or suite.get('archive_sha256')!=hashlib.sha256(linked.read_bytes()).hexdigest():
        report['failures'].append('Integrated build differs from the replay build.')
    if not suite.get('complete'):
        report['failures'].append('Integrated suite incomplete or failing. See rung3.')
    if (work/'reference.json').exists():
        report['reference']=json.loads((work/'reference.json').read_text())
        def lines(name):
            return [line for line in Path('oracle/failures',name+'.txt').read_text().splitlines() if line.startswith('  left: ')]
        a,b=lines('authored-data'),lines('reference-authored')
        report['reference']['same_observed_snapshot']=bool(a) and a==b
    Path('evidence.json').write_text(json.dumps(report,indent=2)+'\n')
    print(stage['mutation_counts'],report['failures'])
    return not report['failures']


if __name__=='__main__':
    raise SystemExit(0 if collect(Path(os.environ['TMPDIR'])) else 1)
