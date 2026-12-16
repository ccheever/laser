"""Omit one K entry at a time in a scratch build of the differential driver."""
import os, re, shutil
from pathlib import Path

def elide(overlay,work,args,run,expected):
    folder=work/'skip_trace'
    shutil.copytree(overlay,folder,dirs_exist_ok=True)
    trace=folder/'trace.rs'
    code=trace.read_text()
    binding='extern crate sw_abi as k;'
    assert code.count(binding)==1
    trace.write_text(code.replace(binding,Path('oracle/adapter/receipt_probe.rs').read_text()))
    # Run the actual stream path on the small stock text pairs, one
    # borrowed byte at a time. Every other probe keeps the normal limit.
    build=folder/'build.rs'
    original=build.read_text()
    assert original.count('1 << 20')==1
    begin=original[original.index('k::sw_change_begin('):].split('.unwrap()',1)[0]+'.unwrap()'
    build.write_text(original.replace('1 << 20',
        'if matches!(std::env::var("SW_SKIP").as_deref(),Ok("window_begin"|"window_feed"|"tiny")) { 1 } else { 1 << 20 }'))
    changes=[
        ('build.rs','window_begin',begin,'0u32'),
        ('build.rs','window_feed','k::sw_change_feed(&mut state, a, b, &mut span).unwrap()','0u32'),
        ('paths.rs','overlay_text','r[1]','r[0]'),
        ('trace.rs','typed_answer','payload.applied.value','0u64'),
        ('trace.rs','session_revision','self.session.applied','0u64'),
        ('restore_cases.rs','restored_value','undo::restore(text,name)','None'),
        ('build.rs','changed','k::sw_changed(before.as_bytes(), after.as_bytes(), &mut span).unwrap()','0u32'),
        ('build.rs','launched','project(&mut r, 0, &key, None, false)','()'),
        ('build.rs','edited','project(r, 1, &key, input, reopened)','()'),
        ('build.rs','reused','project(r, 2, "", None, false)','()'),
        ('build.rs','relaunched','project(r, 3, key, None, false)','()'),
        ('trace.rs','capture','k::sw_capture(self.fields[13],self.fields[14]).unwrap()','0u32'),
        ('trace.rs','journal','k::sw_journal(typing,answer.result.is_err(),disposition as u32).unwrap()','disposition as u32'),
        ('undo.rs','undo_reason','k::sw_undo_reason(op, file.as_bytes(), &mut bytes).unwrap()','0i64'),
        ('build.rs','build_name','k::sw_name(step[0], &mut name).unwrap()','0i64'),
    ]
    for file,entry,call,empty in changes:
        path=folder/file
        src=path.read_text()
        assert src.count(call)==1,entry
        path.write_text(src.replace(call,
            f'(if std::env::var("SW_SKIP").as_deref()==Ok("{entry}") {{ {empty} }} else {{ {call} }})'))
    run(*args,'--extern','sw_abi='+str(work/'libsw_abi.rlib'),folder/'trace.rs','-o',work/'skip_probe')
    diffs={}
    def observe(entry, binary):
        original=os.environ.get('SW_SKIP')

        os.environ['SW_SKIP']=entry
        try:
            probe=run(work/binary,fail=False)
        finally:
            if original is None: del os.environ['SW_SKIP']
            else: os.environ['SW_SKIP']=original
        rows=probe.stdout.splitlines()
        want=expected.splitlines()
        if entry=='overlay_text':
            assert probe.returncode and 'app.contract changed during preparation' in probe.stderr,probe.stderr[-600:]
            assert rows[:-1]==want[:len(rows)-1] and rows[-1].startswith('["invalid_plan",')
            assert want[len(rows)].startswith('["inverse",')
        elif probe.returncode:
            assert entry=='launched' and 'The inputs for the launch publication changed' in probe.stderr, (entry,probe.stderr[-600:])
            assert 'assertion `left == right` failed' in probe.stderr
        else:
            assert len(rows)==len(want),entry
        mismatches=[i for i,(a,b) in enumerate(zip(rows,want),1) if a!=b]
        assert mismatches, f"{entry}: adapter ignored the changed K result"
        if entry=='receipt':
            receipts=[i for i,row in enumerate(want,1) if row.startswith('["adapter_key",')]
            assert receipts and set(receipts).issubset(mismatches), 'K receipt success or refusal ignored'
        return dict(differing_rows=mismatches,exit=probe.returncode)

    assert run(work/'skip_probe').stdout==expected
    tiny_env=os.environ.get('SW_SKIP')
    try:
        os.environ['SW_SKIP']='tiny'
        assert run(work/'skip_probe').stdout==expected
    finally:
        if tiny_env is None: del os.environ['SW_SKIP']
        else: os.environ['SW_SKIP']=tiny_env
    for entry in ['receipt']+[row[1] for row in changes]:
        diffs[entry]=observe(entry,'skip_probe')

    # Compile the stock replacements once, then select each entry
    # independently. Discover the entry list from the adapter itself.
    trace.write_text(trace.read_text()+'\n#[path="../build.rs"] mod stock_build;\n')
    stock=(Path(os.environ['RUST_TREE'])/'session/web/src/lib.rs').read_text()
    relaunch=stock[stock.index('self.build.previous_key = Some'):].split('self.opened = false;',1)[0]
    relaunch=relaunch.replace('self.build.', 'r.').replace('self.launch_key.clone()', 'key.to_owned()')
    replacements={
        'key': ('receipt','let _=k::sw_receipt(v.as_str().unwrap_or_default().as_bytes(),&mut [0;96]); return super::stock_build::key(v);'),
        'changed': ('changed','let _=changed_with_limit(file,before,after,1 << 20); return BuildInput::changed(file,before,after);'),
        'launched': ('launched','return super::stock_build::launched(target,key);'),
        'edited': ('edited','return super::stock_build::edited(r,key,input,reopened);'),
        'reused': ('reused','return super::stock_build::reused(r);'),
        'relaunched': ('relaunched',relaunch+'return;'),
    }
    entries=re.findall(r'^pub\(super\) fn (\w+)\(',original,re.M)
    assert set(entries)==set(replacements)
    src=build.read_text()
    for name in entries:
        entry,body=replacements[name]
        start=src.index('{',src.index('pub(super) fn '+name+'('))+1
        guard=f'std::env::var("SW_SKIP").as_deref()==Ok("{entry}")'
        if name=='changed':
            guard+=' || matches!(std::env::var("SW_SKIP").as_deref(),Ok("window_begin"|"window_feed"))'
        src=src[:start]+'\n    if '+guard+' { '+body+' }\n'+src[start:]
    build.write_text(src)
    run(*args,'--extern','sw_abi='+str(work/'libsw_abi.rlib'),trace,'-o',work/'discard_probe')
    for entry in [replacements[n][0] for n in entries]+['window_begin','window_feed']:
        try:
            observe(entry,'discard_probe')
        except AssertionError as e:
            if str(e)!=f'{entry}: adapter ignored the changed K result': raise
            diffs[entry]['discarded_answer_detected']=True
        else:
            raise AssertionError(f'{entry}: accepted Rust fallback')
    return diffs
