import shutil
from group_runner import rustc,run,oracle,rust,work

def inline(replay,vectors):
    src=(rust/'contract/cli/src/snapshot/inline.rs').read_text()
    sizes=src.split('for (width, height) in ')[1].split(' {')[0]
    branch=src[src.index('            if node.style.'):src.index('        if text !=')]
    condition=src.split('        if text !=')[1].split(' {')[0]
    (work/'inline_body.rs').write_text(f'const SIZES:[(f64,f64);3]={sizes};\n'+"""
fn step(node:&Node)->(usize,u32,u32,u32){
    let mut stack=Vec::new();
    let (mut text,mut images,mut other)=(0,0,0);
    for _ in 0..1 {
"""+branch+"""
    (stack.len(),text,images,other)
}
fn accept(text:u32,images:u32,other:u32)->bool {
    !(text !="""+condition+')\n}\n')
    shutil.copyfile(oracle/'inline.rs',work/'inline.rs')
    rustc('inline','leaves',deps=('exact_kernel_style',))
    data=run(2,'leaves',['./leaves'])
    vectors('inline/leaves',data)
    body='from "inline.lsrk" import cli_snapshot_proposal, cli_snapshot_inline, cli_snapshot_inline_accept\n'
    cases=[]
    for row in data.splitlines():
        tag,*values=row.split('\t')
        if tag=='size':
            i,w,h=map(int,values)
            cases.append(f'cli_snapshot_proposal({i})=={w*65536+h}')
        elif tag=='check':
            t,i,o,result=values
            cases.append(f'cli_verify_inline(t: {t}, i: {i}, o: {o})=={result}')
        else:
            node,hidden,role,semantic,d,t,i,o=values
            cases.append(f'cli_verify_leaf(node: {node}, hidden: {hidden}, role: b"{role}", tag: b"{semantic}", d: {d}, t: {t}, i: {i}, o: {o})')
    body+="""
fn cli_verify_leaf(node: u32, hidden: bool, role, tag: Slice[u8], d, t, i, o: u32) -> bool:
	var dst: FixedArray[u32, 3]=fixed_new()
	dst[0]=2
	dst[1]=3
	dst[2]=4
	if cli_snapshot_inline(node:, hidden:, role:, tag:, edit counts: dst.as_mut_slice())!=d: return false
	return dst[0]==t+2 and dst[1]==i+3 and dst[2]==o+4

fn cli_verify_inline(t, i, o: u32) -> bool:
	var dst: FixedArray[u32, 3]=fixed_new()
	dst[0]=t
	dst[1]=i
	dst[2]=o
	return cli_snapshot_inline_accept(dst.as_slice())

pub fn test_cli_preview_limits() -> bool:
	var short: FixedArray[u32, 2]=fixed_new()
	var full: FixedArray[u32, 3]=fixed_new()
	short[0]=1
	if cli_snapshot_proposal(3)!=0 or cli_snapshot_inline_accept(short.as_slice()): return false
	if cli_snapshot_inline(node: 1, hidden: false, role: b"", tag: b"", edit counts: short.as_mut_slice())!=2: return false
	full[0]=4294967294
	if cli_snapshot_inline(node: 1, hidden: false, role: b"", tag: b"", edit counts: full.as_mut_slice())!=0: return false
	if cli_snapshot_inline(node: 1, hidden: false, role: b"", tag: b"", edit counts: full.as_mut_slice())!=2: return false
	return full[0]==4294967295
"""
    for i in range(0,len(cases),20):
        body+=f'pub fn test_cli_preview_{i}() -> bool:\n'
        for expr in cases[i:i+20]:
            body+=f'\tif not ({expr}): return false\n'
        body+='\treturn true\n'
    replay('inline',body)
