"""Observe entries to K bodies in a separate adapter replay.

Only scratch copies of the C backend output get entry counters. Keep the
ordinary integration run and compare its result independently.
"""
from pathlib import Path
import os, re, subprocess, shlex


# Count key comparisons only in the separate traced run. The scale
# driver is single-threaded and invokes frame then locality at each size.
counter = r"""
#include <stdio.h>
#include <stdlib.h>
#include <stdatomic.h>
static _Thread_local unsigned long long ca_probes;
static void report_probes(void) {
    fprintf(stderr, "KEY-COMPARISONS %llu\n", ca_probes);
    ca_probes = 0;
}
static void begin_probes(void) {
    if (!getenv("CA_SCALE_TRACE")) return;
    static _Thread_local int started;
    if (started) report_probes();
    else if (atexit(report_probes)) abort();
    started = 1;
}
"""

def observe(work, stock, scale):
    src = (work/'adapter/adapter.c').read_text()
    names = set(re.findall(r'fn (ca_\w+)\(', (work/'ca.lsrk').read_text()))
    found = set()
    def insert(match):
        name = match[1]
        if name not in names:
            return match[0]
        found.add(name)
        probe = ''
        if name=='ca_run': probe=' begin_probes();'
        if name in ('ca_before','ca_same'): probe=' ++ca_probes;'
        return match[0]+probe+('''\n    static atomic_flag traced = ATOMIC_FLAG_INIT;
    if (!atomic_flag_test_and_set(&traced)) fprintf(stderr, "K-ENTRY %s\\n");''' % name)
    text = re.sub(r'(?m)^(?:static )?uint32_t laser_(ca_\w+)\([^\n]*\) \{', insert, src)
    assert found == names, names-found
    (work/'trace.c').write_text(counter+text)
    cc = shlex.split(os.environ.get('CC', 'cc'))
    subprocess.run([*cc,'-std=c11','-O0','-ffp-contract=off','-Iadapter','-c','trace.c','-o','trace.o'],cwd=work,check=True)
    subprocess.run([os.environ.get('AR','ar'),'rcs','libca_trace.a','trace.o'],cwd=work,check=True)
    build = work/'integration'
    linker = build/'contract/analyze/build.rs'
    original = linker.read_text()
    seen=set()
    try:
        linker.write_text(original.replace('static=ca_adapter','static=ca_trace'))
        for args in [['test','-p','contract-analyze','-p','contract-lower'],['run','-p','ca-oracle']]:
            result=subprocess.run(['cargo',*args,'--offline','--locked'],cwd=build,capture_output=True,text=True)
            (work/('trace-'+args[0]+'.log')).write_text(result.stderr+result.stdout)
            result.check_returncode()
            if args[0]=='run': assert result.stdout==stock
            seen.update(re.findall('K-ENTRY (ca_\\w+)',result.stderr))
        result=subprocess.run(['cargo','run','--offline','--locked','-p','ca-oracle','--','--scale'],
                              cwd=build,env=dict(os.environ,CA_SCALE_TRACE='1'),capture_output=True,text=True)
        (work/'trace-scale.log').write_text(result.stderr+result.stdout)
        result.check_returncode()
        assert result.stdout==scale
        counts=list(map(int,re.findall(r'KEY-COMPARISONS (\d+)',result.stderr)))
        sizes=[int(line.split()[0]) for line in scale.splitlines()]
        assert len(counts)==2*len(sizes)
        probes=[]
        for n,frame,locality in zip(sizes,counts[::2],counts[1::2]):
            # At most two comparisons per binary search step for each
            # allowed key. Locality compares the two sorted sets in order.
            assert 0<frame<=2*n*n.bit_length() and 0<locality<=2*n, (n,frame,locality)
            probes.append(dict(slots=n,frame=frame,locality=locality))
    finally:
        linker.write_text(original)
    return dict(total=len(names),entered=len(seen),unreached=sorted(names-seen),key_comparisons=probes)

def skip_check(work,stock):
    """Exercise every operation with an early return in the shared adapter.

    Restore the uninstrumented source even if a comparison unexpectedly passes.
    """
    import json
    tree=work/'integration'
    path=tree/'contract/analyze/src/lib.rs'
    original=path.read_text()
    header='fn run(op: u32, doc: &Doc) -> Vec<u8> {'
    assert original.count(header)==1
    mutant=original.replace(header,header+'''
    if std::env::var("CA_BYPASS").ok().and_then(|v|v.parse::<u32>().ok()) == Some(op) {
        eprintln!("SKIPPED K {op}");
        return vec![]
    }
''')
    refused=[]
    try:
        path.write_text(mutant)
        log=subprocess.check_output(['cargo','build','--locked','--offline','--message-format=json','-p','ca-oracle'],cwd=tree,text=True)
        binary,=[m['executable'] for m in map(json.loads,log.splitlines()) if m.get('executable') and m['target']['name']=='ca-oracle']
        for op in [None]+sorted({int(line.split(':',1)[0]) for line in stock.splitlines()}):
            result=subprocess.run([binary],cwd=tree,env=dict(os.environ,CA_BYPASS=str(op)),text=True,capture_output=True)
            if op is None:
                result.check_returncode()
                assert result.stdout==stock
                continue
            assert f'SKIPPED K {op}\n' in result.stderr,op
            assert result.returncode or result.stdout!=stock,op
            refused.append(op)
    finally:
        path.write_text(original)
    return refused
