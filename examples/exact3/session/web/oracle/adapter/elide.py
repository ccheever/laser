"""Omit one K entry at a time in a scratch build of the differential driver."""
import os, shutil

def elide(overlay,work,args,run,expected):
    folder=work/'skip_trace'
    shutil.copytree(overlay,folder,dirs_exist_ok=True)
    changes=[
        ('build.rs','receipt','k::sw_receipt(v.as_str().unwrap_or_default().as_bytes(), &mut buf).unwrap()','return Ok("0".repeat(64))'),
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
    for _,entry,_,_ in changes:
        os.environ['SW_SKIP']=entry
        try:
            probe=run(work/'skip_probe',fail=False)
        finally:
            del os.environ['SW_SKIP']
        rows=probe.stdout.splitlines()
        want=expected.splitlines()
        if probe.returncode:
            assert entry=='launched' and 'The inputs for the launch publication changed' in probe.stderr, (entry,probe.stderr[-600:])
            assert 'assertion `left == right` failed' in probe.stderr
        else:
            assert len(rows)==len(want),entry
        mismatches=[i for i,(a,b) in enumerate(zip(rows,want),1) if a!=b]
        assert mismatches,entry
        diffs[entry]=dict(differing_rows=mismatches,exit=probe.returncode)
    return diffs
