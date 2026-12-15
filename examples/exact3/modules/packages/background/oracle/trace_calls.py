"""Observe function entry in a separate copy of the emitted C.

The release archive, package tests and dependency tests are left alone.
The extra run checks that each background body executes through the
adapter and that it emits the reference vectors including panic reasons.
"""
from pathlib import Path
import os, re, shlex

def trace(tmp,tree,src,run,cargo,vectors):
    path=tmp/'trace'
    path.mkdir(exist_ok=True)
    actual=(tmp/'abi/background.c').read_text()
    functions=set(re.findall(r'(?m)^(?:pub )?fn (bg_\w+)\(',src))
    pattern=r'(?m)^(?:static )?uint32_t laser_(bg_\w+)\([^\n]*\) \{'
    def enter(match):
        return match.group(0)+'\n    fprintf(stderr, "ENTER '+match[1]+'\\n");'
    instrumented,n=re.subn(pattern,enter,actual)
    assert n==len(functions),(n,len(functions))
    (path/'trace.c').write_text('#include <stdio.h>\n'+instrumented)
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
    return sorted(hits)
