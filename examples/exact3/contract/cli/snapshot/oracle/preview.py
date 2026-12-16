from group_runner import work,rust,oracle,rustc,run,evidence
from tree import literal
import os,shutil

def preview(build,replay,vectors):
    build('preview')
    src=(rust/'contract/cli/src/snapshot/inline.rs').read_text()
    fixture=(oracle/'inline.rs').read_text().split('include!')[0].replace('props:Props}', 'props:Props,children:Vec<usize>}').replace('->[u8;1] {[1]}','->Vec<usize>{self.children.clone()}')
    (work/'preview_fixture.rs').write_text(fixture)
    sizes=src.split('for (width, height) in ')[1].split(' {')[0]
    body='const SIZES:[(f64,f64);3]='+sizes+';\n'
    body+='fn proposal(families:&[&str],index:usize)->u32{let families:Vec<String>=families.iter().map(|s|s.to_string()).collect();if '+src.split('    if ')[1].split(' {')[0]+' || index>=3{return 0;}let(w,h)=SIZES[index];((w*2.)as u32)*65536+(h*2.)as u32}\n'
    body+='fn original(plan:&Plan,tree:&Tree,index:usize,failed:bool)->Result<(),Vec<String>>{let span=();let(width,height)=SIZES[index];\n'
    body+=src[src.index('        let fail ='):src.index('        let runner =')]
    body+='if failed{return Err(fail("preview evaluation failed: Offline".to_owned()));}\n'
    body+=src[src.index('        let mut stack'):src.rindex('    }\n    Ok(())')]+'Ok(())}\n'
    (work/'preview_original.rs').write_text(body)
    shutil.copyfile(oracle/'preview.rs',work/'preview.rs')
    rustc('preview','gallery','-L','native=.','-l','static=preview',deps=('exact_kernel_style',))
    data=run(2,'gallery',['./gallery'])
    vectors('preview/trees',data)
    test='from "preview.lsrk" import cli_snapshot_preview, cli_snapshot_gallery, cli_snapshot_walk\n'
    nums=lambda s:list(map(int,s.split(','))) if s else []
    lit=lambda s:literal(bytes.fromhex(s))
    for i,row in enumerate(data.splitlines()):
        index,failed,nodes,text,msg,j,ends,names,want=row.split('\t')
        n=len(msg)//2
        test+=f'pub fn test_cli_gallery_{i}() -> bool:\n\tvar dst: FixedArray[u8, {max(1,n)}]=fixed_new()\n'
        for a,s in [('nodes',nodes),('ends',ends)]:
            test+=f'\tvar {a}: FixedArray[u32, {max(1,len(nums(s)))}]=fixed_new()\n'
            for k,x in enumerate(nums(s)):
                if x: test+=f'\t{a}[{k}]={x}\n'
        test+=f'\tif cli_snapshot_gallery(index: {j}, names: {lit(names)}, ends: ends.as_slice().take({len(nums(ends))}))!={want}: return false\n'
        args=f'index: {index}, name: {literal("Card 名".encode())}, failed: {failed}, reason: b"Offline", nodes: nodes.as_slice().take({len(nums(nodes))}), text: {lit(text)}, edit dst: dst.as_mut_slice()'
        if n: test+=f'\tif cli_snapshot_preview({args}.take_mut({n-1}))!=-1: return false\n'
        test+=f'\tif cli_snapshot_preview({args})!={n}: return false\n\treturn dst.as_slice().eq_at(0,{lit(msg)})\n'
    test+="""
pub fn test_cli_gallery_errors() -> bool:
	var a: FixedArray[u32, 5]=fixed_new()
	var c: FixedArray[u32, 3]=fixed_new()
	var dst: FixedArray[u8, 1]=fixed_new()
	if cli_snapshot_preview(index: 3, name: b"", failed: false, reason: b"", nodes: a.as_slice(), text: b"", edit dst: dst.as_mut_slice())!=-2: return false
	if cli_snapshot_walk(nodes: a.as_slice().take(4), text: b"", edit counts: c.as_mut_slice()): return false
	if cli_snapshot_walk(nodes: a.as_slice(), text: b"", edit counts: c.as_mut_slice().take_mut(2)): return false
	if cli_snapshot_walk(nodes: a.as_slice(), text: b"x", edit counts: c.as_mut_slice()): return false
	a[0]=1
	if cli_snapshot_preview(index: 0, name: b"", failed: false, reason: b"", nodes: a.as_slice(), text: b"", edit dst: dst.as_mut_slice())!=-2: return false
	if cli_snapshot_gallery(index: 0, names: b"", ends: a.as_slice())!=0: return false
	a[0]=0
	a[2]=2
	if cli_snapshot_walk(nodes: a.as_slice(), text: b"", edit counts: c.as_mut_slice()): return false
	a[2]=0
	a[3]=1
	if cli_snapshot_walk(nodes: a.as_slice(), text: b"x", edit counts: c.as_mut_slice()): return false
	a[4]=1
	if cli_snapshot_walk(nodes: a.as_slice(), text: b"", edit counts: c.as_mut_slice()): return false
	if cli_snapshot_walk(nodes: a.as_slice(), text: b"\\xff", edit counts: c.as_mut_slice()): return false
	a[3]=0
	if cli_snapshot_walk(nodes: a.as_slice(), text: b"\\xff", edit counts: c.as_mut_slice()): return false
	a[0]=0
	a[1]=15
	if cli_snapshot_gallery(index: 0, names: b"accessoryInline", ends: a.as_slice().take(2))!=29491252: return false
	a[1]=1
	a[4]=0
	if cli_snapshot_preview(index: 0, name: b"", failed: true, reason: b"Offline", nodes: a.as_slice(), text: b"", edit dst: dst.as_mut_slice())!=-1: return false
	a[0]=15
	if cli_snapshot_gallery(index: 0, names: b"accessoryInline!", ends: a.as_slice().take(1))!=0: return false
	if cli_snapshot_gallery(index: 0, names: b"accessoryInline", ends: a.as_slice().take(2))!=0: return false
	a[1]=16
	return cli_snapshot_gallery(index: 0, names: b"accessoryInline\\xff", ends: a.as_slice().take(2))==0
"""
    replay('preview',test)
    limit=int(os.getenv('SNAPSHOT_ITERATE','1000000'))
    assert int(run(2,'generated_previews',['./gallery',str(limit)]))==limit
    evidence['rungs']['2'][-1].update(cases=limit,seed=842,comparisons=['proposals','preview refusals'])
