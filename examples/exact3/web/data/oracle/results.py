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
    stage['mutation_counts']=counts={'refused':0,'equivalent':0,'unresolved':0}
    for path in sorted(Path('.').glob('*.lsrk')):
        name=str(path)
        if files and name not in files: continue
        info=results.get(name,{})
        if info.get('compiler_pin')!=os.environ['K_PIN']:
            report['failures'].append('Stale mutation compiler for '+name)
        if info.get('attempts')!=8:
            report['failures'].append('Missing mutation run for '+name)
        for row in info.get('rows',[]):
            if row['result']=='refused':
                counts['refused']+=1
                continue
            matched=[e for e in equivalent if all(e[k]==row[k] for k in ('file','line','was','became'))]
            if row['result']=='SURVIVED' and len(matched)==1:
                row['reason']=matched[0]['reason']
                counts['equivalent']+=1
            else:
                counts['unresolved']+=1
                report['failures'].append('Mutation '+row['result']+' at '+name+' line '+row['line'])


def collect(work):
    report=json.loads((work/'vectors.json').read_text())
    assert report['compiler_pin']==os.environ['K_PIN'] and report['rust_pin']==os.environ['EXACT3_PIN']
    stage=report['rung2']
    stage['commands']+=['python3 -B oracle/harvest.py','python3 -B oracle/audit.py']
    vectors(work,stage)
    limits=json.loads((work/'limits.json').read_text())
    stage['list_diagnostics']=limits['matched']
    stage['commands'].append(limits['command'])
    assert stage['passed']==Path(work/'production/replay.lsrk').read_text().count('pub fn test_web_data_')
    from replay import cases
    assert Path(work/'production/replay.lsrk').read_text().endswith(cases().replace('\t','  '))
    audit(work,report)
    suite=report['rung3']=json.loads((work/'suite.json').read_text())
    linked=work/'libwebdata.a'
    if os.environ.get('WEB_RECHECK_DIR'):
        # A lead merge can land while the earlier archive is still linked
        # into integration binaries. Keep both builds and their exact scopes.
        prior=json.loads((work/'premerge-vectors.json').read_text())
        report['earlier_integration']={'compiler_pin':prior['compiler_pin'],'rung1':prior['rung1'],'suite':suite,
            'boundary':'Baked guards from facts. List-limit diagnostics in Rust.'}
        final=Path(os.environ['WEB_RECHECK_DIR'])
        if (final/'previous-suite.json').exists():
            prior=json.loads((work/'limits-vectors.json').read_text())
            report['list_integration']={'compiler_pin':prior['compiler_pin'],'rung1':prior['rung1'],
                'suite':json.loads((final/'previous-suite.json').read_text()),
                'boundary':'First list-limit adapter before adding sanitize to the shared assembly.'}
        suite=report['rung3']=json.loads((final/'suite.json').read_text())
        suite['boundary']='Baked guards and list-limit diagnostics from facts. Lane tests, library and dependent.'
        if (final/'linked-vectors.json').exists():
            replay=json.loads((final/'linked-vectors.json').read_text())
            assert not replay['failures'] and replay['compiler_pin']==report['compiler_pin']
            assert replay['rust_pin']==report['rust_pin']
            assert replay['rung2']['passed']==stage['passed']
            linked=work/'last-archive.a'
            assert linked.read_bytes()==(final/'libwebdata.a').read_bytes()
            suite['linked_replay']=replay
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
