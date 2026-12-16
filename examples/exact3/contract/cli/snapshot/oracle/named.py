from group_runner import work,rust,repo,oracle,rustc,run,evidence
import os,shutil
from tree import literal

def named(build,replay,vectors):
    build('named')
    src=(rust/'contract/cli/src/snapshot/entry.rs').read_text()
    body=src[src.index('    let mut reached ='):src.index('    file.components.retain')]
    (work/'reach.rs').write_text('fn reachable(file:&File,root:&contract_syntax::Component)->HashSet<String>{\n'+body+'reached\n}\n')
    shutil.copyfile(oracle/'adapter/entry.rs',work/'names_adapter.rs')
    shutil.copyfile(oracle/'named.rs',work/'named.rs')
    rustc('named','symbols','-L','native=.','-l','static=named',deps=('contract_syntax',))
    data=run(2,'name_tables',['./symbols'])
    vectors('named/symbols',data)
    lit=lambda x:literal(bytes.fromhex(x))
    test='from "named.lsrk" import cli_snapshot_named_components, cli_snapshot_names_limited\n'
    cases=[(lit(t),list(map(int,e.split(','))),lit(g),bytes.fromhex(a)) for t,e,g,a in (line.split('\t') for line in data.splitlines())]
    for t,e,g in [(b'',[],[]),(b'',[0],[1]),(b'',[0,0],[0]),(b'a',[0],[0]),(b'',[0,0],[0,1]),(b'',[0,0],[0,2]),(b'a',[2,1],[0,0]),(b'ab',[2,1,2],[0,0,1]),(b'\xff',[1],[0]),('名'.encode(),[1,3],[0,0])]:
        cases.append((literal(t),e,literal(bytes(g)),None))
    for i,(text,ends,tags,want) in enumerate(cases):
        n=len(ends)
        cap=n+2*(n-1-len(want)) if want else max(1,3*n)
        test+=f"""
pub fn test_cli_named_{i}() -> bool:
	var ends: FixedArray[u32, {max(1,n)}]=fixed_new()
	var tmp: FixedArray[u32, {cap}]=fixed_new()
	var kept: FixedArray[u8, {len(want) if want else 8}]=fixed_new()
	kept[0]=9
"""
        for j,x in enumerate(ends): test+=f'\tends[{j}]={x}\n'
        args=f'text: {text}, ends: ends.as_slice().take({n}), tags: {tags}, edit scratch: tmp.as_mut_slice(), edit keep: kept.as_mut_slice()'
        fn='cli_snapshot_named_components'
        if want is None:
            test+=f'\treturn not {fn}({args}) and kept[0]==9\n'
        else:
            if i==3:
                for l,r in [(0,1),(1,0)]:
                    test+=f'\tif cli_snapshot_names_limited({args}, table: {l}, flags: {r}) or kept[0]!=9: return false\n'
            if i in (0,3):
                for k,x in [('tmp',cap-1),('kept',len(want)-1)]:
                    q=k+'.as_mut_slice()'
                    short=args.replace(q,q+f'.take_mut({x})')
                    test+=f'\tif {fn}({short}) or kept[0]!=9: return false\n'
            test+=f'\tif not {fn}({args}): return false\n'
            test+=f'\treturn kept.as_slice().eq_at(0,{literal(want)})\n'
    replay('named',test)
    limit=int(os.getenv('SNAPSHOT_ITERATE','1000000'))
    n=int(run(2,'generated_symbols',['./symbols',str(limit)]))
    assert n==limit
    evidence['rungs']['2'][-1].update(cases=n,seed=371)
