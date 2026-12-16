"""Run the same trace with each substituted Rust body restored in turn."""
import hashlib
import json
import os
from pathlib import Path
import re
import shutil
import runpy

from runtime_calls import verify

folder = Path(__file__).parent


def add_trace(root):
    path = root/'text/engine/src/lines/prepared.rs'
    with path.open('a') as f:
        f.write("""
#[cfg(test)]
#[test]
fn te_prepare_trace() {
    let mut data = Vec::<u8>::new();
    let mut emit = |values: &[u32]| {
        for &v in values {data.extend(v.to_le_bytes())}
    };
""")
        for name in ('views', 'filters', 'jobs', 'trace'):
            f.write('{\n'+(folder/(name+'.rs')).read_text()+'\n}\n')
        f.write('std::fs::write("trace.bin", data).unwrap();\n}\n')


def method(text, name):
    start = text.index('{',text.index('fn '+name+'('))+1
    return start, text.index('\n    }',start)


def controls(original, adapted, methods):
    # Methods can call multiple K entries. Bypass all sites of the
    # selected name, including those duplicated in different methods.
    covered = set()
    for name in methods:
        i,j = method(adapted,name)
        a,b = method(original,name)
        body = adapted[i:j]
        entries = set(re.findall(r'engine_k::(te_\w+)\(',body))
        entries.update('owner_'+owner+'_'+key for owner,key in
                       re.findall(r'\b(\w+)_store\.(\w+)\(',body) if key!='create')
        assert entries,name
        covered.update(entries)
        stock = original[a:b]
        if name=='step':
            stock=stock.replace('self.task\n','self.task.as_mut().unwrap()\n')
        selection = '|'.join(f'Ok("{e}")' for e in sorted(entries))
        adapted = (adapted[:i]+'\n        if matches!(std::env::var("TE_BYPASS").as_deref(), '+
                   selection+') {\n'+stock+'\n        } else {\n'+body+'\n        }'+adapted[j:])
    return adapted, covered


