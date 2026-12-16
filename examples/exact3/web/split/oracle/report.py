"""Collect independent lane stages and keep failing suites in the ledger."""
from pathlib import Path
from collections import Counter
import hashlib, json, os, re
import comparison, integrate, prepare, replay, sweep
from prepare import work

def harvest(refresh=False):
    observed=replay.normalize(*prepare.harvest())
    path=Path('oracle/vectors.json')
    if refresh:
        path.write_text(json.dumps(observed,separators=(',',':'))+'\n')
    assert observed==replay.vectors(), 'publication vectors differ from the pinned crate'
    return observed

def audit(run):
    _,files=sweep.plan()
    if files: run('./oracle/audit.sh',*files)
    return collect_mutations()

def collect_mutations():
    kept,files=sweep.plan()
    results={k:v['results'] for k,v in kept.items() if not v.get('historical')}
    survivors=[e for k,v in kept.items() if not v.get('historical') for e in v['equivalent']]
    archive={k:v for k,v in kept.items() if v.get('historical')}
    for stem in files:
        refused,equivalent=sweep.sample(stem,work.parent/'split-audit')
        results[stem+'.lsrk']=refused
        survivors.extend(equivalent)
    return dict(mutations=results,equivalent_mutations=survivors,historical_mutations=archive)

def joined(ev,record):
    ev['rung1']['joined']=record
    ev['rung1']['commands'].append('python3 -B oracle/joined.py')
    assert record['public_functions']['split']==len(ev['rung2']['bypass_witnesses'])

def comparable(candidate,control):
    # A startup error, truncated harness or failed build is never a match.
    def valid(r):
        errors=r.get('errors',[])
        return (r['suites']>0 and r['passed']+r['failed']>0 and
                len(errors)==r['failed'] and r['code']==(101 if errors else 0))
    return (valid(candidate) and valid(control) and
            all(candidate[k]==control[k] for k in ('passed','failed','ignored','suites')) and
            Counter(candidate.get('errors',[]))==Counter(control.get('errors',[])) and
            Counter(candidate.get('targets',[]))==Counter(control.get('targets',[])))

def attach(ev,results,reference):
    assert {'subjects','adapted','scroll','web','dependent','traced','sdui','sites','original-sites'}<=results.keys()
    assert set(reference)=={'routes','lib','scroll','fixtures','requests','web'}
    pairs={'scroll':'scroll','dependent':'routes','web':'web'}
    match={k:comparable(results[k],reference[ref]) for k,ref in pairs.items()}
    ev['rung3']=dict(adopted=False,adapter='partial',suites=results,reference=reference,stock_matches=match)
    for key,item in results.items():
        if key in match:
            if not match[key]: ev['failures'].append(key+' differs from stock Rust')
        elif item['code']!=0 or not item['suites'] or not item['passed']:
            ev['failures'].append(key+' returned '+str(item['code']))
    web=reference['web']
    for key in ('lib','fixtures','requests'):
        item=reference[key]
        if not comparable(item,item) or Counter(item.get('errors',[]))-Counter(web.get('errors',[])):
            ev['failures'].append(key+' has incomplete or inconsistent Rust results')
    trace=results['traced']
    if not trace.get('code'):
        expected=set(ev['rung2']['bypass_witnesses'])|{'web_regions_read'}
        assert expected==trace['adapter_bypasses'].keys()==trace['rust_substitutions'].keys()
        assert trace['adapter_limits'] and trace['rust_substitutions_rejected']==len(expected)

def vectors(ev,data):
    kept,fresh=sweep.plan()
    ev['rung2']['retained_mutations']={k:v['compiler_pin'] for k,v in kept.items()}
    ev['rung2']['sample_hashes']={k:v['signature'] for k,v in kept.items() if not v.get('historical')}
    ev['rung2']['fresh_mutations']=dict(files=fresh,compiler_pin=ev['compiler_pin'])
    ev['rung2']['vectors']=dict(Counter(row[0] for row in data['cases']))
    ev['rung2']['vectors']['runtime']=len(Path('oracle/runtime.tsv').read_text().splitlines())
    ev['rung2']['vectors']['files']=len(Path('oracle/files.tsv').read_text().splitlines())
    tests=re.findall(r'^test (regions::\w+::web_split_\w+) \.\.\. ok$',(work/'harvest-result.log').read_text(),re.M)
    assert tests
    ev['rung2']['harvest_tests']=sorted(tests)
    ev['rung2']['harvest']='cargo test --offline --locked -p exact-static-web --lib web_split_'

def combine():
    # A long audit can be run in stages. No passing exit for failed suites.
    ev=json.loads((work/'verified.json').read_text())
    assert ev['compiler_pin']==os.environ['K_PIN'] and ev['rust_pin']==os.environ['EXACT3_PIN']
    # Staged re-collection must refer to the same compiled production unit.
    hashes={p.name:hashlib.sha256(p.read_bytes()).hexdigest() for p in Path('.').glob('*.lsrk')}
    assert hashes==ev['rung1']['implementation_sha256']
    assert hashlib.sha256((work/'websplit.lsrk').read_bytes()).hexdigest()==ev['rung1']['source_sha256']
    assert ev['rung2']['complete_tests']==ev['rung2']['passed']==ev['rung2']['wasm_tests']
    assert hashlib.sha256((work/'replay.lsrk').read_bytes()).hexdigest()==ev['rung2']['replay_sha256']
    data=json.loads((work/'new.json').read_text())
    assert data==replay.vectors()
    vectors(ev,data)
    ev['rung2']['commands'].append('python3 -B oracle/ranges.py')
    ev['rung2']['range_mutations']=json.loads((work/'range-results.json').read_text())
    ev['rung2'].update(collect_mutations())
    if sweep.plan()[1]: ev['rung2']['commands'].append('./oracle/audit.sh '+' '.join(sweep.plan()[1]))
    joined(ev,json.loads((work/'joined.json').read_text()))
    results=json.loads((work/'integration.json').read_text())
    for key,entry in list(results.items()):
        entry.update(comparison.summarize(key,entry['command'].split(),entry['code']))
    ref=json.loads((work/'baseline-tests.json').read_text())
    for key,entry in ref.items():
        entry.update(comparison.summarize('ref-'+key,entry['command'].split(),entry['code']))
    attach(ev,results,ref)
    Path('evidence.json').write_text(json.dumps(ev,indent=2)+'\n')
    return int(bool(ev['failures']))

if __name__=='__main__': raise SystemExit(combine())
