"""Observe function entry in a separate copy of the emitted C.

The release archive, package tests and dependency tests are left alone.
The extra run checks that each background body executes through the
adapter and that it emits the reference vectors including panic reasons.
"""
from pathlib import Path
import os, re, shlex, subprocess

def trace(tmp,tree,src,run,cargo,vectors):
    path=tmp/'trace'
    path.mkdir(exist_ok=True)
    actual=(tmp/'abi/background.c').read_text()
    functions=set(re.findall(r'(?m)^(?:pub )?fn (bg_\w+)\(',src))
    pattern=r'(?m)^(?:static )?uint32_t laser_(bg_\w+)\([^\n]*\) \{'
    entries=set(re.findall(r'@export_abi\npub fn (bg_\w+)\(',src))
    def enter(match):
        fn=match[1]
        body=match[0]+'\n    fprintf(stderr, "ENTER '+fn+'\\n");'
        if fn in entries:
            body+='\n    if (getenv("BG_SKIP") && !strcmp(getenv("BG_SKIP"), "'+fn+'")) { *out_ret=0; return 0; }'
        return body
    instrumented,n=re.subn(pattern,enter,actual)
    assert n==len(functions),(n,len(functions))
    (path/'trace.c').write_text('#include <stdio.h>\n#include <stdlib.h>\n#include <string.h>\n'+instrumented)
    run('trace-cc',shlex.split(os.environ.get('CC','cc'))+
        ['-O0','-std=c11','-ffp-contract=off','-Iabi','-c','trace/trace.c','-o','trace/trace.o'])
    (path/'libbg.a').unlink(missing_ok=True)
    run('trace-ar',shlex.split(os.environ.get('AR','ar'))+['rcs','trace/libbg.a','trace/trace.o'])
    # Older Cargo caches know only the original archive as a build input.
    # Invalidate that dependency as well as changing the search path.
    os.utime(tmp/'libbg.a')
    os.environ['BACKGROUND_ABI']=str(path)
    reproduced=run('trace',cargo,cwd=tree)
    (tmp/'adapter.jsonl').write_text(reproduced)
    assert reproduced==vectors, 'Adapter outputs differ from Rust, see adapter.jsonl'
    hits=set(re.findall(r'(?m)^ENTER (bg_\w+)$',(tmp/'trace.log').read_text()))
    assert hits==functions, sorted(functions-hits)
    refused=[]
    for fn in sorted(entries):
        cmd='../debug/examples/bg_vectors'
        proc=subprocess.run([cmd],cwd=tmp,text=True,capture_output=True,
            env=dict(os.environ,BG_SKIP=fn),timeout=60)
        assert 'ENTER '+fn+'\n' in proc.stderr,fn
        assert proc.returncode or proc.stdout!=vectors,'accepted skipped '+fn
        (path/(fn+'.log')).write_text(proc.stderr+proc.stdout)
        refused.append(fn)
    return sorted(hits),refused
