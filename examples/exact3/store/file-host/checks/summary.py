"""Account for measured group gates and code size after the full joined check."""
import csv
import hashlib
import json
from collections import Counter
from pathlib import Path
import re

def read(path):
    data=json.loads(Path(path).read_text())
    assert not data.get('failure'),path
    return data

def sizes():
    counts=Counter()
    for path in Path('.').rglob('*'):
        if 'vendor' in path.parts or not path.is_file():
            continue
        kind=path.suffix
        if kind=='.lsrk':
            label='K tests' if path.stem.endswith('_tests') else ('K oracle' if 'oracle' in path.parts else (
                'Shared declarations' if path.name=='types.lsrk' else 'K implementation'))
        elif kind in ('.rs','.py'):
            role='adapter' if 'adapter' in path.parts else 'oracle and checks'
            label=('Rust ' if kind=='.rs' else 'Python ')+role
        elif kind in ('.sh','.cjs') or path.name=='clang':
            label='Shell and Node'
        else:
            continue
        counts[label]+=len(path.read_text().splitlines())
    print('| Source | Lines |\n|---|---:|')
    for label,n in sorted(counts.items()):
        print(f'| {label} | {n:,} |')


def gates():
    root=read('evidence.json')
    join=root['joined']
    overlay=read('overlay.json')
    assert overlay['joined']['sha256']==join['sha256']
    assert all(root[k]==overlay[k] for k in ('rust_pin','compiler_pin','compiler_sha256','host','rustc'))
    targets=join['targets']
    assert set(targets['modules'])=={p.name for p in Path('shared').glob('*.lsrk') if not p.stem.endswith('_tests')}
    assert len(targets['boundary_controls'])==3
    sweep=read('checks/ledger-sweeps.json')
    if sweep['compiler_sha256']==root['compiler_sha256']:
        assert targets['store_sweep']['sha256']==sweep['sha256']
        assert targets['store_sweep']['edits']==sum(map(len,sweep['results'].values()))
        assert targets['store_sweep']['refused']==sum(row[-1]=='refused' for rows in sweep['results'].values() for row in rows)
    else:
        assert 'store_sweep' not in targets
    assert targets['retirement']['snapshots']==targets['wasm32']['retire_snapshots']==525
    assert len(set(targets['retirement']['rejected']))==10
    assert targets['retirement']['generated_paths']==1000000
    assert targets['fixtures']['counterexamples']==len(targets['fixtures']['unsupported_cross_module_probes'])
    assert set(targets['shared']['arms'])=={'native-o3','native-asan-ubsan','pilot'}
    assert targets['wasm32']['passed']>=targets['shared']['passed']
    entries=read('entries.json')
    provider=read('web-io.json')
    for audit in (entries,provider):
        assert all(root[k]==audit[k] for k in ('compiler_pin','compiler_sha256'))
    assert entries['version']==2 and set(entries['groups'])==set(join['groups'])
    assert entries['passed']==sum(v['passed'] for v in entries['groups'].values())
    assert provider['wasm32']['passed']==provider['passed']==1
    assert set(provider['arms'])==set(targets['shared']['arms'])
    for src,digest in provider['sources'].items():
        assert hashlib.sha256(Path(src).read_bytes()).hexdigest()==digest
    import directory_trace
    related=read('identity/related.json')
    assert set(related['groups'])=={'native','volume','identity'}
    for name,sha in related['groups'].items():
        assert sha==join['group_evidence'][name]
    assert set(related['inputs'])=={directory_trace.stable,directory_trace.reserved,
                                   directory_trace.unnamed,directory_trace.reader}
    assert overlay['rung3']['directory_trace']==directory_trace.expected
    handles=read('handles/extended.json')
    assert handles['group_sha256']==join['group_evidence']['handles']
    assert handles['driver_sha256']==hashlib.sha256(Path('handles/extended.py').read_bytes()).hexdigest()
    assert len(handles['tests'])==28 and all(handles['tests'].values())
    assert set(handles['arms'])==set(targets['shared']['arms'])
    print('Handles extended cases',len(handles['tests']),'distinct observations',handles['observations'])
    window=read('log/window.json')
    assert window['groups']=={k:join['group_evidence'][k] for k in ('log','volume')}
    prefix='native::explore_tests::readers_tests::window_tests::'
    assert all(name.startswith(prefix) for name in window['inputs'])
    fixture=prefix+'in_a_recoverys_window_a_reader_in_another_process_reads_under_its_heads_root'
    assert window['inputs'][fixture]=='fh_load_layout 28672 false 0'
    assert Counter(window['inputs'].values())=={'fh_load_layout 28672 false 0':1,'fh_log_end 4096 8192 12288':4}
    r4=read('native/r4.json')
    for group in ('native','volume'):
        assert r4[group+'_sha256']==join['group_evidence'][group]
    assert r4['entry']=='fh_load_layout' and len(r4['inputs'])==6
    prefix='native::explore_tests::readers_tests::head_sync_tests::r4_tests::'
    assert all(n.startswith(prefix+'r4_') for n in r4['inputs'])
    old=prefix+'r4_three_slot_file_is_refused_without_a_write'
    assert r4['inputs'][old]=='24576 false 65540'
    assert all(words=='28672 false 0' for name,words in r4['inputs'].items() if name!=old)
    assert 'pace::strict_fill_stays_inside_the_log_bounds' in overlay['rung3']['bound_witnesses']
    reached=overlay['rung3']['observed']
    assert all(reached.values()) and overlay['rung3']['observe']['passed']>0
    direct=set(overlay['rung3']['direct'])
    assert direct=={'retirement_step','retirement_event','retirement_at'}
    assert set(reached)==direct | {f for functions in overlay['rung3']['adapters'].values() for f in functions}
    tables=csv.DictReader(open('GROUPS.tsv'),delimiter='\t')
    total=Counter()
    changed_answers=0
    ledger_answers=0
    reused=[]
    print('| Group | K vectors | Generated | Mutations refused | Omitted calls caught | File-host passed | SQLite passed |')
    print('|---|---:|---:|---:|---:|---:|---:|')
    for entry in tables:
        name=entry['group']
        assert join['groups'][name]=='passed',name
        path=Path(name,'evidence.json')
        assert hashlib.sha256(path.read_bytes()).hexdigest()==join['group_evidence'][name],name
        ev=read(path)
        assert all(root[key]==ev[key] for key in ('rust_pin','compiler_pin','compiler_sha256','host','rustc'))
        diff,tests=ev['rung2'],ev['rung3']
        assert diff['tests'] and diff['rejected'] and tests['passed']
        assert entries['groups'][name]['status']=='complete'
        assert entries['groups'][name]['passed']==diff['tests']
        inputs=diff['mutation_inputs']
        assert all(inputs[k]==ev[k] for k in ('host','compiler_pin','compiler_sha256'))
        check=json.dumps([inputs,diff['rejected']],sort_keys=True).encode()
        assert hashlib.sha256(check).hexdigest()==diff['mutation_sha256'],name
        assert all(n>0 for n in diff['rejected'].values())
        if diff['mutation_reused']:
            reused.append(name)
        labels=[]
        for table in inputs['tests']:
            with open(table) as stream:
                labels.extend(row[0] for row in csv.reader(stream,delimiter='\t'))
        assert len(labels)==len(set(labels)) and set(labels)==set(diff['rejected']),name
        if name=='core':
            assert tests['bypass']['rejected'].keys()==tests['bypass']['witnesses'].keys()
            omitted=len(tests['bypass']['rejected'])
            generated=tests['generated_paths']
        else:
            functions=set(tests['observed'])
            assert all(tests['observed'].values()) and functions==set(diff['omission_rejected'])
            assert functions==set(diff['answer_rejected'])
            assert len(functions)==len(diff['answer_rejected'])==len(diff['omission_rejected'])
            changed_answers+=len(functions)
            assert functions==set(overlay['rung3']['adapters'][name])
            omitted=len(functions)
            generated=sum(diff['generated'].values())
        if name=='store':
            ledger=diff['ledger']
            direct={'wh_debt','wh_query','wh_entry','wh_share'}
            assert set(ledger['rejected'])=={prefix+f for prefix in ('skip-','spoil-') for f in direct}
            assert ledger['steps']==16*ledger['batches']>=1_000_000
            fixture=Path('store/oracle/ledger.txt').read_bytes()
            assert ledger['snapshots']==len(fixture.splitlines()) and ledger['snapshots']%16==0
            assert ledger['sha256']==hashlib.sha256(fixture).hexdigest()
            assert diff['vectors']==ledger['snapshots']+len(Path('store/oracle/vectors.txt').read_text().splitlines())
            for trace in (tests,overlay['rung3']):
                assert {'wh_debt-1','wh_debt-2','wh_debt-4','wh_debt-5','wh_query-5'}<=set(trace['ledger_hits'])
            assert tests['bound_witness'] in overlay['rung3']['bound_witnesses']
            generated+=ledger['steps']
            omitted+=len(direct)
            ledger_answers+=len(direct)
        numbers=[diff['vectors'],generated,len(diff['rejected']),omitted,
                 tests['exact-store-file-host']['passed'],tests['exact-store-sqlite']['passed']]
        print('| '+name+' | '+' | '.join(f'{n:,}' for n in numbers)+' |')
        total.update(dict(enumerate(numbers[:4])))
    assert targets['wasm32']['vectors']==total[0]
    publication(join,targets)
    print('Across independent comparisons',list(total.values()))
    print('Changed scalar binding answers rejected',changed_answers)
    print('Changed ledger answers or edits rejected',ledger_answers)
    print('Reused mutation results',reused)
    print('Shared probes on three arms',targets['shared']['passed'])
    print('Joined wasm32 tests and contract refusals',targets['wasm32']['passed'],targets['wasm32']['contracts'])
    print('Retirement snapshots, generated paths and negative controls',targets['retirement']['snapshots'],
          targets['retirement']['generated_paths'],len(targets['retirement']['rejected']))


