"""Feed each name in the exact Rust index to all arms in bounded batches."""
import gzip, json, os, subprocess
from pathlib import Path
from replay import lit,array

def tree(work,laser,run,mode):
    index=subprocess.check_output(['git','ls-files','-z'],cwd=work/'selected/workspace')
    (work/'index').write_bytes(index)
    data=run(['./rows','tree']).encode()
    file=Path('oracle/tree.tsv.gz')
    if mode=='capture': file.write_bytes(gzip.compress(data,mtime=0))
    assert gzip.decompress(file.read_bytes())==data
    pool,paths,*unused=Path('oracle/rows').read_text().splitlines()
    table=json.loads(paths)
    program=['from "types.lsrk" import LoSpan',Path('lookup.lsrk').read_text(),
        'fn lo_policy_tree(names, expected: Slice[u8]) -> bool:', '\tfacets no_gc, fuel',
        array('v',table),f'\tlet pool={lit(pool)}',
        '''	var pos: u32=0
	for i in 0..<expected.len:
		let start=pos
		while pos<names.len and names[pos]!=0:
			pos+=1
		let path=names.tail(start).take(pos-start)
		if lo_policy_row(paths: v.as_slice(), text: pool, path:)!=as_u32(expected[i]): return false
		pos+=1
	return pos==names.len''']
    cases=data.splitlines()
    for i in range(0,len(cases),128):
        items=[v.split(b'\t',1) for v in cases[i:i+128]]
        names=lit(b''.join(name+b'\0' for _,name in items))
        want=lit(bytes(int(x) for x,_ in items))
        program.append(f'pub fn test_lo_policy_tree_{i}() -> bool:\n\tfacets no_gc, fuel\n\treturn lo_policy_tree(names: {names}, expected: {want})')
    (work/'tree.lsrk').write_text('\n'.join(program)+'\n')
    cmd=[laser,'test','tree.lsrk','--json','--pilot-fuel','200000000']
    result=json.loads(run(cmd))
    assert result['entry_errors']==0 and len(result['entries'])==1
    assert all(e['status']=='complete' for e in result['entries'])
    assert result['ok'] and result['passed']==(len(cases)+127)//128 and len(result['arms'])==3
    return dict(command='laser '+' '.join(cmd[1:]),tests=result['passed'],paths=len(cases),missing=sum(row.startswith(b"4294967295\t") for row in cases))
