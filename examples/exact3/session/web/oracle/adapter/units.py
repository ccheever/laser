"""Build the original test modules and the board dependent against the overlay."""
import json, os, re, shutil
from pathlib import Path

def units(tree,work,run,output):
    dirs=set()
    libs={}
    for line in output.splitlines():
        row=json.loads(line)
        if row['reason']!='compiler-artifact':continue
        for path in row['filenames']:
            file=Path(path)
            if file.suffix not in ('.rlib','.dylib','.so'):continue
            dirs.add(file.parent)
            if row['profile']['opt_level']=='3':
                libs[row['target']['name']]=path
    args=['rustc','--edition=2021','-C','opt-level=0']
    for p in sorted(dirs):args+=['-L','dependency='+str(p)]
    args+=['-L','dependency='+str(work)]
    src=work/'overlay'
    # The test modules' relative include paths resolve in the original tree.
    support=work/'tests'
    if not support.exists(): support.symlink_to(tree/'session/web/tests',target_is_directory=True)
    os.environ['CARGO_MANIFEST_DIR']=str(tree/'session/web')
    os.environ['CARGO']=shutil.which('cargo')
    os.environ['CARGO_TARGET_TMPDIR']=str(work/'tmp')
    libs['sw_abi']=str(work/'libsw_abi.rlib')
    def compile_file(name,source,dest,extern,testing):
        call=args+['--crate-name',name,'--test' if testing else '--crate-type=rlib',source,'-o',work/dest]
        for key in extern.split():
            call+=['--extern',key+'='+libs[key]]
        run(*call)
    base='sw_abi contract_lower contract contract_syntax exact_session exact_diag exact_session_host exact_static_web serde_json'
    compile_file('exact_session_web',src/'lib.rs','libexact_session_web.rlib',base,False)
    libs['exact_session_web']=str(work/'libexact_session_web.rlib')
    compile_file('web_units',src/'lib.rs','web_units',base+' exact_session_host_engine exact_session_host_conformance tempfile',True)
    compile_file('conformance',tree/'session/web/tests/conformance.rs','web_conformance',base+' exact_session_web exact_session_host_engine exact_session_host_conformance tempfile',True)
    compile_file('cli',tree/'session/web/tests/cli.rs','web_cli',base+' exact_session_web exact_session_host_engine exact_session_host_conformance tempfile',True)
    os.environ['CARGO_MANIFEST_DIR']=str(tree/'studio')
    compile_file('exact_studio',tree/'studio/src/lib.rs','board','exact_session_host exact_engine_api exact_studio_api exact_session exact_session_host_engine exact_session_web contract',True)
    tests={}
    for suite in ['web_units','web_conformance','web_cli','board']:
        names=run(work/suite,'--list').stdout
        tests[suite]=[x[:-6] for x in names.splitlines() if x.endswith(': test')]
    assert all(tests.values()),tests
    filters=['build::tests::','lookup_tests::','inspection_development_bytes_and_printed_positions','mounted_frame_work_is_bounded_and_refuses_excess_reads']
    result=run(work/'web_units','--test-threads=1',*filters)
    print(result.stdout)
    selected={name for name in tests['web_units'] if any(f in name for f in filters)}
    assert all(any(f in name for name in selected) for f in filters)
    passed=re.findall(r'test (\S+) \.\.\. ok',result.stdout)
    assert set(passed)==selected
    # Elide one build and one lookup call in a second scratch overlay.
    skip=work/'elided'
    shutil.copytree(src,skip,dirs_exist_ok=True)
    for file,anchor,replacement in [
        ('build.rs','project(r, 1, &key, input, reopened)','return'),
        ('lib.rs','let mut op = k::sw_lookup(0, 0, root.is_some()).unwrap();','return Err("elided".into()); let mut op=0u32;')]:
        path=skip/file
        original=path.read_text()
        assert original.count(anchor)==1
        path.write_text(original.replace(anchor,replacement))
    os.environ['CARGO_MANIFEST_DIR']=str(tree/'session/web')
    compile_file('web_skip',skip/'lib.rs','web_skip',base+' exact_session_host_engine exact_session_host_conformance tempfile',True)
    refused=run(work/'web_skip','--test-threads=1','build::tests::seeded_wrong_input','lookup_tests::',fail=False)
    failures=re.findall(r'test (\S+) \.\.\. FAILED',refused.stdout)
    assert refused.returncode!=0 and set(failures)=={n for n in passed if 'seeded_wrong_input' in n or 'lookup_tests::' in n},refused.stdout
    return {'elision_failures':len(failures),'elided':failures,'compiled':{k:len(v) for k,v in tests.items()},'passed':passed,
            'full_suite':False,'reason':'hardcoded /tmp paths and browser TCP listeners'}
