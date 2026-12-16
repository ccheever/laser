"""Compare the production calls observed in unmodified integration cases."""
import json, subprocess
from pathlib import Path
from collections import Counter

# File-specific probes use passing tests so a pre-existing panic cannot
# reject a seeded adapter fault by accident.
probes = [
    ('vocab::entries::headings_answer_in_text_json_and_listings','id'),
    ('vocab::entries::compiler_attributes_answer_in_text_json_and_listings','stock'),
    ('vocab::entries::listed_keywords_compile_and_refused_ones_are_named','skip'),
    ('docs::every_pattern_compiles_with_expected_diagnostics', 'id'),
    ('docs::content_design_readout_has_no_width_ceiling_warning', 'stock'),
    ('docs::every_split_app_in_the_guides_compiles_assembled', 'skip'),
    ('vocab::an_iframe_takes_a_frame_name', 'id'),
    ('vocab::every_content_part_ends_with_one_working_call', 'skip'),
    ('vocab::an_empty_symbol_name_is_no_symbol', 'stock'),
]

# On these examples the very first call succeeds. Cover all four
# public compiler entry points and all three assigned test files.
for case in ('vocab::an_iframe_takes_a_frame_name',
             'vocab::entries::compiler_attributes_answer_in_text_json_and_listings',
             'docs::every_pattern_compiles_with_expected_diagnostics',
             'docs::every_split_app_in_the_guides_compiles_assembled',
             'docs::content_design_readout_has_no_width_ceiling_warning'):
    probes.extend([(case,'mark'),(case,'discard')])

def audit(base, name, env):
    return dict(env,VOCAB_TURN_LOG=str(base/'turns'/name))

def faults(base,binary,cli,env):
    results=[]
    for name,fault in probes:
        test_env=audit(base,'fault-'+fault+'-'+name,env)
        test_env['VOCAB_TURN_FAULT']=fault
        run=subprocess.run([binary,'--exact',name],cwd=cli,env=test_env,
                           stdout=subprocess.PIPE,stderr=subprocess.STDOUT)
        log=run.stdout.decode(errors='replace')
        message={'id':'mixed diagnostic leases','mark':'observed marked K publication',
                 'discard':'discarded K publication'}.get(fault,'missing K compile turn')
        assert run.returncode!=0 and message in log and name+' ... FAILED' in log, (name,log[-800:])
        results.append(dict(test=name,fault=fault,exit=run.returncode,refused=message))
    (base/'turn-faults.json').write_text(json.dumps(results))

def collect(base,cases):
    data={}
    for name in sorted(cases)+['supplemental']:
        file=base/'extra-turns' if name=='supplemental' else base/'turns'/name
        if not file.exists():continue
        lines=file.read_text().splitlines()
        assert len(lines)%2==0 and all(s=='begin' for s in lines[::2]),name
        traces=Counter()
        for trace in lines[1::2]:
            steps=json.loads(trace)
            stages=[s[0] for s in steps]
            assert stages[-1] in (0,1)
            start=stages[0]
            modes={12:'text',11:'source_all',10:'warned' if steps[0][1] else 'path_all'}
            kind=modes[start]
            route={12:list(range(12,20)),10:[10,11],11:[11]}[start]
            assert stages[:-1]==route[:len(stages)-1] and (stages[-1]==1 or stages[:-1]==route)
            assert all(e==w==0 for _,_,e,w in steps[:-1])
            _,_,errors,warnings=steps[-1]
            assert bool(errors)==bool(stages[-1]) and (kind!='text' or errors<=1)
            assert not warnings or kind=='warned'
            traces[(kind,tuple(stages),errors,warnings)]+=1
        data[name]=[dict(kind=k,stages=st,errors=e,warnings=w,count=c) for (k,st,e,w),c in traces.items()]
    # Check multiplicity too. A loop that starts bypassing K halfway
    # through still reports a nonempty trace for the test.
    counts={}
    for name,rows in data.items():
        counts[name]=Counter()
        for row in rows:
            counts[name][row['kind']]+=row['count']
    expected=json.loads(Path(__file__).with_name('turn-inputs.json').read_text())
    assert counts==expected,(counts,expected)
    faults=json.loads((base/'turn-faults.json').read_text())
    assert [(f['test'],f['fault']) for f in faults]==probes
    assert all(f['exit']!=0 for f in faults)
    docs=[n for n in cases if n.startswith('docs::')]
    assert len(docs)==6 and all(data.get(n) for n in docs)
    assert {r['kind'] for n in docs for r in data[n]}=={'text','path_all','source_all','warned'}
    extra=data.pop('supplemental')
    assert {r['kind'] for r in extra}=={'text','path_all','source_all','warned'}
    assert any(r['stages']==(10,1) for r in extra)
    patterns=data['docs::every_pattern_compiles_with_expected_diagnostics']
    assert sum(r['count'] * r['warnings'] for r in patterns)==26
    assert sum(r['count'] for r in patterns)==14
    return dict(cases=data, supplemental=extra, supplemental_command=json.loads((base/'extra-command.json').read_text()), faults=faults)

def supplemental_source(it):
    # Generate a separate target. A failed inventory assertion in the
    # original test must not hide the subsequent compiler inputs.
    vocab=(it/'vocab.rs').read_text()
    body=vocab.split('fn contextual_attributes_are_refused_elsewhere() {',1)[1]
    before=body[:body.index('    let listed:')]
    loop=body[body.index('    for (name, tag, attr)'):body.index('        let error = contract::compile')]
    paths=Path(__file__).with_name('path_inputs.rs').read_text()
    entries=(it/'vocab/entries.rs').read_text()
    tail=entries[entries.index('    let notif = contract::compile('):]
    notification='#[test]\nfn notification() {\n'+tail
    return paths+notification+'''#[test]
fn contextual_sources() {
'''+before+loop+'''
        let _ = name;
        let _ = contract::compile(&source);
    }
}
'''

def additional(base,tree,rust,env):
    assert (tree/'.vocab-scratch').is_file()
    probe=tree/'contract/cli/tests/vocabulary_turn_inputs.rs'
    assert not probe.exists()
    src=supplemental_source(rust/'contract/cli/tests/it')
    log=base/'extra-turns'
    log.unlink(missing_ok=True)
    cmd=['cargo','test','--offline','--locked','-p','contract','--test','vocabulary_turn_inputs','--','--test-threads=1']
    probe.write_text(src)
    try:
        with (base/'extra.log').open('w') as out:
            status=subprocess.run(cmd,cwd=tree,env=dict(env,VOCAB_TURN_LOG=str(log)),
                                  stdout=out,stderr=subprocess.STDOUT).returncode
        if status:
            raise RuntimeError((base/'extra.log').read_text()[-1500:])
        (base/'extra-command.json').write_text(json.dumps(cmd))
    finally:
        probe.unlink()
