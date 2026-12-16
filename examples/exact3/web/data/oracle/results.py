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
    from fingerprint import recorded_inputs
    import review
    os.environ['WEB_SHARED']=str(Path('..').resolve())
    record=work/'review.json'
    if record.exists() or not files or set(files).intersection({'assets.lsrk','fold.lsrk'}):
        prior=(json.loads(record.read_text()) if record.exists() else
               json.loads(Path('evidence.json').read_text())['rung2'].get('review_faults',{}))
        stage['review_faults']=review.check(work,prior)
        stage.setdefault('commands',[]).append('python3 -B oracle/review.py')
    stage['mutations']=results
    equivalent=list(csv.DictReader(Path('mutation-survivors.tsv').open(),delimiter='\t'))
    stage['mutation_counts']=counts={'refused':0,'build_errors':0,'invalid_ranges_replaced':0,'control_errors':0,'equivalent':0,'unresolved':0}
    for path in sorted(Path('.').glob('*.lsrk')):
        name=str(path)
        if files and name not in files: continue
        info=results.get(name,{})
        if info.get('inputs')!=recorded_inputs(name,info):
            report['failures'].append('Stale mutation inputs for '+name)
        if info.get('compiler_pin')!=os.environ['K_PIN']:
            report['failures'].append('Stale mutation compiler for '+name)
        if not info.get('control_passed'):
            counts['control_errors']+=1
            report['failures'].append('Missing passing control for '+name)
        if info.get('attempts')!=info.get('limit') or not info.get('rows'):
            report['failures'].append('Missing mutation run for '+name)
        for row in info.get('rows',[]):
            if row['result']=='invalid_range':
                replacement=stage.get('review_faults',{}).get(path.stem,{}).get('refused',{}).get(row.get('replacement'))
                if (replacement and row.get('initial_result')=='build_error' and
                    "expected exclusive upper bound" in row.get('error','') and '..<' in row['source']):
                    counts['invalid_ranges_replaced']+=1
                    continue
                report['failures'].append('Missing executable replacement for '+name+' line '+row['line'])
                counts['build_errors']+=1
                continue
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
    stage['ignored_vectors']=limits['ignored_vectors']
    stage['generated']=limits['generated']
    stage['early_returns_refused']=bypass['refused']
    stage['replaced_answers_refused']=bypass['replaced']
    assert bypass['equal_skip']==bypass['equal_replacement']==bypass['replaced']==bypass['refused']
    stage['equal_answer_skips_refused']=bypass['equal_skip']
    stage['equal_answer_replacements_refused']=bypass['equal_replacement']
    stage['cargo_artifacts']=limits['artifacts']
    assert stage['generated'] and min(stage['generated'].values())>=1_000_000
    probes=re.findall(r'probe!\((web_\w+)',Path('oracle/bypass.rs').read_text())
    assert probes and stage['early_returns_refused']==probes
    for cmd in [limits['command'],bypass['command']]:
        if cmd not in stage['commands']: stage['commands'].append(cmd)


def integration(work,report):
    from suite import compare
    stock=report['stock']=json.loads((work/'stock/suite.json').read_text())
    linked=report['rung3']
    if not compare(stock,linked): report['failures'].extend(linked['regressions'])
    def lines(name,needle):
        file=Path('oracle/failures',name+'.txt')
        return [s for s in file.read_text().splitlines() if needle in s] if file.exists() else []
    for label,needle,prop in [('app-data','missing bin/esbuild','same_esbuild_error'),
                              ('authored-data','  left: ','same_observed_snapshot')]:
        if linked[label]['failed'] and stock[label]['failed']:
            a,b=lines(label,needle),lines('stock-'+label,needle)
            linked[label][prop]=bool(a) and a==b
            if not linked[label][prop]: report['failures'].append('Missing or different stock error output in '+label)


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
    assert stage['archive_sha256']==hashlib.sha256(linked.read_bytes()).hexdigest()
    if suite.get('compiler_pin')!=report['compiler_pin'] or suite.get('archive_sha256')!=hashlib.sha256(linked.read_bytes()).hexdigest():
        report['failures'].append('Integrated build differs from the replay build.')
    integration(work,report)
    Path('evidence.json').write_text(json.dumps(report,indent=2)+'\n')
    print(stage['mutation_counts'],report['failures'])
    return not report['failures']


if __name__=='__main__':
    raise SystemExit(0 if collect(Path(os.environ['TMPDIR'])) else 1)
