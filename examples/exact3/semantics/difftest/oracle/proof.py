"""Consume Contract's own checked-document writer and request driver.

The snapshots are private test packets from the owner's checked.tsv.
Only the owner constructs a live checked program. No local mirror of
the packet, span or writer is used here.
"""
from test_report import checked
from pathlib import Path
import base64
import hashlib
import json
import os
import shutil
import subprocess as sp
import tempfile
import zlib

def literal(raw):
    return 'b"'+''.join('\\x%02x'%i for i in raw)+'"'

def tests(rows):
    for i, row in enumerate(rows):
        label,a,b=row.split('\t')
        document,expected=(zlib.decompress(base64.b64decode(raw)) for raw in (a,b))
        mode=int(label[-1])
        op=['cli_emit_checked','cli_emit_checked','cli_lean_components',
            'cli_shared_expressions','cli_emit_checked'][mode]
        name='name: b"app", ' if mode!=3 else ''
        n=len(expected)
        yield f"""pub fn test_dt_checked_{i}() -> u32:
	var dst: FixedArray[u8,{max(8192,n+1)}]=fixed_new()
	var fault: FixedArray[u32,1]=fixed_new()
	let p={literal(document)}
"""
        if mode==4:
            status=int.from_bytes(expected[:8],'little',signed=True)
            at=int.from_bytes(expected[8:12],'little')
            message=expected[12:]
            yield f"""	let code=cli_emit_checked(p:, name: b"app", edit dst: dst.as_mut_slice(), edit fault: fault.as_mut_slice())
	if code!={status} or fault[0]!={at}: return 1
	if cli_proof_diagnostic(code:, detail: b"", edit dst: dst.as_mut_slice())!={len(message)}: return 2
	if not dst.as_slice().eq_at(0,{literal(message)}): return 3
	return 0
"""
        else:
            assert n>0
            call=f'{op}(p:, {name}edit dst: dst.as_mut_slice().take_mut(SIZE), edit fault: fault.as_mut_slice())'
            yield f"""	if {call.replace('SIZE',str(n-1))}!=-1: return 1
	if {call.replace('SIZE',str(n))}!={n}: return 2
	if dst[{n}]!=0 or not dst.as_slice().eq_at(0,{literal(expected)}): return 3
	return 0
"""
    yield """pub fn test_dt_proof_steps() -> u32:
	var state: FixedArray[u64,101]=fixed_new()
	let ops=b"\\x15\\x17\\x1c\\x1d\\x1c\\x1e\\x1f\\x20\\x21\\x22\\x23"
	var done: u32=0
	for i in 0..<ops.len:
		done=cli_proof_advance(mode: 4, completed: done, failed: false, edit state: state.as_mut_slice())
		if done!=as_u32(ops[i]) or state[0]!=as_u64(i): return i+1
	if cli_proof_advance(mode: 4, completed: done, failed: false, edit state: state.as_mut_slice())!=0: return 12
	return 0

pub fn test_dt_proof_stop() -> u32:
	var state: FixedArray[u64,101]=fixed_new()
	if cli_proof_advance(mode: 8, completed: 0, failed: false, edit state: state.as_mut_slice())!=32: return 1
	if cli_proof_advance(mode: 8, completed: 33, failed: false, edit state: state.as_mut_slice())!=0xffffffff: return 2
	if cli_proof_advance(mode: 8, completed: 32, failed: true, edit state: state.as_mut_slice())!=0: return 3
	if state[0]!=1 or state[5]!=1: return 4
	return 0
"""

def probe(run,work):
    root=Path('vendor/contract/cli')
    proof=root/'proof'
    work.mkdir()
    assert (proof/'sources.txt').read_bytes()==Path('../../contract/cli/proof/sources.txt').read_bytes()
    for path in (Path('vendor/base/text.lsrk'), root/'shared.lsrk',root/'paths/root.lsrk',proof/'store.lsrk'):
        shutil.copyfile(path,work/path.name)
    for name in ('lean_emitter.lsrk','lean_list.lsrk'):
        shutil.copyfile(root/'shared'/name,work/name)
    source='''from "text.lsrk" import base_validate, base_scalar, base_compare
from "root.lsrk" import cli_parent
from "shared.lsrk" import CliSpan
from "store.lsrk" import CliProofSite, cli_proof_load, cli_proof_locate
from "lean_emitter.lsrk" import CliLeanEmitter, cli_lean_begin
from "lean_list.lsrk" import CliLeanList, cli_list_begin, cli_list_request, cli_list_supply
'''
    for name in (proof/'sources.txt').read_text().splitlines():
        source+=(proof/name).read_text()+'\n'
    rows=Path('oracle/checked.tsv').read_text().splitlines()
    assert len(rows)==5
    upstream=set(Path('../../contract/cli/proof/oracle/checked.tsv').read_text().splitlines())
    assert set(rows)<=upstream
    entry=work/'proof.lsrk'
    entry.write_text(source+'\n'.join(tests(rows)))
    wasm=work/'proof.wasm'
    laser=os.environ['LASER']
    obj=json.loads(run(laser,'build',entry,'--release','--lean','--target=wasm32','-o',wasm,'--json'))
    assert obj['ok'] and obj['verification_mode']=='lean4'
    count=int(run('node','oracle/wasm.js',wasm))
    report=json.loads(run(laser,'test',entry,'--pilot-fuel','200000000','--json'))
    checked(report,entry)
    assert report['ok'] and report['passed']==count==7 and len(report['arms'])==3
    return dict(vectors=[r.split('\t')[0] for r in rows],sha256=hashlib.sha256(entry.read_bytes()).hexdigest(),
                approved=obj['lean_approved'],residual=obj['lean_total']-obj['lean_approved'],
                tests=count,wasm=count,arms=report['arms'])

if __name__=='__main__':
    with tempfile.TemporaryDirectory(dir=os.environ['CARGO_TARGET_DIR']) as tmp:
        print(probe(lambda *args:sp.check_output(args),Path(tmp)/'proof'))
