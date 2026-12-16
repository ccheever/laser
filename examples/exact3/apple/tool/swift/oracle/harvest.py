import os,json,subprocess,shutil,gzip
from pathlib import Path
from interface import shared

def reset(tree,tool):
    for name in ('swift_hooks','swift_hooks_tests','row_raster','images','sdui'):
        src=Path('src/build',name+'.rs')
        shutil.copyfile(tree/'apple/tool'/src,tool/src)
    shutil.copyfile(tree/'apple/tool/src/lib.rs',tool/'src/lib.rs')

def harvest(tree,work,copy,tool,commands,record):
    reset(tree,tool)
    root=tool/'src/build'
    # Instrument test callers only. Leave all emitter bodies untouched.
    for name in ('swift_hooks_tests','row_raster'):
        p=root/(name+'.rs')
        src=p.read_text()
        at=src.index('#[cfg(test)]') if name=='row_raster' else 0
        p.write_text(src[:at]+src[at:].replace('.emit_host_hooks(','.trace_host(').replace('.emit(','.trace_emit('))
    p=root/'swift_hooks.rs'
    p.write_text(p.read_text()+'\n'+shared(root,True))
    trace=work/'answers.jsonl'
    trace.unlink(missing_ok=True)
    command=['cargo','test','--locked','--offline','-p','exact-apple-tool','--lib','--',
             'build::swift_hooks::tests::','build::swift_hooks::row_raster::tests::',
             'build::swift_hooks::swift_reference','--test-threads=1']
    commands.append(' '.join(command))
    with (work/'capture.log').open('w') as log:
        p=subprocess.run(command,cwd=copy,env=dict(os.environ,SWIFT_TRACE=str(trace)),stdout=log,stderr=subprocess.STDOUT)
    reset(tree,tool)
    if p.returncode:
        print((work/'capture.log').read_text()[-2800:])
        raise SystemExit(p.returncode)
    rows=sorted(set(trace.read_bytes().splitlines()))
    payload=b'\n'.join(rows)+b'\n'
    fixture=Path('oracle/hooks.jsonl.gz')
    if record: fixture.write_bytes(gzip.compress(payload,mtime=0))
    assert payload==gzip.decompress(fixture.read_bytes())
    print(len(rows),'distinct reference vectors')
    return len(rows)
if __name__=='__main__':
    work=Path(os.environ['TMPDIR'])
    harvest(Path(os.environ['RUST_TREE']),work,work/'exact3',work/'exact3/apple/tool',[],True)
