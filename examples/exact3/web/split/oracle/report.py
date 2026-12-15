"""Collect independent lane stages and keep failing suites in the ledger."""
from pathlib import Path
from collections import Counter
import csv, json, os, re
import comparison, integrate, prepare, replay
from prepare import work

def harvest(refresh=False):
    observed=replay.normalize(*prepare.harvest())
    path=Path('oracle/vectors.json')
    if refresh:
        path.write_text(json.dumps(observed,separators=(',',':'))+'\n')
    assert observed==replay.vectors(), 'publication vectors differ from the pinned crate'
    return observed

def audit(run):
    files=sorted(p.stem for p in Path('.').glob('*.lsrk'))
    run('./oracle/audit.sh',*files)
    return collect_mutations()

def collect_mutations():
    results={}
    for p in sorted(Path('.').glob('*.lsrk')):
        with (work.parent/'split-audit'/(p.stem+'.tsv')).open() as fp:
            rows=list(csv.DictReader(fp,delimiter='\t'))
        lines=p.read_text().splitlines()
        assert len(rows)>0
        for row in rows:
            assert row['file']==p.name and row['source'].strip()==lines[int(row['line'])-1].strip()
            assert row['result']=='refused',row
        results[p.name]=[[int(r['line']),r['was'],r['became']] for r in rows]
    return results

def joined(ev,record):
    ev['rung1']['joined']=record
    ev['rung1']['commands'].append('python3 -B oracle/joined.py')
    assert record['public_functions']['split']==len(ev['rung2']['bypass_witnesses'])

def attach(ev,results,reference):
    assert {'adapted','scroll','web','dependent','traced','sdui','sites','original-sites'}<=results.keys()
    assert set(reference)=={'routes','lib','scroll','fixtures','requests'}
    ev['rung3']=dict(adopted=False,adapter='partial',suites=results,reference=reference)
    for key,item in results.items():
        if item['code']!=0 or not item['suites'] or not item['passed']:
            ev['failures'].append(key+' returned '+str(item['code']))
    for key,item in reference.items():
        if item['code']!=0:
            ev['failures'].append('Rust reference '+key+' returned '+str(item['code']))

def vectors(ev,data):
    ev['rung2']['vectors']=dict(Counter(row[0] for row in data['cases']))
    ev['rung2']['vectors']['runtime']=len(Path('oracle/runtime.tsv').read_text().splitlines())
    tests=re.findall(r'^test (regions::\w+::web_split_\w+) \.\.\. ok$',(work/'harvest-result.log').read_text(),re.M)
    assert len(tests)==4
    ev['rung2']['harvest_tests']=sorted(tests)
    ev['rung2']['harvest']='cargo test --offline --locked -p exact-static-web --lib web_split_'

def combine():
    # A long audit can be run in stages. No passing exit for failed suites.
    ev=json.loads((work/'verified.json').read_text())
    assert ev['compiler_pin']==os.environ['K_PIN']
    data=json.loads((work/'new.json').read_text())
    assert data==replay.vectors()
    vectors(ev,data)
    ev['rung2']['mutations']=collect_mutations()
    ev['rung2']['mutation_command']='./oracle/audit.sh arms documents library publication runtime selector'
    joined(ev,json.loads((work/'joined.json').read_text()))
    results=json.loads((work/'integration.json').read_text())
    for key,entry in list(results.items()):
        entry.update(comparison.summarize(key,entry['command'].split(),entry['code']))
    if 'sites' not in results:
        results.update(json.loads((work/'site-tests.json').read_text()))
    ref=json.loads((work/'baseline-tests.json').read_text())
    for key,entry in ref.items():
        entry.update(comparison.summarize('ref-'+key,entry['command'].split(),entry['code']))
    if 'fixtures' not in ref:
        ref['fixtures']=json.loads((work/'reference-fixtures.json').read_text())
    if 'requests' not in ref:
        ref['requests']=json.loads((work/'reference-requests.json').read_text())
    attach(ev,results,ref)
    Path('evidence.json').write_text(json.dumps(ev,indent=2)+'\n')
    return int(bool(ev['failures']))

if __name__=='__main__': raise SystemExit(combine())
