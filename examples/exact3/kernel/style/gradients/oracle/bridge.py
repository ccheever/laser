"""Smallest shared callback replay used by both the check and kmutate."""
import json,os,subprocess,sys
from pathlib import Path
import run,linked
from focus import focus

def cases():
    fixture=(run.here/'session.lsrk').read_text()
    template,guards=fixture.split('@export_abi',1)
    fixture='fn ks_gt_session(meta: u32,s,t: Slice[u8]) -> bool:\n'
    for n in (2,3,4):
        fixture+=f'\tif s.len=={96*n}: return ks_gt_session_{n}(meta:,s:,t:)\n'
    # Record arrays have no zero-length form. The empty explicit ramp
    # also runs as an actual empty slice in the Rust differential.
    fixture+="""
	if s.len!=0 or t.len!=8: return false
	var missing: FixedArray[KsRampStop,1]=fixed_new()
	var dst: FixedArray[u64,1]=fixed_new()
	let code=ks_grad_route(explicit: meta&65535,stops: missing.as_slice())
	return code==t.read_u32_le(0) and ks_grad_linear(code:,stops: missing.as_slice(),edit dst: dst.as_mut_slice())==0

"""
    for n in (2,3,4):
        fixture+=template.replace('ks_gt_session(',f'ks_gt_session_{n}(').replace('KsRampStop,4',f'KsRampStop,{n}')
    fixture+='@export_abi'+guards
    replay=(run.here/'replay.lsrk').read_text()
    fixture+="""
fn ks_gt_record(mode,meta: u32,s,t,trace: Slice[u8]) -> bool:
	return mode==11 and ks_gt_session(meta:,s:,t:)

"""
    fixture+=replay[replay.index('fn ks_replay_gradients('):].split('@export_abi')[0]
    records=[bytes.fromhex(line.split()[1]) for line in (run.here/'vectors.txt').read_text().splitlines() if line.split()[1].startswith('0b')]
    assert records
    for i in range(0,len(records),24):
        word=''.join('\\x%02x'%c for c in b''.join(records[i:i+24]))
        fixture+=f'\n@export_abi\nfn test_ks_session_{i}() -> bool:\n\tfacets fuel\n\treturn ks_replay_gradients(b"{word}")\n'
    return fixture

def program(name):
    fixture=cases() if name=='session' else (run.here/(name+'.lsrk')).read_text()
    main=(run.here.parent/(name+'.lsrk')).read_text()
    body=linked.link(fixture)
    return focus(body,main,fixture)+'\n'+fixture

if __name__=='__main__':
    name,mode=sys.argv[1:]
    root=Path(os.environ['KMUTATE_ROOT'])
    src=root/(name+'_focused.lsrk')
    src.write_text(program(name))
    laser=os.environ['LASER']
    if mode=='fast':
        wasm=src.with_suffix('.wasm')
        subprocess.run([laser,'build',src,'--dev','--target=wasm32','-o',wasm,'--json'],check=True,stdout=subprocess.DEVNULL)
        os.execvp('node',['node','oracle/wasm.mjs',str(wasm)])
    import test_report
    result=json.loads(subprocess.check_output([laser,'test',src,'--json']))
    test_report.complete(result,[src])
