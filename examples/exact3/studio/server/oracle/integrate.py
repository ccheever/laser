"""Drive the package's actual Rust tests against each implementation."""
import hashlib,json,os,re,shutil,subprocess
from pathlib import Path

def install(p,data):
    if not p.exists() or p.read_bytes()!=data:
        p.write_bytes(data)

def integrated(tree,work,run):
    root=work/'copy'
    # An explicitly prepared scratch tree may already have a warm build.
    if os.environ.get('SS_WORKTREE'):
        root=Path(os.environ['SS_WORKTREE']).resolve()
        assert (root/'.ss-scratch').is_file()
    assert root.resolve()!=tree.resolve()
    if not root.is_dir():
        shutil.copytree(tree,root,symlinks=True,ignore=shutil.ignore_patterns('.git','target','node_modules'))
    os.environ['K_ABI']=str(work)
    os.environ['TMPDIR']=str(work)
    crate=root/'studio/server'
    src=crate/'src/main.rs'
    assert (crate/'Cargo.toml').read_bytes()==(tree/'studio/server/Cargo.toml').read_bytes()
    reference=(tree/'studio/server/src/main.rs').read_bytes()
    suffix=reference[reference.index(b'#[cfg(test)]\nmod tests'):]
    assert (root/'studio/tests/canvas.rs').read_bytes()==(tree/'studio/tests/canvas.rs').read_bytes()
    transport=Path('oracle/transport.rs').read_bytes()
    # Duplicate only the test module to observe its inputs and whole replies.
    # Both binaries still run the pristine module independently.
    capture=suffix.replace(b'mod tests {',b'mod capture {',1)
    anchor=b'            String::from_utf8(reply).unwrap()\n'
    assert capture.count(anchor)==1
    capture=capture.replace(anchor,Path('oracle/capture.rs').read_bytes())
    adapter=Path('oracle/adapter/main.rs').read_bytes()+b'\n'+suffix
    evidence={'test_sha256':hashlib.sha256(suffix).hexdigest()}
    cargo=['cargo','test','--offline','--locked','--release','-p','exact-studio-server']
    tests=re.findall(rb'#\[test\]\s*fn (\w+)',suffix)
    def test(binary,name,expected):
        args=[binary,'--test-threads=1']
        if name in ('reference','adapter'): args.append('tests::')
        out=subprocess.run(args,capture_output=True,text=True)
        log=out.stdout+out.stderr
        (work/(name+'.log')).write_text(log)
        passed=re.findall(r'^test (\S+) \.\.\. ok$',log,re.M)
        failures=re.findall(r'^test (\S+) \.\.\. FAILED$',log,re.M)
        print(name,len(passed),'passed',failures,flush=True)
        if out.returncode:
            print(log[-1600:],flush=True)
        result=dict(passed=len(passed),failed=failures,exit=out.returncode)
        if failures:
            result['output']=log[log.find('failures:'):][-1600:].replace(str(work),'$WORK')
        if not name.startswith('canvas'):
            assert out.returncode==0 and len(passed)==len(expected)>0
            assert all(any(row.endswith('::'+case.decode()) for row in passed) for case in expected)
        else:
            assert len(passed)+len(failures)==len(expected)>0
        return result
    # This integration test only exercises the static emitter. Build it once
    # against the unmodified manifest and source, before adding instrumentation.
    install(src,reference)
    (crate/'build.rs').unlink(missing_ok=True)
    canvas_output=run(*cargo,'--no-run','--message-format=json','--test','canvas',cwd=root)
    canvas_file=next(r['executable'] for r in map(json.loads,canvas_output.splitlines())
                     if r.get('executable') and r['target']['name']=='canvas')
    for name,data in [('reference',reference),('adapter',adapter)]:
        scope=Path('oracle/adapter/scope.rs').read_bytes()
        # Assemble a private test build without altering the original reference file.
        harness=data[:-len(suffix)]+scope+b'\n'+transport+b'\n'+capture+b'\n'+suffix
        install(src,harness)
        os.environ['SS_TRACE']=str(work/(name+'.tsv'))
        records=work/(name+'.jsonl')
        records.unlink(missing_ok=True)
        os.environ['SS_FIXTURES']=str(records)
        assert src.read_bytes().endswith(suffix) and harness.endswith(suffix)
        if name=='reference':
            (crate/'build.rs').unlink(missing_ok=True)
        else:
            install(crate/'build.rs',Path('oracle/adapter/build.rs').read_bytes())
        args=['--no-run','--message-format=json']
        args+=['--bin','exact-studio-server','--config','profile.release.package.exact-studio-server.opt-level=0']
        output=run(*cargo,*args,cwd=root)
        files={}
        for line in output.splitlines():
            obj=json.loads(line)
            if obj.get('executable') and obj['profile']['test']:
                files[obj['target']['name']]=obj['executable']
        evidence[name]=test(files['exact-studio-server'],name,tests)
        observed=run(files['exact-studio-server'],'--test-threads=1','capture::')
        assert str(len(tests))+' passed' in observed
        direct=run(files['exact-studio-server'],'transport::local_board','--exact')
        assert '1 passed' in direct
        if name=='reference':
            canvas=re.findall(rb'#\[test\]\s*fn (\w+)',(root/'studio/tests/canvas.rs').read_bytes())
            evidence['canvas']=test(canvas_file,'canvas',canvas)
            if not shutil.which('bun') and evidence['canvas']['failed']:
                compat=work/'node-brotli'
                compat.mkdir(exist_ok=True)
                wrapper=compat/'bun'
                script=compat/'brotli.mjs'
                script.write_text('#!/usr/bin/env node\n'+Path('oracle/brotli.mjs').read_text())
                script.chmod(0o755)
                if not wrapper.is_symlink(): wrapper.symlink_to(script.name)
                path=os.environ['PATH']
                os.environ['PATH']=str(compat)+os.pathsep+path
                try:
                    evidence['canvas_node_brotli']=test(canvas_file,'canvas_node_brotli',canvas)
                finally: os.environ['PATH']=path
                assert not evidence['canvas_node_brotli']['failed']
    assert src.read_bytes()==harness
    raw=(work/'reference.jsonl').read_bytes()
    assert raw and raw==(work/'adapter.jsonl').read_bytes(), 'compare normalized HTTP transcripts'
    evidence['fixture_replies']=dict(rows=len(raw.splitlines()),sha256=hashlib.sha256(raw).hexdigest())
    trace=(work/'reference.tsv').read_bytes()
    assert trace and trace==(work/'adapter.tsv').read_bytes(), 'compare the two transport traces in $WORK'
    evidence['transport']=dict(rows=len(trace.splitlines()),sha256=hashlib.sha256(trace).hexdigest())
    evidence['dependents']=run('cargo','tree','-i','exact-studio-server','--offline','--locked',cwd=root).count('\n')-1
    return evidence
