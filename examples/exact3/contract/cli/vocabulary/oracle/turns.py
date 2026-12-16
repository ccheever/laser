"""Build against the lead's current sources and replay producer completions."""
import hashlib, json, os, shutil
from pathlib import Path

NONE=2**32-1

def stage(root, work):
    target=work/'turn'
    target.mkdir(exist_ok=True)
    shared={}
    for name in ('shared.lsrk','shared/diagnostics.lsrk','shared/compile_call.lsrk'):
        src=root.parent/name
        dest=target/src.name
        shutil.copyfile(src,dest)
        assert src.read_bytes()==dest.read_bytes()
        shared[name]=hashlib.sha256(dest.read_bytes()).hexdigest()
    shutil.copyfile(root/'compile.lsrk',target/'compile.lsrk')
    shutil.copyfile(root/'oracle/turns.rs',target/'turns.rs')
    return shared

def replay(vectors):
    src=[]
    def case(flags,h,e,w,answer):
        path,source,warned,mapped,syntax=flags
        index=len(src)
        body=[f'pub fn test_cli_turn_{index}() -> bool:', 'facets fuel']
        for name,data in [('h',h),('e',e),('w',w)]:
            body.append(f'var {name}: FixedArray[u32,{max(1,len(data))}]=fixed_new()')
            body.extend(f'{name}[{i}]={word}' for i,word in enumerate(data))
        cap=len(answer) if answer else 40
        body.append(f'var result: FixedArray[u32,{cap}]=fixed_new()')
        def call(n):
            return (f'cli_v_compile_turn(path: {path}, source: {source}, warned: {warned}, mapped: {mapped}, '
                    f'history: h.as_slice().take({len(h)}), errors: e.as_slice().take({len(e)}), '
                    f'warnings: w.as_slice().take({len(w)}), syntax: {syntax}, edit dst: result.as_mut_slice().take_mut({n}))')
        if answer:
            body.append(f'if {call(cap-1)}!=-1: return false')
            body.append(f'if {call(cap)}!={cap}: return false')
            body.extend(f'if result[{i}]!={word}: return false' for i,word in enumerate(answer))
            body.append('return true')
        else:
            body.append(f'return {call(cap)}==-2')
        src.append('\n\t'.join(body)+'\n')
    for line in vectors.splitlines():
        flags,*data=line.split('|')
        case(flags.split(),*map(json.loads,data))
    ok=[1,2,3,4,NONE,5]
    path=[0,NONE,'false','false','false']
    text=[NONE,0,'false','false','false']
    for h,e,w in [([10],[],[]),([10,0],[],[]),([],ok,[]),([],[],ok+[1]),
                  ([11,0,1],[],[]),([10,NONE,1],[],[]),([10,0,1,11,NONE,1],[],[]),
                  ([10,0,1,11,0,0,11,0,0],[],[]),([10,0,1],ok[:-1],[]),([10,0,1],[],ok)]:
        case(path,h,e,w,None)
    for i in (0,1,2,3,5):
        bad=ok.copy()
        bad[i]=NONE
        case(path,[10,0,1],bad,[],None)
        case(path,[10,0,1,11,0,0],[],bad+[0],None)
    case([NONE,NONE,'false','false','false'],[],[],[],None)
    case([0,1,'true','false','false'],[],[],[],None)
    case([NONE,1,'true','false','false'],[],[],[],None)
    case([0,1,'false','true','false'],[11,1,NONE],[],[],None)
    case(text,[12,NONE,0],[],[],None)
    case([0,0,'false','false','true'],[],[],[],None)
    # Equal ranks are stable, syntax failure drops the entire suffix.
    flags=[0,NONE,'true','false','false']
    rows=ok+[2]+[11,12,13,14,15,16,1]+[21,22,23,24,25,26,1]
    expected=[1,0,0,1,1,NONE,NONE,1,3]+ok+rows[7:13]+rows[14:20]+ok
    case(flags,[10,1,NONE,11,NONE,NONE],ok,rows,expected)
    case(flags[:-1]+['true'],[10,1,NONE,11,NONE,NONE],ok,rows,expected[:8]+[0]+ok)
    case(text,[12,NONE,NONE],ok+ok,[],[1,0,0,0,0,NONE,NONE,1,0]+ok)
    return '\n'.join(src)

def check(root, work, run, report):
    report['compiler_seams']=stage(root,work)
    laser=os.environ['LASER']
    run(1,laser,'build','turn/compile.lsrk','--release','--lean','--static-lib','turn/libturn.a','--emit-abi','turn/abi')
    run(1,laser,'build','turn/compile.lsrk','--release','--lean','--target=wasm32','--wasm-export','laser_cli_v_compile_turn','-o','turn/call.wasm')
    run(2,'rustc','--edition=2021','-O','turn/turns.rs','-L','turn','-lstatic=turn','-o','turn/reference')
    report['generated_turns']=int(run(2,'./turn/reference').strip())
    assert report['generated_turns']>=1000000
    data=run(2,'./turn/reference','emit')
    (work/'turn/wasm.txt').write_text(data)
    report['wasm_turns']=int(run(2,'node',root/'oracle/turns.js','turn/call.wasm','turn/wasm.txt'))
    assert report['wasm_turns']==len(data.splitlines())==96
    for filename in sorted((root/'repro').glob('*.lsrk')):
        shutil.copyfile(filename,work/'turn'/filename.name)
        run(2,laser,'test','turn/'+filename.name)
    tests=replay(data)
    src=(root/'compile.lsrk').read_text()
    d=work/'turn'
    (d/'cases.txt').write_text(tests)
    (d/'replay.lsrk').write_text(src+'\n'+tests)
    run(2,laser,'test','turn/replay.lsrk')
    for old,new in [('if not cli_compile_resume(', 'if false and not cli_compile_resume('),
                    ('id: src[at+1]', 'id: src[at+2]'),
                    ('if not cli_diagnostic_push(edit rows:, batch:, row:): return -1','if false and not cli_diagnostic_push(edit rows:, batch:, row:): return -1'),
                    ('if not cli_compile_warnings(', 'if false and not cli_compile_warnings(')]:
        assert old in src
        (d/'fault.lsrk').write_text(src.replace(old,new)+'\n'+tests)
        run(2,laser,'test','turn/fault.lsrk',mutant=True)

def mutate(work,run):
    directory=work/'turn'
    clone=directory/'mutation'
    clone.mkdir(exist_ok=True)
    for name in ('compile.lsrk','compile_call.lsrk','diagnostics.lsrk','shared.lsrk','cases.txt'):
        shutil.copyfile(directory/name,clone/name)
    (work/'mutations').mkdir(exist_ok=True)
    cmd='if [ -n "${LANE_ROOT:-}" ]; then . "$LANE_ROOT/lane-env.sh"; fi; cat compile.lsrk cases.txt > check_turn.lsrk && "$LASER" test check_turn.lsrk'
    run(2,'kmutate',clone/'compile.lsrk','--root',clone,'--max','1','--out',work/'mutations/compile.tsv','--run',cmd)
