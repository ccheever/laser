"""Preserve stock failure output. Keep short paths for Darwin Unix sockets."""
from collections import Counter
import hashlib
import json
import os
from pathlib import Path
import platform
import re
import subprocess
from adapter.browser import browser
from adapter.tools import configure
from counts import totals
from workspace import tree

TESTS = ['session/src/close_tests.rs'] + [
    'session/tests/'+name+'.rs' for name in ('origin_plain','notebook','origin_module',
                                            'origin_session','served_session')]


def guard(dest):
    os.environ.pop('RUST_TEST_THREADS',None)
    os.environ.update(EXACT_SESSION_TEST_PREBUILT='1')
    os.environ.pop('EXACT_VERIFY_TEST_BINARY',None)
    if not os.environ.get('LANE_ROOT'):
        return False
    if platform.system()!='Darwin':
        raise RuntimeError('A lane-local filesystem runner is needed for /tmp fixtures')
    lane = Path(os.environ['LANE_ROOT']).resolve()
    runner = dest/'runner'
    runner.write_text('''#!/usr/bin/env bash
prior_target="$CARGO_TARGET_DIR"
source "$LANE_ROOT/lane-env.sh"
export CARGO_TARGET_DIR="$prior_target"
exec sandbox-exec -f "$LAUNCH_SB" "$@"
''')
    runner.chmod(0o755)
    profile = dest/'session.sb'
    profile.write_text(f'''(version 1)
(allow default)
(deny file-write*)
(allow file-write* (subpath "{lane}") (literal "/dev/null"))
(deny network-outbound (remote ip))
(deny network-bind (local ip))
''')
    arch = subprocess.check_output(['rustc','-vV'],text=True).split('host: ')[1].split()[0]
    os.environ['CARGO_TARGET_'+arch.upper().replace('-','_')+'_RUNNER']=str(runner)
    os.environ['LAUNCH_SB']=str(profile)
    return True


def hashes():
    return {rel:hashlib.sha256((tree/rel).read_bytes()).hexdigest() for rel in TESTS}


def integration(run,clean,dest,report):
    guarded = guard(dest)
    # copytree preserves pin mtimes. Previous supplemental binaries have the
    # same source paths but a different fixture root. Invalidate those first.
    support=tree/'session/tests/support/mod.rs'
    pin=Path(os.environ['RUST_TREE'])/'session/tests/support/mod.rs'
    assert support.read_bytes()==pin.read_bytes()
    support.touch()
    report['support_sha256']=hashlib.sha256(support.read_bytes()).hexdigest()
    report.update(tests=hashes(),browser=browser(tree),tools=configure(dest),guarded=guarded)
    def invoke(key,action,*args):
        cmd=['cargo',action,'--offline','--locked',*args]
        print(' '.join(cmd),flush=True)
        p = run(*cmd,cwd=tree,allow=True)
        result = dict(exit=p.returncode)
        if action=='test':
            try:
                result.update(totals(p.stdout))
            except AssertionError:
                result['count_error']='unmatched child summaries'
            result['assigned_passes']=sorted(re.findall(r'^test (\S+) \.\.\. ok$',p.stdout,re.M))
            names=set()
            for path in TESTS:
                names.update(re.findall(r'^fn (\w+)\(', (tree/path).read_text(),re.M))
            result['assigned_passes']=[n for n in result['assigned_passes'] if n.split('::')[-1] in names]
        if p.returncode:
            result['output']=clean(p.stdout+p.stderr)
        report[key]=result
        print(key, {k:result[k] for k in ['passed','failed','ignored','exit'] if k in result},flush=True)
        return result

    invoke('cli','build','-p','exact-cli','--bins')
    for name in ('exact-session','exact-session-host-engine'):
        invoke(name,'test','--no-fail-fast','-p',name,'--','--test-threads=1')
    if guarded:
        original=support.read_text()
        anchor='PathBuf::from(format!("/tmp/exs-'
        assert original.count(anchor)==1
        support.write_text(original.replace(anchor,'std::env::temp_dir().join(format!("exs-'))
        try:
            args=[part for path in TESTS[1:] for part in ('--test',Path(path).stem)]
            invoke('lane_fixture','test','--no-fail-fast','-p','exact-session',*args,'--','--test-threads=1')
        finally:
            support.write_text(original)
    assert hashes()==report['tests'] and support.read_bytes()==pin.read_bytes()
    report['assignment']=assignment(report)
    return all(not v['exit'] and (k=='cli' or v.get('passed',0)>0)
               for k,v in report.items() if isinstance(v,dict) and 'exit' in v)


def compare(stock,adapted):
    assert stock['tests']==adapted['tests']
    assert stock['support_sha256']==adapted['support_sha256']
    ok=stock['cli']['exit']==adapted['cli']['exit']==0
    for key in ('exact-session','exact-session-host-engine','lane_fixture'):
        if key not in stock: continue
        a=Counter(stock[key].get('cases_failed',[]))
        b=Counter(adapted[key].get('cases_failed',[]))
        adapted[key]['only_with_k']=sorted((b-a).elements())
        adapted[key]['only_in_stock']=sorted((a-b).elements())
        for entry in (stock[key],adapted[key]):
            if entry.get('passed',0)==0 or 'count_error' in entry:
                ok=False
            if entry['exit'] != (101 if entry.get('failed') else 0):
                ok=False
            if 'could not compile' in entry.get('output',''):
                ok=False
        if any(stock[key].get(k)!=adapted[key].get(k) for k in
               ('passed','failed','ignored','nested','assigned_passes')) or a!=b:
            ok=False
    for result in (stock,adapted):
        if any(row.get('missing') for file in result['assignment'].values()
               for row in file.values() if isinstance(row,dict)):
            ok=False
    return ok


def assignment(report):
    """Count full cases only. Keep the killed child separate from its parents."""
    result={}
    for path in TESTS:
        text=(tree/path).read_text()
        names=re.findall(r'^#\[test\]\nfn (\w+)\(',text,re.M)
        skipped=re.findall(r'^#\[test\]\n#\[ignore[^\n]*\]\nfn (\w+)\(',text,re.M)
        assert names and len(names)+len(skipped)==text.count('#[test]')
        prefix='close_tests::' if path==TESTS[0] else ''
        expected={prefix+n for n in names}
        result[path]={'cases':len(names),'ignored':skipped}
        for key in ['exact-session','lane_fixture']:
            if key not in report or (prefix and key=='lane_fixture'):
                continue
            v=report[key]
            passed=expected.intersection(v.get('assigned_passes',[]))
            failed=expected.intersection(v.get('cases_failed',[]))
            result[path][key]=dict(passed=len(passed),failed=sorted(failed),
                                   missing=sorted(expected-passed-failed))
    return result
