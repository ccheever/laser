"""Observe entries to K bodies in a separate adapter replay.

Only scratch copies of the C backend output get entry counters. Keep the
ordinary integration run and compare its result independently.
"""
from pathlib import Path
import os, re, subprocess, shlex


def observe(work, stock):
    src = (work/'adapter/adapter.c').read_text()
    names = set(re.findall(r'fn (ca_\w+)\(', (work/'ca.lsrk').read_text()))
    found = set()
    def insert(match):
        name = match[1]
        if name not in names:
            return match[0]
        found.add(name)
        return match[0]+('''\n    static atomic_flag traced = ATOMIC_FLAG_INIT;
    if (!atomic_flag_test_and_set(&traced)) fprintf(stderr, "K-ENTRY %s\\n");''' % name)
    text = re.sub(r'(?m)^(?:static )?uint32_t laser_(ca_\w+)\([^\n]*\) \{', insert, src)
    assert found == names, names-found
    (work/'trace.c').write_text('#include <stdio.h>\n#include <stdatomic.h>\n'+text)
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
    finally:
        linker.write_text(original)
    return dict(total=len(names),entered=len(seen),unreached=sorted(names-seen))
