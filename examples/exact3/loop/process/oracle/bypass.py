"""Negative controls are injected into generated bindings in scratch only."""
from pathlib import Path
import os, re

def inject(src):
    labels=[]
    for name in ['process_k','fixture_k','digest_k']:
        path=src/(name+'.rs')
        def guard(match):
            fn=match.group(1)
            if fn=='lo_process_step':
                entries={'step_lease':'operation==4','step_config':'operation==5',
                         'step_watch':'operation==2 && input.len()==32',
                         'step_run':'operation==2 && input.len()==16','step_reap':'operation==3'}
            else:
                entries={fn.removeprefix('lo_process_'):'true'}
            body=match.group(0)
            for label,cond in entries.items():
                labels.append(label)
                body+='\n    if '+cond+' && std::env::var("LO_SKIP_ENTRY").as_deref()==Ok("'+label+'") {'
                body+=' eprintln!("SKIPPED '+label+'"); return Ok(Default::default()); }'
            return body
        pattern=r'^pub fn (lo_process_\w+|base_sha256)\(.*\) -> Result<.*> \{'
        path.write_text(re.sub(pattern,guard,path.read_text(),flags=re.M))
    # K's Output row replaced by a fixed success row in the adapter's one
    # converter: the witness for failed and budget-stopped commands must fail.
    process=src/'process.rs'
    body=process.read_text()
    head='pub(crate) fn lo_output_row(w:&[u64],log:String) -> Output {\n'
    assert body.count(head)==1
    body=body.replace(head,head+'    let fixed=[1u64,0,0,0,0,0];\n'
        '    let w:&[u64]=if std::env::var("LO_SKIP_ENTRY").as_deref()==Ok("output_row") {eprintln!("SKIPPED output_row"); &fixed} else {w};\n')
    process.write_text(body)
    labels.append('output_row')
    assert labels and len(labels)==len(set(labels))
    return labels

def witness(src):
    with (src/'process.rs').open('a') as f:
        entry=Path('oracle/entry_checks.rs').read_text()
        original=(Path(os.environ['RUST_TREE'])/'loop/src/process.rs').read_text()
        micros,=[line.strip() for line in original.splitlines() if 'let micros = ' in line]
        entry=entry.replace('// PINNED_MICROS',micros)
        if (src/'process_k.rs').is_file():
            entry=entry.replace('// USAGE','assert_eq!(lo_usage(2,999,1,2),measured);')
            entry=entry.replace('// REGISTERED','assert!(guard.1.iter().all(Option::is_some));')
            entry=entry.replace('// ABI probes', '''
    if enabled("usage_overflow") {
        let checked=std::panic::catch_unwind(||std::hint::black_box(18446744073709u64)*1000000+551616);
        let adapter=std::panic::catch_unwind(||lo_usage(18446744073709,551616,0,0));
        assert_eq!(checked.ok(),adapter.ok());
        assert_eq!(k::ffi::lo_process_usage_overflow(18446744073709,551616,0,0).unwrap(),1);
    }
    if enabled("pid") {
        assert_eq!(k::ffi::lo_process_pid(b"+42").unwrap(), "+42".parse::<i32>().unwrap() as u32);
    }
    if enabled("read_holder") {
        let mut fields=[0;4];
        assert!(k::ffi::lo_process_read_holder(b"[7,9]",&mut fields,&mut [0;8]).unwrap());
        assert_eq!(fields[..2],[7,9]);
    }''')
        f.write('\n'+entry)