def publication(join,targets):
    def rows(name):
        with open(name) as stream:
            return list(csv.DictReader(stream,delimiter='\t'))
    seams=rows('SEAMS.tsv')
    history=rows('shared/history.tsv')
    assert len({r['seam'] for r in seams})==len(seams)>=len(history)>0
    assert all(r['state']=='open' for r in seams[len(history):])
    assert sum(r['state']!='open' for r in seams)==len(history)
    assert len(set(row['module'] for row in history))==len(history)
    lengths={}
    for table in Path('.').glob('*/coverage.csv'):
        with table.open() as stream:
            lengths.update((r['rust_path'],int(r['rust_lines'])) for r in csv.DictReader(stream))
    latest=history[-1]
    assert latest['native_sha256']==targets['shared']['sha256']
    # The publication snapshot predates adoption in the group joins.
    # Preserve its hash and follow each subsequent combined replay.
    previous=latest['wasm_sha256']
    adoptions=rows('shared/adoptions.tsv')
    for event in adoptions:
        assert event['previous_wasm_sha256']==previous
        previous=event['wasm_sha256']
        assert previous!=event['previous_wasm_sha256']
        if event['rank']=='web-host' and event['module']=='wh_debt':
            source='vendor/web-host/debt.lsrk'
            assert event['consumer']=='store/join.txt' and source in join['sources']
            assert source in Path(event['consumer']).read_text().splitlines()
            continue
        if event['rank']=='web-host':
            assert event['module']=='wh_rate'
            assert Path('shared/wh_rate.lsrk').read_bytes()==Path('vendor/web-host/rate.lsrk').read_bytes()
        elif event['rank']=='web':
            import runpy
            runpy.run_path('volume/oracle/web_slots.py')
            assert event['module']=='sw_length'
        else:
            rank=int(event['rank'])
            record=history[rank-1]
            assert rank>0 and event['module']==record['module']
            assert seams[rank-1]['state']=='adopted'
        consumer=Path(event['consumer'])
        assert consumer.parent.name in join['groups']
        assert 'from "'+event['module']+'.lsrk" import ' in consumer.read_text()
    # The subsequent directory checks changed two local bodies. Keep
    # the history of shared module adoptions intact.
    revision=read('checks/directory-replay.json')
    assert revision['previous_wasm_sha256']==previous!=revision['wasm_sha256']
    assert revision['wasm_tests']>int(adoptions[-1]['wasm_tests'])
    assert set(revision['sources'])=={'identity/publication.lsrk','native/native.lsrk'}
    for path,digest in revision['sources'].items():
        assert path in join['sources'] and hashlib.sha256(Path(path).read_bytes()).hexdigest()==digest
    assert revision['wasm_sha256']==targets['wasm32']['sha256']
    assert revision['wasm_tests']==targets['wasm32']['passed']
    assert revision['vectors']==targets['wasm32']['vectors']
    assert revision['joined_sha256']==join['sha256']
    last=0
    for i,(seam,record) in enumerate(zip(seams,history),1):
        assert seam['state'] in ('published','adopted')
        paths=seam['rows waiting'].split(',')
        assert len(paths)==len(set(paths))
        count=sum(lengths[path] for path in paths)
        assert count==int(seam['lines waiting']) and (i==1 or last>=count)
        last=count
        assert i==int(record['rank']) and int(record['groups'])==len(join['groups'])
        assert int(record['native_tests'])>0 and int(record['wasm_tests'])>0
        assert int(record['snapshots'])==525 and int(record['negative_controls'])==10
        assert record['module']+'.lsrk' in targets['modules']
    contract=Path('EXPORTS.md').read_text()
    public=set()
    for module in targets['modules']:
        src=Path('shared',module)
        assert str(src) in contract
        for name in re.findall(r'^pub (?:record|fn) (\w+)',src.read_text(),re.M):
            assert name not in public and ('`'+name+'`') in contract,name
            public.add(name)
    sweeps=rows('shared/sweeps.tsv')
    assert {r['file'] for r in sweeps}=={'shared/'+m for m in targets['modules']}|{'handles/directory.lsrk'}
    same=Counter(row['file'] for row in rows('shared/mutation-survivors.tsv'))
    for row in sweeps:
        assert hashlib.sha256(Path(row['file']).read_bytes()).hexdigest()==row['sha256']
        assert int(row['timed_out'])==0
        assert int(row['seeded'])==int(row['refused'])+int(row['survived'])
        assert int(row['survived'])==int(row['later_refused'])+same[row['file']]
    if Path('shared/rechecks.tsv').exists():
        repeated=rows('shared/rechecks.tsv')
        for row in repeated:
            for path,digest in [('file','sha256'),('test','test_sha256')]:
                assert hashlib.sha256(Path(row[path]).read_bytes()).hexdigest()==row[digest]
            assert int(row['timed_out'])==0
            assert int(row['seeded'])==int(row['refused'])+int(row['survived'])
            assert int(row['survived'])==same[row['file']]
    print('Checked publication records',len(history),'stable declarations',len(public))


if __name__=='__main__':
    sizes()
    gates()
