"""Replay the pinned Plan edits and compare the entire serialized image."""
import os,sys,json,shutil,tempfile,subprocess,re
from pathlib import Path

def cases(observations):
    def lit(data):
        return 'b"'+''.join('\\x%02x'%x for x in data)+'"'
    out=[]
    for i,row in enumerate(observations.splitlines()):
        before,action,arg,text,after=json.loads(row)
        call=f'cli_reach_edit(data: data,mode: 0,entry: b"",action: {action},arg: {arg},text: {lit(text.encode())},edit scratch: scratch.as_mut_slice(),edit dst: dst.as_mut_slice()'
        out.append(f'''pub fn test_cli_publish_plan_edit_{i}() -> bool:
	let data={lit(before)}
	var scratch: FixedArray[u32,1024]=fixed_new()
	var dst: FixedArray[u8,{len(after)}]=fixed_new()
	if {call}.take_mut({len(after)-1}))!= -1: return false
	if dst[0]!=0: return false
	if {call})!={len(after)}: return false
	return dst.as_slice().eq_at(0,{lit(after)})
''')
        if i==0:
            seed=lit(before)
    assert len(out)==4
    out.append(f'const CLI_EDIT_SEED: Slice[u8]={seed}\n')
    return '\n'.join(out)

def stage(root,dest):
    shared=Path(os.environ.get('PUBLISH_PLAN',root.parent/'vendor/plan/shared'))
    for name in ('records.lsrk','plan.lsrk','tables.lsrk'):
        shutil.copyfile(shared/name,dest/name)
    shutil.copyfile(root/'plan_edit.lsrk',dest/'plan_edit.lsrk')
    code=(root/'plan_edit.lsrk').read_text()+'\n'+(root/'oracle/edit_cases.lsrk').read_text()
    (dest/'edit_fast.lsrk').write_text(code)
    (dest/'edit_replay.lsrk').write_text(code+'\n'+(root/'oracle/edit_limits.lsrk').read_text())

def build(root,tree,work,run,results):
    example=tree/'contract/cli/examples/publish_edit.rs'
    shutil.copyfile(root/'oracle/edit_vectors.rs',example)
    try:
        rows=run(2,'plan_vectors',['cargo','run','--offline','--locked','-q','-p','contract','--example','publish_edit'],tree)
        observed=cases('\n'.join(row for row in rows.splitlines() if row.startswith('[[')))
        assert observed==(root/'oracle/edit_cases.lsrk').read_text()
    finally:
        example.unlink(missing_ok=True)
    stage(root,work)
    laser=os.environ['LASER']
    run(1,'edit_native',[laser,'build','plan_edit.lsrk','--release','--lean','--symbol-prefix','cli_pub_edit_','--emit-abi','edit_abi','--static-lib','libedit.a'])
    run(2,'edit_replay',[laser,'test','edit_replay.lsrk'])
    names=re.findall(r'^pub fn (test_cli_publish_\w+)\(',(work/'edit_replay.lsrk').read_text(),re.M)
    assert results['rungs']['2'][-1]['passed']==len(names)>0
    exports=[arg for name in names for arg in ['--wasm-export','laser_'+name]]
    run(1,'edit_wasm',[laser,'build','edit_replay.lsrk','--release','--lean','--target=wasm32',*exports,'-o','edit.wasm'])
    output=run(2,'edit_node',['node',root/'oracle/wasm.js','edit.wasm'])
    assert int(output.split()[-1])==len(names)
    results['rungs']['2'][-1]['passed']=len(names)

if __name__=='__main__':
    with tempfile.TemporaryDirectory(dir=os.environ['CARGO_TARGET_DIR']) as tmp:
        stage(Path.cwd(),Path(tmp))
        name='edit_fast.lsrk' if sys.argv[1:] else 'edit_replay.lsrk'
        raise SystemExit(subprocess.call([os.environ['LASER'],'test',name],cwd=tmp))
