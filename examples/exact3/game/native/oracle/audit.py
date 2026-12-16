"""Check inventory integrity, source identity and runtime hit claims."""
from results import evidence, cases as cases_file
import csv
import hashlib
import json
import os
import re
import sys
from collections import Counter
from pathlib import Path
from replay import joined
from probes import required as required_calls,missing

root=Path(os.environ['RUST_TREE'])
rows=list(csv.DictReader(Path('coverage.csv').open()))
files=Path('modules').read_text().split()
assert len(rows)==len({row['rust_path'] for row in rows})==69
assert sum(int(r['rust_lines']) for r in rows)==21873
for row in rows:
    path=root/row['rust_path']
    assert int(row['rust_lines'])==path.read_bytes().count(b'\n'),path
    for file in row['k_paths'].split():
        assert Path(file).is_file(), file
    assert row['kind']!='test' or row['status'] in ('replayed','untouched')
    assert (row['status']=='untouched')==(row['rung']=='0'),row
for path in Path('vendor').rglob('*.lsrk'):
    parent=Path('../..')/path.relative_to('vendor')
    if path.parent==Path('vendor/base'):
        snapshots=sorted(d for d in (parent.parent/'snapshot').iterdir() if d.name.isdigit())
        matches=[d.name for d in snapshots if (d/path.name).is_file() and (d/path.name).read_bytes()==path.read_bytes()]
        print(path,'matches base snapshots',matches)
        assert matches and matches[-1]==snapshots[-1].name,path
        parent=snapshots[-1]/parent.name
    assert path.read_bytes()==parent.read_bytes(),path
for path in Path('.').rglob('*.lsrk'):
    assert len(path.read_bytes().splitlines())<=1500,path
e=json.loads(evidence.read_text())
assert e['compiler']==os.environ['K_PIN']
assert e['binary']==hashlib.sha256(Path(os.environ['LASER']).read_bytes()).hexdigest()
assert e['rung1']['source']==hashlib.sha256(joined(files).encode()).hexdigest()
assert e['rung2']['arms']==3
assert e['rung2']['tests']==sum(len(p.read_text().splitlines()) for p in Path('oracle').glob('*.txt'))+sum(
    len(re.findall(r'(?m)^pub fn test_',p.read_text())) for p in Path('oracle').glob('*_test.lsrk'))
assert set(name for name,_,_ in e['rung2']['mutations'])==set(files)
if 'isolated' not in sys.argv and any(int(r['rung'])>=3 for r in rows):
    packages=e['rung3']['packages']
    # One real dependent is required for integration. Preserve every
    # package exit code. The shell also fails on any additional failed test.
    assert all(packages[name]['exit']==0 and packages[name]['passed'] and packages[name]['entries']
               for name in ('exact-game-native','exact-game-guide'))
    traces=list(csv.DictReader(cases_file.open(),delimiter='\t'))
    assert len(traces)==e['trace_rows']
    assert any(t['package']=='exact-game-guide' and t['thread'].endswith('guide_game_runs_end_to_end')
               and 'gn_capture' in t['entered'].split() for t in traces)
    # Require both directions in the same end-to-end transaction.
    # A hit from another reload test cannot mask a skipped conversion.
    transaction='dev_reload_stdio::full_o14_transaction_carries_world_and_matches_uninterrupted_run'
    row,=[t for t in traces if t['package']=='exact-game-native' and t['thread']==transaction]
    assert {'gn_action','gn_action_text'}<=set(row['entered'].split()),row
    for package,stats in packages.items():
        seen={entry for row in traces if row['package']==package for entry in row['entered'].split()}
        assert seen==set(stats['entries']),package
    hits={row['thread'].split('::')[-1]:row['entered'].split() for row in traces
          if row['package']=='exact-game-native'}
    calls=set(packages['exact-game-native']['entries'])
    normal,mutant=e['rung2']['cursor_retry']['runs']
    assert normal['exit']==0 and mutant['exit']!=0 and normal['tests']==mutant['tests']
    samples=e['rung3']['examples']
    for sample in samples.values(): calls.update(sample['entries'])
    skipped=set()
    if sys.platform!='darwin':
        skipped.update(('gn_metal_admit','gn_metal_restart','gn_metal_notice','gn_admit_bundle','gn_editor'))
    assert not (missing(calls)-skipped),missing(calls)
    for name in ('drift','wharf','lantern-field'):
        assert {'gn_fixture','gn_fixture_next','gn_register'}<=set(samples[name]['entries'])
    for name in ('drift-metal','drift-vulkan','wharf-metal','wharf-vulkan','live-atlas'):
        assert 'gn_gate' in samples[name]['entries']
    for name in ('drift','wharf'):
        screen='metal' if sys.platform=='darwin' else 'vulkan'
        sample=name+'-'+screen
        assert {'gn_fixture','gn_fixture_next','gn_register','gn_bundle'}<=set(samples[sample]['entries'])
        assert re.fullmatch('[0-9a-f]{16}',samples[name]['output'])
        assert samples[name]['output']==samples[sample]['output'],sample
        assert 'gn_bundle_error' in samples[sample+'-directory']['entries']
    if sys.platform=='darwin':
        assert 'gn_admit_bundle' in samples['wharf-metal-pin']['entries']
    if skipped: print('Platform-only probes not run:',sorted(skipped))
    assert e['bypass']['wrappers']>=len(required_calls()) and not e['bypass']['observed']
    assert set(e['bypass']['missing'])==required_calls()
    forwarded=e['bypass']['discarded_results']
    assert len(forwarded)==len(set(forwarded))==e['bypass']['wrappers']
    assert required_calls()<=set(forwarded)
    for call in required_calls()-skipped:
        assert missing(calls-{call})-skipped=={call},call
    scope={'game/native/'+r['rust_path']:set(r['required_native_calls'].split())
           for r in csv.DictReader(Path('oracle/scope.tsv').open(),delimiter='\t')}
    assert set(scope)=={r['rust_path'] for r in rows if r['kind']!='test' and r['rung']=='3'}
    for package,stats in packages.items():
        assert set(stats['entries']) & set.union(*scope.values()),package
    for row in rows:
        if row['status']=='replayed':
            path=root/row['rust_path']
            source=path.read_text()
            cases=re.findall(r'#\[test\]\s*(?:#\[cfg\(debug_assertions\)\]\s*)?fn (\w+)',source)
            assert cases and len(cases)==source.count('#[test]'),path
            for name in cases:
                isolated=e['rung3'].get('isolated_cases',{}).get(path.name+'/'+name,{})
                assert hits.get(name) or (isolated.get('passed')==1 and isolated.get('entries')),(path,name)
        if row['rung']=='3' and row['kind']!='test':
            candidates=set()
            for file in row['k_paths'].split():
                candidates.update(re.findall(r'pub fn (gn_\w+)\(', Path(file).read_text()))
            required=scope[row['rust_path']]
            assert required and required<=candidates and required<=calls|skipped,(row,required-calls)
print('Inventory, vendor sources, proof and test counts agree.')
for key,n in sorted(Counter((row['kind'],row['status'],row['rung']) for row in rows).items()):
    print(*key,n)
