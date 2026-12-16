"""Keep both stock and adapted failures, including aborted test binaries."""
from pathlib import Path
import re
from group_runner import run, oracle, evidence, failures, rust, work, target


def summarize(log):
    cases=re.findall(r'^test (\S+) \.\.\. (ok|FAILED|ignored)',log,re.M)
    return dict(passed=sum(status=='ok' for _,status in cases),
                ignored=sum(status=='ignored' for _,status in cases),
                failed=sorted(name for name,status in cases if status=='FAILED'),
                fatal=re.findall(r'^fatal runtime error: .*',log,re.M))


def suites():
    counts={}
    required=[]
    for file,prefix in [('src/gallery.rs','gallery::tests'),('tests/it/gallery.rs','gallery'),
                        ('tests/it/visual.rs','visual')]:
        s=(rust/'contract/cli'/file).read_text()
        names=re.findall(r'(?m)^\s*#\[test\]\s*fn (\w+)\(',s)
        assert names
        required.extend(prefix+'::'+name for name in names)
    required.append('llp1223_003::llp1223_multifile_why_and_verified_previews')
    for mode in ('stock','adapter'):
        args=['python3','-B',oracle/'suite.py',mode]
        full=run(3,'full_'+mode,args,exits=(0,101))
        parts=re.split(r'^ +Running unittests src/lib.rs \(.*exact[-_]agent[-_]mcp',full,maxsplit=1,flags=re.M)
        assert len(parts)==2,full[-1000:]
        group=summarize(parts[0])
        dep=summarize(parts[1])
        assert dep['passed'] and not dep['failed']
        counts[mode]=group
        evidence['rungs']['3'][-1].update(contract=group,dependent=dep,
            cargo_errors=re.findall('^error: test failed, to rerun pass .+',full,re.M))
        log=run(3,'focused_'+mode,[*args,'reuse'])
        if mode=='adapter':
            calls=re.findall(r'^placement hits (\w+) (\d+)$',log,re.M)
            assert len(calls)==sum(s.startswith('gallery::') and not s.startswith('gallery::tests::') for s in required)
            evidence['rungs']['3'][-1]['scope_calls']={name:int(count) for name,count in calls}
        got=set(re.findall(r'^test (\S+) \.\.\. ok$',log,re.M))
        assert not set(required)-got,set(required)-got
        evidence['rungs']['3'][-1].update(passed=len(got),required=len(required),
            gallery=sum(n.startswith('gallery::') for n in got),
            visual_rust_only=sum(n.startswith('visual::') for n in got))
    before=counts['stock']
    after=counts['adapter']
    extra=sorted(set(after['failed'])-set(before['failed']))
    evidence['new_failures']=extra
    if extra or sorted(after['fatal'])!=sorted(before['fatal']):
        failures.append('suite delta')
    evidence['integrated_clean']=not (before['failed'] or after['failed'] or before['fatal'] or after['fatal'])
