from pathlib import Path
def lit(h):
    return 'b"' + ''.join('\\x'+h[i:i+2] for i in range(0,len(h),2)) + '"'


def generate(rows):
    code = '''
fn ce_fields_site_case(data, message: Slice[u8], status: u32) -> bool:
	var index: FixedArray[u32,9]=fixed_new()
	let answer=ce_site_read(data:,plan:b"abc",edit index:index.as_mut_slice())
	if answer!=status: return false
	if status==0: return true
	var error: FixedArray[u8,96]=fixed_new()
	let length=ce_site_error(status:,edit dst:error.as_mut_slice())
	return length==message.len and error.as_slice().eq_at(0,message)

fn ce_fields_lookup(data: Slice[u8], index: Slice[u32], edit files: Slice[u32], decl, file, start, end: u32) -> bool:
	var result: FixedArray[u32,4]=fixed_new()
	let status=ce_site_node(data:,index:,decl:,edit files:,edit result:result.as_mut_slice())
	if file==0xffffffff: return status==5
	return status==0 and result[0]==decl and result[1]==file and result[2]==start and result[3]==end

fn ce_fields_source(data: Slice[u8], files: Slice[u32], file: u32, want: Slice[u8]) -> bool:
	let span=ce_site_sources(data:,files:,file:)
	return as_u32(span)==want.len and data.eq_at(as_u32(span>>32),want)
'''
    for i,(kind,h,answer,*more) in enumerate(rows):
        code += f'\n@export_abi\npub fn test_ce_fields_site_{i}() -> bool:\n'
        if kind=='sha':
            code+=f"""	let data={lit(h)}
	let expected={lit(answer)}
	var state: FixedArray[u32,8]=fixed_new()
	if not ce_fields_digest(data:,expected:): return false
	if not ce_fields_sha_page(data:,total:{len(h)//2},first:true,last:true,expected:,edit state:state.as_mut_slice()): return false
"""
            if len(h)>=128:
                code+=f"""	if not ce_fields_sha_page(data:data.take(64),total:{len(h)//2},first:true,last:false,expected:,edit state:state.as_mut_slice()): return false
	if not ce_fields_sha_page(data:data.tail(64),total:{len(h)//2},first:false,last:true,expected:,edit state:state.as_mut_slice()): return false
"""
            code+='\treturn true\n'
            continue
        if not more or not more[-1]:
            status=0 if answer=='ok' else 3 if 'mismatch' in answer else 2
            code+=f'\treturn ce_fields_site_case(data:{lit(h)},message:b"{answer}",status:{status})\n'
            continue
        code += f'''	let data={lit(h)}
	var index: FixedArray[u32,9]=fixed_new()
	if ce_site_read(data:,plan:b"abc",edit index:index.as_mut_slice())!=0: return false
	var files: FixedArray[u32,9]=fixed_new()
	if ce_site_sources(data:,files:files.as_slice(),file:0)!=0: return false
'''
        for node in more[:-1]:
            parts=node.split(',')
            decl,f,a,b=parts if len(parts)==4 else [node,'0xffffffff',0,0]
            code+=f'\tif not ce_fields_lookup(data:,index:index.as_slice(),edit files:files.as_mut_slice(),decl:{decl},file:{f},start:{a},end:{b}): return false\n'
        paths=more[-1].split(',')
        for j,p in enumerate(paths):
            code+=f'\tif not ce_fields_source(data:,files:files.as_slice(),file:{j},want:{lit(p)}): return false\n'
        code+=f'\treturn files[0]=={len(paths)} and ce_site_sources(data:,files:files.as_slice(),file:{len(paths)})==0\n'
    empty=next(r[1] for r in rows if r[2]=='ok' and len(r[1])==136)
    h=next(r[1] for r in rows if r[2]=='ok' and len(r)>3 and ',' in r[-1])
    code+=f'''
@export_abi
pub fn test_ce_fields_site_retry() -> bool:
	let data={lit(h)}
	var tiny: FixedArray[u32,1]=fixed_new()
	if ce_site_read(data:{lit(empty)},plan:b"abc",edit index:tiny.as_mut_slice().tail_mut(1))!=1: return false
	if ce_site_read(data:,plan:b"abc",edit index:tiny.as_mut_slice())!=1: return false
	var index: FixedArray[u32,9]=fixed_new()
	if ce_site_read(data:,plan:b"abc",edit index:index.as_mut_slice())!=0: return false
	var files: FixedArray[u32,2]=fixed_new()
	var dst: FixedArray[u32,4]=fixed_new()
	if ce_site_node(data:,index:index.as_slice(),decl:2,edit files:,edit result:dst.as_mut_slice())!=0: return false
	if ce_site_node(data:,index:index.as_slice(),decl:1,edit files:,edit result:dst.as_mut_slice())!=1: return false
	if files[0]!=1: return false
	return ce_site_node(data:,index:index.as_slice(),decl:2,edit files:,edit result:dst.as_mut_slice())==0
'''
    code+='''
@export_abi
pub fn test_ce_fields_site_damaged_index() -> bool:
	var index: FixedArray[u32,2]=fixed_new()
	var files: FixedArray[u32,2]=fixed_new()
	var result: FixedArray[u32,4]=fixed_new()
	index[0]=2
	if ce_site_node(data:b"",index:index.as_slice(),decl:0,edit files:,edit result:dst.as_mut_slice())!=2: return false
	index[0]=0
	files[0]=2
	if ce_site_node(data:b"",index:index.as_slice(),decl:0,edit files:,edit result:dst.as_mut_slice())!=2: return false
	files[0]=0
	index[0]=1
	var truncated: FixedArray[u8,69]=fixed_new()
	return ce_site_node(data:truncated.as_slice(),index:index.as_slice(),decl:0,edit files:,edit result:dst.as_mut_slice())==2
'''.replace('var result:','var dst:')
    return code.replace('edit files:,edit result:dst.', 'edit files:files.as_mut_slice(),edit result:dst.') + Path("oracle/sites_test.lsrk").read_text()
