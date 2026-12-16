"""Replay the Linux-only fixture with the real dispatcher on a projected host."""
import collections, os, platform, re, subprocess
from pathlib import Path
from integrate import install, trace_calls

def operation(cargo,overlay,folder):
    fixture='hourly_with_no_linux_rows_exits_successfully_without_a_record'
    if platform.system()=='Linux':
        return dict(mode='native',case=fixture)
    assert platform.system()=='Darwin'
    results={}
    for label in ('stock','adapter'):
        dest=overlay(label)
        extra=install(dest,folder) if label=='adapter' else {}
        extra['CARGO_TARGET_DIR']=str(dest.parent/('focus-'+label+'-build'))
        source=dest/'loop/src'
        trace=dest.parent/'projection-calls.log'
        if label=='adapter':
            trace.unlink(missing_ok=True)
            trace_calls(source/'cli.rs',trace)
        # The original test stays untouched. A second integration target
        # selects the same Rust function, including every original assert.
        tests=dest/'loop/tests'
        original=(tests/'operation.rs').read_text()
        prelude,case=original.split('#[cfg(target_os = "linux")]\n')
        assert case.startswith('#[test]\nfn '+fixture+'()') and prelude.startswith('mod support;')
        (tests/'cli_linux.rs').write_text('mod support;\n'+case)
        provider=source/'hourly.rs'
        needle='let platform = Platform::host()?;'
        body=provider.read_text()
        assert body.count(needle)==1
        provider.write_text(body.replace(needle,'let platform = Platform::Linux;'))
        cmd=[*cargo,'--test','cli_linux','--','--exact',fixture,'--test-threads=1']
        p=subprocess.run(cmd,cwd=dest,env=dict(os.environ,**extra),text=True,
                         stdout=subprocess.PIPE,stderr=subprocess.STDOUT)
        (dest.parent/('linux-'+label+'.log')).write_text(p.stdout)
        assert (tests/'operation.rs').read_text()==original
        passed=re.findall(r'^test (\S+) \.\.\. ok$',p.stdout,re.M)
        if p.returncode or passed!=[fixture]:
            print(p.stdout[-3000:])
            raise RuntimeError(cmd)
        results[label]=passed
    calls=collections.Counter(trace.read_text().splitlines())
    assert {'step','empty','finish','failure'}<=set(calls),calls
    return dict(mode='projected Platform::Linux on macOS',case=fixture,
                command=' '.join(cmd),results=results,calls=dict(sorted(calls.items())))
