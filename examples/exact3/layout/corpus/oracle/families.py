"""A sweep group may additionally replace a complete tree construction."""
from matrix import *


def replace_trees(group,trees,module,s,record,native):
    for kind,(m,fn,first,target,rows,size) in enumerate(trees):
        if m!=module: continue
        if record:
            s+=f'''
pub(super) fn lc_trees_{kind}(){{
    for (i,(_,node)) in {fn}().into_iter().enumerate(){{
        let mut v=vec![];
        crate::ordered(&node,0,&mut v);
        println!("{{}}",serde_json::json!(["tree",{kind},i,v]));
    }}
}}\n'''
        else:
            begin=s.index(first,s.index('fn '+fn+'('))
            end=s.index(rows+'.push(',begin)
            guard='if crate::skip("tree_'+str(kind)+'"){return vec![];}' if native else ''
            s=s[:begin]+f'''{guard}
                    let mut tape=[0;1024];
                    let lc_tape_length=crate::lc::lc_{group}_tree({kind},{rows}.len() as u32,&mut tape).unwrap();
                    let {target}=crate::lc_generator::read(&tape[..usize::try_from(lc_tape_length).unwrap()],&mut 0);
                    '''+s[end:]
    return s


def vectors(group,plan,trees,custom):
    mods,_=probes(group,plan,custom)
    mods['controls/mod.rs']+='\npub fn trees(){\n'+''.join(f'{m}::lc_trees_{i}();\n' for i,(m,*_) in enumerate(trees))+'}\n'
    support=Path('styles/oracle/pack.rs').read_text()+'\n'+Path('generator/oracle/tree.rs').read_text().split('fn refusal')[0] if trees else ''
    return mods,support


def native_cases(group,plan,trees,custom):
    body=''
    if trees:
        bridge=Path('generator/oracle/adapter.rs').read_text().split('pub fn generate(')[0]
        body='mod lc_generator {'+bridge.replace('fn unpack(key:', 'pub(crate) fn unpack(key:').replace('lc_gen as k,','').replace('fn read(row:', 'pub(crate) fn read(row:')+'}\n'
    result=compare(group,plan,custom,body)
    for i in range(len(trees)):
        fault='tree_'+str(i)
        assert b'matrix mismatch' in run(OUT/(group+'_native'),fault,failure=True)
        result['bypass_refused'].append(fault)
    return result


def tree_tests(group,plan,trees,data):
    entries=[v for v in data if v[0]!='tree']
    src=[matrix_tests(group,plan,entries)]
    if not trees:return src[0]
    fn='lc_'+group+'_tree'
    src.append(f'''fn {fn}_verify(kind,index: u32, expected: Slice[u8]) -> bool:
	facets fuel
	var dst: FixedArray[i32,1024]=fixed_new()
	let n=expected.len/4
	if {fn}(kind:, index:, edit dst: dst.as_mut_slice().take_mut(n-1))!= -1: return false
	if {fn}(kind:, index:, edit dst: dst.as_mut_slice().take_mut(n))!=as_i64(n): return false
	for i in 0..<n:
		if dst[i]!=as_i32(expected.read_u32_le(4*i)): return false
	return true
''')
    seen=[0]*len(trees)
    for row in data:
        if row[0]!='tree':continue
        _,kind,index,v=row
        assert index==seen[kind] and len(v)<=1024
        seen[kind]+=1
        src.append(f'''pub fn test_{fn}_{kind}_{index}() -> bool:
	facets fuel
	return {fn}_verify(kind: {kind}, index: {index}, expected: {words(v)})
''')
    assert seen==[r[-1] for r in trees],seen
    for i,n in enumerate(seen+[0]):
        src.append(f'''pub fn test_{fn}_end_{i}() -> bool:
	facets fuel
	var dst: FixedArray[i32,1]=fixed_new()
	return {fn}(kind: {i}, index: {n}, edit dst: dst.as_mut_slice())== -2
''')
    return '\n'.join(src)


def reject_sweeps(group,plan):
    """One independent, non-calling K function per fault and per test family.

    Each test queries exactly one sweep. Batch these disjoint functions
    in one build and require every test to fail, including every chunk
    of a large sweep. Separate mutations cover the composed trees.
    """
    from seeded import verified
    if group in verified:
        return verified[group]['differential']['sweep_mutations']
    code=production(group)
    rows=[json.loads(line) for line in lzma.decompress(
        Path(group,'oracle/cases.jsonl.xz').read_bytes()).splitlines()]
    tests=matrix_tests(group,plan,[r for r in rows if r[0] in {name for _,sub in plan.values() for name,_,_ in sub}])
    faults=matrix_faults(group,plan)
    changed=[]
    for key,(before,after) in faults.items():
        start=code.index(before)
        body=code[start:code.index('\n\treturn true',start)+len('\n\treturn true')]
        assert body.count('lc_')==1 and body.count(before)==1
        changed.append(body.replace(before,after,1))
    count=tests.count('pub fn test_lc_')
    result=test('\n\n'.join(changed)+'\n\n'+tests,count,bad=True)
    assert result['failed']==count and count>=len(faults)
    return dict(result,functions=list(faults),was='index>=limit',became='index>limit')
