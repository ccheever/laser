import json,sys,subprocess,os
from itertools import accumulate
from pathlib import Path
import check

def replay(name):
    if name in ('output','staged','copy_tree'):
        return '\n'+Path('oracle',name+'_guards.lsrk').read_text()
    rows=[]
    for i,case in enumerate(map(json.loads,Path('oracle',name+'.jsonl').read_text().splitlines())):
        lines=[f'\npub fn test_{name}_{i}() -> bool:', '\tfacets fuel']
        def emit(s):
            lines.append('\t'+s)
        def flat(parts):
            emit(f'var ends: FixedArray[u32,{max(1,len(parts))}]=fixed_new()')
            for j,end in enumerate(accumulate(map(len,parts))):
                emit(f'ends[{j}]={end}')
            return 'names: '+check.lit(b''.join(parts))+f', ends: ends.as_slice().take({len(parts)})'
        if name=='metadata':
            raw,names,tag,out=case
            args=flat([s.encode() for s in names])
            emit(f'var d: FixedArray[u8,{len(out)}]=fixed_new()')
            emit(f'let result=at_prebuilt_metadata(raw: {check.lit(raw.encode())},workspace: b"/w",{args},edit d: d.as_mut_slice())')
            emit(f'return result=={(tag<<32)+len(out)} and d.as_slice().eq_at(0,{check.lit(out)})')
        elif name=='diagnostic':
            raw,out=(s.encode() for s in case)
            emit(f'var d: FixedArray[u8,{len(out)}]=fixed_new()')
            emit(f'if at_prebuilt_commit_error(s: {check.lit(raw)},edit dst: d.as_mut_slice().take_mut({len(out)-1}))!=-{len(out)}: return false')
            emit(f'let n=at_prebuilt_commit_error(s: {check.lit(raw)},edit dst: d.as_mut_slice())')
            emit(f'return n=={len(out)} and d.as_slice().eq_at(0,{check.lit(out)})')
        elif name=='holder':
            raw,tag,pid,out=case
            emit('var pid: FixedArray[u32,1]=fixed_new()')
            emit('pid[0]=37')
            emit(f'var d: FixedArray[u8,{max(1,len(out))}]=fixed_new()')
            emit(f'let n=at_prebuilt_decode_holder(raw: {check.lit(raw)},edit d: d.as_mut_slice(),edit pid: pid.as_mut_slice())')
            emit(f'return n=={(tag<<32)+len(out)} and pid[0]=={37 if tag else pid} and d.as_slice().eq_at(0,{check.lit(out)})')
        elif name=='environment':
            keys,want=case
            args=flat(list(map(bytes,keys)))
            emit(f'var d: FixedArray[u32,{len(keys)+2}]=fixed_new()')
            emit(f'let n=at_prebuilt_environment({args},edit order: d.as_mut_slice())')
            emit(f'return n=={len(want)}'+''.join(f' and d[{j}]=={v}' for j,v in enumerate(want)))
        else:
            raise ValueError(name)
        rows.extend(lines)
    guard=Path('oracle',name+'_guards.lsrk')
    if guard.exists(): rows.append('\n'+guard.read_text())
    return '\n'.join(rows)+'\n'

def fast(name,full):
    w=check.w
    tests=replay(name)
    src=check.join()+tests.replace('\npub fn test_', '\n@export_abi\npub fn test_')
    (w/'vector.lsrk').write_text(src)
    check.run(check.laser,'build','vector.lsrk','--release','--lean','--target=wasm32','--wasm-ld-arg=-zstack-size=2097152','-o','vector.wasm')
    check.run('node',Path('oracle/wasm.js').resolve(),'vector.wasm',str(tests.count('\npub fn test_')),timeout=25)
    if full:
        (w/'vector.lsrk').write_text(check.join()+tests)
        data=json.loads(check.run(check.laser,'test','vector.lsrk','--json','--pilot-fuel','200000000','--native-timeout-ms','3600000'))
        assert data['ok'] and data['passed']==tests.count('\npub fn test_') and data['entries'][0]['status']=='complete'

if __name__=='__main__':
    fast(sys.argv[1],len(sys.argv)>2)
