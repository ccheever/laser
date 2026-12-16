"""Drive the actual retained instance contract on each Rust key pair."""
from pathlib import Path
import shutil
import os
from test_report import OPTIONS, validate
from contracts import stage

def provider(run,work,rows):
    root=Path(__file__).resolve().parents[1]
    folder=work/'instance'
    stage(folder)
    shutil.copy(root/'directory.lsrk',folder)
    source=(root/'oracle/instance_keys.lsrk').read_text()
    count=0
    def key(n,bits):
        return 'b"'+''.join('\\x%02x'%i for i in bits.to_bytes(4,'little')[:n])+'"'
    for row in rows.splitlines():
        p=list(map(int,row.split()))
        if p[3]!=1 or p[11]!=1 or p[:3]!=p[8:11]: continue
        count+=1
        args=f'a: {p[4]},b: {p[5]},x: {key(*p[6:8])},c: {p[12]},d: {p[13]},y: {key(*p[14:16])},expected: {p[16]}'
        source+=f'\npub fn test_rc_storage_key_{count}() -> bool:\n\treturn rc_storage_instance({args})\n'
    entry='instance_keys.lsrk'
    (folder/entry).write_text(source)
    laser=os.environ['LASER']
    assert count==36
    assert validate(run(laser,'test',entry,*OPTIONS,cwd=folder),entry)==count
    run(laser,'build',entry,'--release','--lean','--target=wasm32','-o','tests.wasm',cwd=folder)
    assert int(run('node',root.parent/'oracle/schedule/wasm.js',cwd=folder))==count
    return count
