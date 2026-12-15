"""Check the native owner methods outside the application adapter."""
import shutil
from pathlib import Path


def replay(native,run):
    src=native/'owners.rs'
    shutil.copyfile('oracle/owners.rs',src)
    binary=native/'owners'
    run('rustc','--edition=2021',src,'-L',native,'-l','static=writes','-l','static=spans','-o',binary)
    run(binary)


def fault(laser,spans,writes,run):
    native=Path('owner_check')
    native.mkdir(exist_ok=True)
    for body,name,owner in [(spans,'spans','ColSpans'),(writes,'writes','ColWrites')]:
        path=native/(name+'.lsrk')
        path.write_text(body)
        run(laser,'build',path,'--owner',owner,'--release','--lean','--emit-abi',native,
            '--static-lib',native/('lib'+name+'.a'))
    replay(native,run)


def wasm(s,laser,run,spans,writes,literal):
    """Keep the arena lifetime inside each exported replay call."""
    traces={'span':[], 'write':[]}
    for line in Path('oracle/vectors.txt').read_text().splitlines():
        name,raw=line.split()
        if name in traces:
            traces[name].append(bytes.fromhex(raw))
    result={}
    for name,source in [('span',spans),('write',writes)]:
        rows=traces[name]
        trace=b''.join(bytes([len(row)])+row for row in rows)
        tests=Path('oracle/'+name+'s.lsrk').read_text()
        tests=tests.replace('TRACE',literal(trace)).replace('COUNT',str(len(rows)))
        tests=tests.replace('pub fn test_col_','@export_abi\npub fn test_col_')
        module=s/(name+'_arena.lsrk')
        module.write_text(source+tests)
        output=module.with_suffix('.wasm')
        run(laser,'build',module,'--target=wasm32','--release','--lean','-o',output)
        count=int(run('node','oracle/wasm.js',output.name))
        assert count==tests.count('pub fn test_col_') and rows
        result[name]=dict(wasm_tests=count,repeated_vectors=len(rows))
    return result
