from pathlib import Path
import os,shutil
from .install import install

def prepare(work,src,run):
    overlay=work/'overlay'
    overlay.mkdir(exist_ok=True)
    for name in ('build.rs','abi.rs','undo.rs','restore.rs','paths.rs'):
        shutil.copyfile('oracle/adapter/'+name,overlay/name)
    shutil.copyfile(work/'sw.rs',overlay/'sw.rs')
    run('rustc','--crate-name','sw_abi','--crate-type=rlib','--edition=2021','-O',overlay/'abi.rs','-L',work,'-o',work/'libsw_abi.rlib')
    for name in ('build_tests.rs','lookup_tests.rs'):
        shutil.copyfile(src/name,overlay/name)
    import runpy
    here=Path.cwd()
    try:
        os.chdir('vendor/sources')
        hooks=runpy.run_path('oracle/adapter/install.py')
        source=hooks['authored']((src.parents[1]/'src/authored.rs').read_text())
    finally:
        os.chdir(here)
    (overlay/'sw_authored.rs').write_text(source.replace('use ses_bindings as k;', 'use crate::k;'))
    code=install((src/'lib.rs').read_text())
    (overlay/'lib.rs').write_text(code)
    return overlay,code

def compare(work,src,args,run,expected):
    overlay,code=prepare(work,src,run)
    for name in ('lookup.rs','pipe.rs','undo_cases.rs'):
        shutil.copyfile('oracle/'+name,overlay/name)
    # The stock probe reads the private revision field. The overlay's
    # corresponding value now lives exclusively in the K session record.
    pipe=overlay/'pipe.rs'
    probe=pipe.read_text()
    for name in ['web','restart']:
        assert probe.count(name+'.at')==1
        probe=probe.replace(name+'.at',name+'.live()')
    pipe.write_text(probe)
    cases=Path('oracle/restore_cases.rs').read_text()
    assert cases.count('exact_session::edit::restored_token_value(text, name)')==1
    (overlay/'restore_cases.rs').write_text(cases.replace('exact_session::edit::restored_token_value(text, name)','undo::restore(text,name)'))
    probes=Path('oracle/stock.rs').read_text()
    call='let typed:Answer=serde_json::from_value(value).unwrap();'
    assert probes.count(call)==1
    probes=probes.replace(call,"""
        let bytes=value.to_string();
        let mut payload=k::SwPayload::default();
        assert!(k::sw_payload(bytes.as_bytes(), &mut [0;15], &mut vec![0;bytes.len()], &mut payload).unwrap());
        assert_ne!(payload.answer,0);
        let typed=sw_answer(payload,bytes.as_bytes()).unwrap();
    """)
    (overlay/'trace.rs').write_text(code+'\n'+probes)
    run(*args,'--extern','sw_abi='+str(work/'libsw_abi.rlib'),overlay/'trace.rs','-o',work/'trace')
    got=run(work/'trace').stdout
    (work/'adapted.jsonl').write_text(got)
    (work/'stock.jsonl').write_text(expected)
    if got!=expected:
        import difflib
        raise AssertionError('\n'.join(difflib.unified_diff(expected.splitlines(),got.splitlines()))[:1800])
    from .elide import elide
    return len(got.splitlines()),elide(overlay,work,args,run,expected)
