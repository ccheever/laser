"""Replay the original Cargo tests in a disposable overlay. Keep hard-coded external paths outside the run."""
from collections import Counter
from pathlib import Path
import json, os, re, shutil, tempfile
from workspace import tree, target, work, workspace, crate, config
from adapter.integrate import install

def command_cases(run):
    binary=target/"debug/exact-session-ios"
    with tempfile.TemporaryDirectory(dir=work) as tmp:
        root=Path(tmp)
        paths=[]
        def call(*args):
            p=run(binary,*args,fail=False)
            assert p.returncode in (0,1)
            paths.append((p.returncode,p.stdout,p.stderr))
        call()
        call("lease",root)
        call("leases")
        call("leases",root,"extra")
        call("leases",root/"missing")
        call("leases",root)
        (root/"a").mkdir()
        (root/"b").mkdir()
        (root/"file").touch()
        call("leases",root)
        first=root/"a/lease.json"
        first.write_bytes(b'{"pid":123,"device":null,"holder":"x","expires":50}')
        call("leases",root)
        second=root/"b/lease.json"
        second.write_bytes(b'{"p":[0.1,1e-5,2,3,4],"long":"'+b'A'*200+b'"}')
        call("leases",root)
        for data in [b'',b'[1,]',b'{"x":\n}',b'"\xff"',b'1e999']:
            first.write_bytes(data)
            call("leases",root)
        return paths

def test_files():
    for p in (tree/"apple/tool/tests/canvas").rglob("*.rs"):
        rel=p.relative_to(tree)
        assert (workspace/rel).read_bytes()==p.read_bytes(),rel
        yield str(rel)
    for name in ('session/ios','cli'):
        for p in (tree/name).rglob('*.rs'):
            rel=p.relative_to(tree)
            if 'tests' in rel.parts or p.name.endswith('_tests.rs') or '_tests/' in str(rel):
                assert (workspace/rel).read_bytes()==p.read_bytes(),rel
                yield str(rel)

def trace():
    log=work/'calls.tsv'
    log.write_text('')
    os.environ.update(IOS_TRACE=str(log),IOS_LIB=str(work),IOS_ABI=str(work/'trace.rs'))
    body=(work/'connected.rs').read_text()
    def hit(m):
        return m[0]+'''
    {
        let mut file=std::fs::OpenOptions::new().create(true).append(true).open(env!("IOS_TRACE")).unwrap();
        std::io::Write::write_all(&mut file,format!("{}\\t'''+m[1]+'''\\n",std::thread::current().name().unwrap_or("-")).as_bytes()).unwrap();
    }'''
    # Count completed ABI calls only, after the generated trap check.
    pattern=r'^pub fn (ios_\w+)\([^\n]+ -> Result<[^\n]+ \{\n(?:    [^\n]*\n)*?    LaserError::from_status\(st\)\?;'
    text,n=re.subn(pattern,hit,body,flags=re.M)
    assert n==body.count('pub fn ios_')>0
    (work/'trace.rs').write_text(text)
    return log

def failures(text):
    # Cargo can append thousands of bytes of warnings after the assertions.
    # Keep each complete failure block, falling back to the build tail.
    blocks=re.findall(r"(?ms)^failures:\n\n---- .*?^test result: FAILED\.[^\n]*",text)
    message="\n\n".join(blocks) if blocks else text[-4000:]
    message=message.replace(str(work),"$WORK").replace(str(target),"$CARGO_TARGET_DIR")
    tmp=os.environ.get("TMPDIR","").rstrip("/")
    return message.replace(tmp+"/","$TMPDIR/") if tmp else message

def cargo_tests(run,report,pkg,log):
    log.write_text('')
    targets=[]
    flags=[]
    if pkg=="exact-session-ios":
        flags=["--skip","unpresentable_app_source_plan_is_refused_before_build"]
    else:
        targets=["--lib","--bin","exact"]
        for test in ("hosts","arguments","output","render","fix","panic"):
            targets.extend(["--test",test])
    p=run("cargo","test",*config,"-p",pkg,*targets,"--no-fail-fast","--","--test-threads=1",*flags,cwd=workspace,fail=False)
    text=p.stdout+p.stderr
    (work/(pkg+'.log')).write_text(text)
    totals=re.findall(r'test result: .*?(\d+) passed; (\d+) failed; (\d+) ignored',text)
    shutil.copyfile(log, work/(pkg+"-calls.tsv"))
    calls=[line.rsplit('\t',1) for line in log.read_text().splitlines()]
    result=dict(zip(['passed','failed','ignored'],map(sum,zip(*[map(int,t) for t in totals]))))
    result.update(exit=p.returncode,trace=dict(sorted(Counter(fn for name,fn in calls).items())),
                  threads=sorted(set(name for name,fn in calls)))
    result["by_test"]={name:dict(sorted(Counter(fn for thread,fn in calls if name==thread).items()))
                       for name in result["threads"]}
    if p.returncode or not totals:
        result['failure']=failures(text)
    report[pkg]=result
    print(pkg,result,flush=True)
    return p.returncode==0 and bool(totals)

def integrated(run,report):
    from combined import audit
    audit(run,report,work,os.environ["LASER"])
    binary=['cargo','build',*config,'-p','exact-session-ios','--bin','exact-session-ios']
    run(*binary,cwd=workspace)
    expected=command_cases(run)
    shutil.rmtree(crate/'examples/ios_vectors',ignore_errors=True)
    from stock import navigation
    stock=navigation(run,report)
    install(tree,crate)
    # The original uses Scratch::new with absolute /tmp. Leave the test
    # untouched. Run its two refusals separately with a private scratch root.
    src=(tree/'session/ios/src/resident_tests.rs').read_text()
    test=src[src.index('#[test]'):src.index('\n#[test]',src.index('#[test]')+1)]
    test=test.replace('unpresentable_app_source_plan_is_refused_before_build','ios_private_refusals')
    test=test.replace('caltrain::Scratch::new()', 'std::env::temp_dir().join(format!("ios-refusal-{}",std::process::id()))')
    test=test.replace('scratch.0.join','scratch.join')
    test=test.rstrip()[:-1]+'fs::remove_dir_all(scratch).unwrap();\n}\n'
    with (crate/'src/lib.rs').open('a') as f: f.write('\n'+test)
    report['unchanged_test_files']=len(list(test_files()))
    log=trace()
    run(*binary,cwd=workspace)
    observed=command_cases(run)
    assert observed==expected,[(a,b) for a,b in zip(expected,observed) if a!=b]
    report['lease_commands']=len(expected)
    report['lease_trace']=dict(Counter(row.split('\t')[-1] for row in log.read_text().splitlines()))
    assert report["lease_trace"].get("ios_main",0)>=len(expected)
    assert report["lease_trace"].get("ios_lease_json",0)>0
    ok=cargo_tests(run,report,'exact-session-ios',log)
    cli=cargo_tests(run,report,'exact-cli',log)
    if (target/"debug/exact").exists() and report['exact-cli'].get('passed',0):
        log.write_text('')
        probe=json.loads(run("python3","-B","oracle/cli.py").stdout)
        probe["trace"]=dict(Counter(row.split('\t')[-1] for row in log.read_text().splitlines()))
        report["cli_probe"]=probe
        if probe['refused'] and probe['trace'].get('ios_setup',0)>0:
            probe.pop('stderr')
            probe.pop('stdout')
        else: cli=False
    if not (ok and cli and stock): raise RuntimeError("Cargo test failure, see rung3")
