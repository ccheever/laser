from group_runner import work,rust,oracle,rustc,run,evidence
from tree import literal
import os,shutil

def styles(build,replay,vectors):
    build('styles')
    src=(rust/'contract/cli/src/snapshot.rs').read_text()
    (work/'style_original.rs').write_text(src[src.index('fn referenced_styles('):])
    shutil.copyfile(oracle/'adapter/styles.rs',work/'class_adapter.rs')
    shutil.copyfile(oracle/'styles.rs',work/'styles.rs')
    rustc('styles','classes','-L','native=.','-l','static=styles',deps=('contract_syntax',))
    data=run(2,'classes',['./classes'])
    vectors('styles/classes',data)
    test='from "styles.lsrk" import cli_snapshot_styles, cli_snapshot_styles_limited\n'
    cases=[(bytes.fromhex(t),list(map(int,e.split(','))),bytes.fromhex(g),bytes.fromhex(k),bytes.fromhex(v)) for t,e,g,k,v in (line.split('\t') for line in data.splitlines())]
    cases.extend([(b'A',[1],b'',b'\0',b''),(b'ABclassAB',[1,2,7,8,9],b'\7',b'\1\1',b'\0'),(b'ABclassAB',[1,2,7,8,9],b'\1',b'\1\0',b'\0')])
    for t,e,g in [(b'a',[],[]),(b'a',[1,0],[]),(b'a',[1,1,1,1],[]),(b'a',[1,1],[1]),(b'a',[2],[]),(b'a',[0],[]),(b'\xff',[1],[]),(b'xy',[2,1,2,2],[0])]:
        cases.append((t,e,bytes(g),None,None))
    for i,(t,e,g,k,v) in enumerate(cases):
        n=len(k) if k is not None else 1
        test+=f"""
pub fn test_cli_classes_{i}() -> bool:
	var ends: FixedArray[u32, {max(1,len(e))}]=fixed_new()
	var keep: FixedArray[u8, {n}]=fixed_new()
	var codes: FixedArray[u8, {max(1,len(g))}]=fixed_new()
	keep[0]=9
"""
        for j,x in enumerate(e): test+=f'\tends[{j}]={x}\n'
        args=f'text: {literal(t)}, ends: ends.as_slice().take({len(e)}), shapes: {literal(g)}, edit keep: keep.as_mut_slice(), edit issues: codes.as_mut_slice().take_mut({len(g)})'
        if k is None:
            test+=f'\treturn not cli_snapshot_styles({args}) and keep[0]==9\n'
        else:
            if i==0: test+=f'\tif cli_snapshot_styles_limited({args}, capacity: 1) or keep[0]!=9: return false\n'
            if i==1: test+=f'\tif cli_snapshot_styles({args.replace("take_mut(3)","take_mut(2)")}): return false\n'
            test+=f'\tif not cli_snapshot_styles({args}): return false\n\treturn keep.as_slice().eq_at(0,{literal(k)}) and codes.as_slice().eq_at(0,{literal(v)})\n'
    replay('styles',test)
    limit=int(os.getenv('SNAPSHOT_ITERATE','1000000'))
    assert int(run(2,'generated_classes',['./classes',str(limit)]))==limit
    evidence['rungs']['2'][-1].update(cases=limit,seed=991)
