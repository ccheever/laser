"""Compare unmodified test programs and record the exhaustive law counters."""
import hashlib
import json
import re
import shutil
from pathlib import Path

def summarize(log):
    packages = {}
    programs = 0
    for line in log.splitlines():
        if 'Running unittests' in line or 'Doc-tests ' in line:
            name = next(p for p in ('exact_game_render_core','exact_game_2d') if p in line)
            counts = packages.setdefault(name,dict(passed=0,failed=0,ignored=0))
        result = re.match(r'test result: (?:ok|FAILED)\. (\d+) passed; (\d+) failed; (\d+) ignored',line)
        if result:
            programs += 1
            for k,n in zip(counts,result.groups()):
                counts[k] += int(n)
    failures = sorted(re.findall(r'^test (.+) \.\.\. FAILED$',log,re.M))
    assert sum(c['failed'] for c in packages.values())==len(failures)
    assert len(packages)==2 and all(c['passed'] for c in packages.values())
    assert 'Doc-tests exact_game_render_core' in log
    return dict(packages=packages,programs=programs,failures=failures)

def compare(work):
    log = (work/'adapter.log').read_text()
    baseline = (work/'stock.log').read_text()
    result = summarize(log)
    assert result==summarize(baseline), (result,summarize(baseline))
    if result['failures']:
        assert not shutil.which('bun') and result['failures']==['every_test_file_is_registered']
        error='run the registration check with the workspace\'s Bun: Os { code: 2, kind: NotFound, message: "No such file or directory" }'
        assert error in log and error in baseline
        result['stock_and_adapter_failure']=error
    cases={}
    for name in ('arrival::tests','shelf_waits','shelf_ready::model','shelf_ready::pictures'):
        pattern=r'^test '+name+r'::([\w:]+) \.\.\. ok$'
        passed=sorted(re.findall(pattern,log,re.M))
        assert passed and passed==sorted(re.findall(pattern,baseline,re.M))
        cases[name]=passed
    result.update(cases=cases,stock=summarize(baseline))
    return result

def publish(work):
    result=compare(work)
    result["arithmetic"]=json.loads((work/"arithmetic.json").read_text())
    slow=(work/'shelf-laws.log').read_text()
    ignored=sorted(re.findall(r'^test shelf_ready::([\w:]+) \.\.\. ignored', (work/'adapter.log').read_text(),re.M))
    selected=sorted(re.findall(r'^test shelf_ready::([\w:]+) \.\.\.',slow,re.M))
    assert selected and selected==ignored
    assert f'test result: ok. {len(selected)} passed; 0 failed; 0 ignored' in slow
    result['cases']['shelf_ignored']=selected
    model=re.search(r'arrival law: (\d+) words, (\d+) paired events, (\d+) complete frame/report comparisons; (\d+) state invariant checks',slow)
    pictures=re.search(r'sprite/tile arrival: (\d+) words, (\d+) events',slow)
    permutations=re.search(r'all arrival permutations .*: (\d+) cases, (\d+) events',slow)
    result['exhaustive']=dict(permutations=int(permutations[1]),permutation_events=int(permutations[2]),model_words=int(model[1]),paired_events=int(model[2]),
        comparisons=int(model[3]),invariants=int(model[4]),picture_words=int(pictures[1]),picture_events=int(pictures[2]))
    result['archive_sha256']=hashlib.sha256((work/'libjoined.a').read_bytes()).hexdigest()
    result['joined_sha256']=hashlib.sha256((work/'joined.lsrk').read_bytes()).hexdigest()
    for kind,hits in json.loads((work/'calls.json').read_text()).items():
        result['refused_'+kind]=hits
    assert (work/'joined.trace').read_bytes()==(work/'stock.trace').read_bytes()==Path('oracle/lifecycle.txt').read_bytes()
    result['closure_trace_rows']=len((work/'joined.trace').read_text().splitlines())
    result['commands']=json.loads((work/'commands.json').read_text())
    for target in ['native64','wasm32']:
        stats=json.loads((work/(target+'.json')).read_text())
        assert stats['ok'] and stats['lean_certify_ok']
        result[target]={k:stats[k] for k in ['lean_approved_sites','lean_total_sites']}
        result[target]['residual_sites']=len(stats['lean_residuals'])
    evidence=Path('evidence.json')
    data=json.loads(evidence.read_text())
    data['rungs']['3']=result
    data['rungs']['2']['shared_imports']=dict(native_arms=3,tests=2,wasm=2)
    data['rungs']['2']['sweep']=json.loads(Path('oracle/sweep.json').read_text())
    evidence.write_text(json.dumps(data,indent=2)+'\n')
    print('Stock and adapter',result['packages'],result['failures'])
    print('Exhaustive laws',result['exhaustive'])