def check(run, commands, staged, flags):
    scratch = staged.parent
    stock = scratch/'stock'
    events = scratch/'called'
    expected = set((folder/'native.txt').read_text().split())
    alter=runpy.run_path(str(folder/'alter.py'))
    flags=alter['library'](run,scratch,expected,flags)
    outputs = {}
    originals = {}
    try:
        expected.update(runpy.run_path(str(folder/'owners.py'))['instrument'](staged,originals))
        covered = set()
        for file, methods in [
            ('prepared.rs', ['new','base_at','allowed_with','after_hanging_space_with',
                             'before_ending_places','trim_start_at','trim_end_at',
                             'filter_break','spaced_hyphen','next_filtered_break','offer','set_filter']),
            ('prepare.rs',['step','prepare_steps']),
        ]:
            rel = Path('text/engine/src/lines')/file
            path = staged/rel
            originals[path]=path.read_bytes()
            source, entries = controls((stock/rel).read_text(),path.read_text(),methods)
            if file=='prepare.rs':
                # The style admission loop runs before prepare_steps.
                source=source.replace('charge_prepare!(1);','''
                    if matches!(std::env::var("TE_BYPASS").as_deref(),
                       Ok("owner_schedule_charge")|Ok("owner_schedule_resume")) {
                        charge!(work);
                    } else { charge_prepare!(1); }
                ''',1)
                # The unwrapped Items destructor is still the stock release path.
                # Return from the wrapper before extracting its page loan.
                pages=source[source.index('impl Iterator for TePages'):]
                releases={'owner_schedule_'+m for m in re.findall(r'schedule_store\.(\w+)\(',pages) if m!='create'}
                assert releases=={'owner_schedule_front','owner_schedule_commit'}
                entries.update(releases)
                at=source.index('let (arena,full,tail)=self.0.take_prepare_pages();')
                source=source[:at]+'''
        if matches!(std::env::var("TE_BYPASS").as_deref(),
            Ok("owner_schedule_front")|Ok("owner_schedule_commit")) { return; }
        '''+source[at:]
                i,_ = method(source,'drop')
                source=source[:i]+'''
        if std::env::var("TE_BYPASS").as_deref()==Ok("te_preparation_step") { return; }
'''+source[i:]
            path.write_text(source)
            covered.update(entries)
        assert expected==covered, expected^covered
        path=stock/'text/engine/src/lines/prepared.rs'
        originals[path]=path.read_bytes()
        for root in (stock,staged):
            add_trace(root)
            if root==staged:
                with (root/'text/engine/src/lines/prepared.rs').open('a') as f:
                    lifted=runpy.run_path(str(folder/'stage.py'))['lift']((stock/'text/engine/src/lines/prepare.rs').read_text())
                    f.write(lifted[lifted.index('#[cfg(test)]\nfn te_tab'):lifted.index('#[cfg(test)]\nasync fn te_parts')])
                    f.write((folder/'numeric.rs').read_text())
                    # Preserve the pin's method bodies under private test names.
                    stock_view=originals[stock/'text/engine/src/lines/prepared.rs'].decode()
                    f.write('\n#[cfg(test)] impl PreparedCore {\n')
                    for name in ('filter_break','next_filtered_break','spaced_hyphen'):
                        _,end=method(stock_view,name)
                        start=stock_view.index('fn '+name+'(')
                        body=stock_view[start:end+6].replace('fn '+name,'fn te_pin_'+name)
                        f.write(body.replace('self.filter_break(', 'self.te_pin_filter_break(')+'\n')
                    f.write('}\n')
                    f.write((folder/'generated.rs').read_text())
            log = run('cargo','test','--locked','--offline','-p','exact-text','--lib',
                      '--no-run','--message-format=json',cwd=root,
                      env=dict(os.environ,**(flags if root==staged else {})))
            exe, = [r['executable'] for r in (json.loads(s) for s in log.splitlines() if s.startswith('{'))
                    if r.get('executable') and r['target']['name']=='exact_text']
            if root==staged:
                output=run(exe,'te_projection_generated','--nocapture',cwd=root)
                comparisons=int(re.search(r'projections (\d+)',output)[1])
                assert comparisons>=1000000
                readers=int(re.search(r'reader cases (\d+)',output)[1])
                assert readers>=1000000
                floats=int(re.search(r'float cases (\d+)',output)[1])
                assert floats>0
            for fault in ([''] if root==stock else ['',*sorted(expected)]):
                if root==staged:
                    for e in expected:
                        (events/e).unlink(missing_ok=True)
                trace=root/'trace.bin'
                trace.unlink(missing_ok=True)
                log = run(exe,'te_prepare_trace',cwd=root,env=dict(os.environ,TE_BYPASS=fault))
                commands[-1]=commands[-1].replace('&& ',f'&& TE_BYPASS={fault} ')
                assert 'test result: ok. 1 passed' in log
                data=trace.read_bytes()
                assert data
                outputs[fault or root.name]=hashlib.sha256(data).hexdigest()
                if root==staged:
                    observed={p.name for p in events.iterdir()}
                    if fault:
                        assert fault not in observed
                        try:
                            verify({fault},observed)
                        except RuntimeError:
                            continue
                        raise AssertionError('accepted bypass '+fault)
                    verify(expected,observed)
                    if (scratch/"control_calls").exists(): shutil.rmtree(scratch/"control_calls")
                    shutil.copytree(events,scratch/"control_calls")
        assert len(set(outputs.values()))==1,outputs
        changed=alter['compare'](run,commands,exe,staged,expected,(stock/'trace.bin').read_bytes())
        return dict(reader_pairs=readers,float_cases=floats,changed_results=changed,generated_per_entry=comparisons,refused=sorted(expected),trace_sha256=outputs['stock'])
    finally:
        for path,data in originals.items():
            path.write_bytes(data)
        # Preserve the successful control witnesses for the lead's audit.
        if (scratch/'control_calls').exists():
            shutil.copytree(scratch/'control_calls',events,dirs_exist_ok=True)
