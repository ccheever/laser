from extra import Packet

def tests(oracle,literal):
    body='''
fn cli_fp_step_case(b: Slice[u8]) -> bool:
	facets fuel
	var tag: FixedArray[u32,1]=fixed_new()
	var name: FixedArray[u8,1024]=fixed_new()
	let list=b.read_u32_le(4)
	for i in 0..<b.read_u32_le(list):
		let p=cli_fp_at(b:,list:,i:)
		let total=cli_fp_tuples(b)
		for j in 0..<total:
			for k in 0..<2:
				let dark=k!=0
				let step=cli_designs_walk(b:,p:,tuple: j,dark:)
				var expected=cli_fp_text(b:,id: step.name)
				if step.level==4: expected=cli_fp_trim(b:,id: step.name)
				let wide=as_u64(j)+as_u64(total)*4294967297
				if cli_fp_step(b:,p:,tuple: wide,dark:,edit tag: tag.as_mut_slice(),edit dst: name.as_mut_slice())!=as_i64(expected.size): return false
				if tag[0]!=step.level or not name.as_slice().eq_at(0,b.tail(expected.start).take(expected.size)): return false
				tag[0]=CLI_FP_NONE
				let n=cli_fp_step(b:,p:,tuple: as_u64(j),dark:,edit tag: tag.as_mut_slice(),edit dst: name.as_mut_slice().take_mut(expected.size))
				if n!=as_i64(expected.size) or tag[0]!=step.level: return false
				if not name.as_slice().eq_at(0,b.tail(expected.start).take(expected.size)): return false
				if i==0 and expected.size!=0:
					if cli_fp_step(b:,p:,tuple: as_u64(j),dark:,edit tag: tag.as_mut_slice(),edit dst: name.as_mut_slice().take_mut(expected.size-1))!=-1: return false
	return true

@export_abi
pub fn test_cli_fp_step_edges() -> bool:
	var ids: FixedArray[u32,2]=fixed_new()
	var bytes: FixedArray[u8,8]=fixed_new()
	if cli_fp_step(b: b"",p: 0,tuple: 0,dark: false,edit tag: ids.as_mut_slice().take_mut(0),edit dst: bytes.as_mut_slice())!=-1: return false
'''
    p=Packet(6)
    empty=p.ids([])
    def values(rows):
        return p.ids([p.row(p.string(name),p.string(value),empty,0) for name,value in rows])
    def design(tokens,icons):
        return p.row(values(tokens),values(icons),empty,empty)
    app=design([('abcdef','abc'),('aaa',' xx '),('abc','  space.md '),('abc','yy'),('x','abc'),('AccentColor','xy')],[('aaa','yo'),('icon','z')])
    source=design([('pkg','invalid string'),('pk2','pkg'),('aaa','xxx')],[('pk3','pk2')])
    pkg=p.row(p.string('f'),4294967295,source)
    keys=['abcdef','aaa','x','icon','accentcolor','pkg','pk3','nope','\t radius.full ','OtherRole','a','','tok0']
    items=[p.row(p.string('tok'+str(i)),p.string(' name'+str(i)+' '),p.string(key),p.string('a')) for i,key in enumerate(keys)]
    b=p.finish(0,p.ids(items),empty,app,p.ids([pkg,pkg]),p.strings(['AccentColor','OtherRole']))
    body+=f"""
	var small: Arena[CliFpName]=arena_new(1)
	if cli_fp_index_list(b: {literal(b)},list: {int.from_bytes(b[4:8],"little")},first: 0,roles: false,edit table: small): return false
"""
    body+=f'\treturn cli_fp_step_case(b: {literal(b)})\n'
    for i,line in enumerate((oracle/'designs.tsv').read_text().splitlines()):
        b=bytes.fromhex(line.split('\t')[1])
        body+=f'\n@export_abi\npub fn test_cli_fp_step_{i}() -> bool:\n\treturn cli_fp_step_case(b: {literal(b)})\n'
    return body
