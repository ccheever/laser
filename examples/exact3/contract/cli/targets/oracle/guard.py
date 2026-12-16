#!/usr/bin/env python3
"""The Cargo wrapper refuses unaudited adapter source before invoking rustc.

For each installed function with a K entry, build both an original-body
overlay and an overlay calling that symbol before the same Rust body.
The same admission check runs before Cargo, even for a cached build.
"""
import hashlib
import json
import os
from pathlib import Path
import re
import subprocess
import sys

here = Path(__file__).resolve().parent
seal = here/'entries.json'
backend = here.parents[1]/'oracle/adapter/compiler.py'
paths = ('module_targets.rs', 'sources/preflight.rs', 'preflight.rs', 'lib.rs')


def digest(data):
    return hashlib.sha256(data.encode()).hexdigest()


def functions(text):
    # All patched functions are free functions or impl methods. Use
    # their own indentation, including methods with multiline signatures.
    for match in re.finditer(r'^( {0,4})(?:pub(?:\(.*?\))? )?fn (\w+)\b', text, re.M):
        start = text.index('{', match.end())+1
        end = re.compile('\n'+match[1]+'}$',re.M).search(text,start).start()
        yield match[2], start, end


def entries(files):
    for path, data in files.items():
        seen=set()
        for name,start,end in functions(data):
            for entry in re.findall(r'cli_k::(cli_\w+)',data[start:end]):
                key=(name,entry)
                if key not in seen:
                    seen.add(key)
                    yield path,name,entry,start,end
        assert set(re.findall(r'cli_k::(cli_\w+)',data))=={entry for _,entry in seen}, (path,set(re.findall(r"cli_k::(cli_\w+)",data))-{entry for _,entry in seen})


def read(root):
    return {path:(root/path).read_text() for path in paths}


def manifest(files):
    return dict(files={p:digest(t) for p,t in files.items()},
                link=digest((here/'adapter/link.rs').read_text()),
                entries={f'{p} {name} {symbol}':digest(files[p][start:end])
                         for p,name,symbol,start,end in entries(files)})


def verify(root):
    if manifest(read(root))!=json.loads(seal.read_text()):
        sys.exit('unreviewed Contract targets adapter')


def controls(work,original):
    root=work/'tree/contract/cli/src'
    verify(root)
    files=read(root)
    old=read(original)
    abi=(work/'abi/targets.rs').read_text()
    dest=work/'bypass'
    (dest/'sources').mkdir(exist_ok=True,parents=True)
    for path,data in files.items():
        (dest/path).write_text(data)
    invocations=[]
    for path,name,symbol,start,end in entries(files):
        # A fresh binding call is enough for the "call and ignore"
        # control. Its arguments need not consume any of Rust's inputs.
        params=re.search(r'pub fn '+symbol+r'\((.*?)\) ->',abi)[1]
        args=', '.join({'&[u8]':'&[]','&mut [u8]':'&mut []','bool':'false','u32':'0','u64':'0'}[a.split(': ')[1]]
                       for a in params.split(', '))
        ignored=f'\n    let _ = cli_k::{symbol}({args});'
        raw=old[path]
        body,=[raw[i:j] for n,i,j in functions(raw) if n==name]
        for kind,prefix in [('skip',''),('discard',ignored)]:
            (dest/path).write_text(files[path][:start]+prefix+body+files[path][end:])
            attempt=subprocess.run([sys.executable,__file__,'rustc','--crate-name','contract','--emit=metadata','lib.rs'],
                                   cwd=dest,capture_output=True,text=True,
                                   env=dict(os.environ,CLI_TARGETS_SRC=str(dest),CLI_WORK=str(work)))
            assert attempt.returncode and attempt.stderr.strip()=='unreviewed Contract targets adapter', (name,attempt)
            invocations.append((path,name,symbol,kind))
        (dest/path).write_text(files[path])
    verify(dest)
    return dict(entries=len(invocations)//2,refused=len(invocations),controls=invocations)


if __name__=='__main__':
    args=sys.argv[1:]
    if '--crate-name' in args and args[args.index('--crate-name')+1]=='contract':
        verify(Path(os.environ['CLI_TARGETS_SRC']))
    os.execv(backend,[str(backend),*args])
