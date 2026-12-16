"""Omit one K entry at a time in a scratch build of the differential driver."""
import os, shutil
from pathlib import Path

def elide(overlay,work,args,run,expected):
    folder=work/'skip_trace'
    shutil.copytree(overlay,folder,dirs_exist_ok=True)
    trace=folder/'trace.rs'
    code=trace.read_text()
    binding='extern crate sw_abi as k;'
    assert code.count(binding)==1
    trace.write_text(code.replace(binding,Path('oracle/adapter/receipt_probe.rs').read_text()))
    changes=[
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

    for entry in ['receipt']+[row[1] for row in changes]:
        diffs[entry]=observe(entry,'skip_probe')

    # Repeat the reviewer's fault. This adapter calls K, discards the loan,
    # and computes its answer with the unmodified Rust build module.
    trace.write_text(trace.read_text()+'\n#[path="../build.rs"] mod stock_build;\n')
    build=folder/'build.rs'
    src=build.read_text()
    start=src.index('{',src.index('pub(super) fn key('))+1
    end=src.index('\n}',start)
    build.write_text(src[:start]+"""
    let mut bytes = [0; 96];
    let _ = k::sw_receipt(v.as_str().unwrap_or_default().as_bytes(), &mut bytes).unwrap();
    super::stock_build::key(v)
"""+src[end:])
    run(*args,'--extern','sw_abi='+str(work/'libsw_abi.rlib'),trace,'-o',work/'discard_probe')
    try:
        observe('receipt','discard_probe')
    except AssertionError as e:
        if str(e)!='receipt: adapter ignored the changed K result': raise
        diffs['receipt']['discarded_answer_detected']=True
    else:
        raise AssertionError('the receipt probe accepted the Rust fallback')
    return diffs
