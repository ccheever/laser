"""Omit one K entry at a time in a scratch build of the differential driver."""
import os, shutil

def elide(overlay,work,args,run,expected):
    folder=work/'skip_trace'
    shutil.copytree(overlay,folder,dirs_exist_ok=True)
    changes=[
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
            observed=run(work/'skip_probe').stdout
        finally:
            del os.environ['SW_SKIP']
        rows=observed.splitlines()
        want=expected.splitlines()
        assert len(rows)==len(want),entry
        mismatches=[i for i,(a,b) in enumerate(zip(rows,want),1) if a!=b]
        assert mismatches,entry
        diffs[entry]=mismatches
    return diffs
