from pathlib import Path
import stock_tests
def boolean(n):
    return str(bool(n)).lower()


def generate(rows):
    test='''
@export_abi
pub fn test_ce_fields_faults() -> bool:
	var msg: FixedArray[u8,96]=fixed_new()
'''
    for _,tag,reason,answer in (r for r in rows if r[0]=='fault'):
        test+=f'\tif ce_fault(tag:{tag},reason:{reason},edit dst:msg.as_mut_slice())!={len(answer)}: return false\n'
        test+=f'\tif not ce_fields_equal(data:msg.as_slice(),want:b"{answer}"): return false\n'
    test+='''
	return ce_fault(tag:21,reason:0,edit dst:msg.as_mut_slice())==0 and ce_fault(tag:20,reason:14,edit dst:msg.as_mut_slice())==0

fn ce_fields_equal(data, want: Slice[u8]) -> bool:
	return data.eq_at(0,want)

@export_abi
pub fn test_ce_fields_keyed() -> bool:
	var rows: FixedArray[u64,13]=fixed_new()
'''
    before={}
    test+='\tvar patch: FixedArray[u64,4]=fixed_new()\n'
    for _,op,n,k,o,back,held,*state in (r for r in rows if r[0]=='key'):
        after={parts[0]:list(map(int,parts[1:])) for parts in (v.split(',') for v in state)}
        old,prev,out=before.get(n,(0,0,0))
        flags,key,slot=after.get(n,(0,0,0))
        members=sum(1 for bits,value,_ in before.values() if bits&2 and value==prev)
        test+=f'\tif ce_fields_keyed_patch(node:{n},walked:{boolean(int(op)>=2)},back:{back},was_back:{boolean(old&1)},was_keyed:{boolean(old&2)},previous:{prev},old_outlet:{out},members:{members},has_key:{boolean(op not in ("1","4"))},key:{k},has_outlet:{boolean(op not in ("1","3"))},outlet:{o},edit result:patch.as_mut_slice())!=0: return false\n'
        test+=f'\tif ce_fields_keyed_present(node:{n},keyed:{boolean(flags&2)},back:{boolean(flags&1)})!={held}: return false\n'
        mask=int(bool(flags&1) and not (old&1))
        if op in ('0','1','2'):
            if old&2: mask|=2|(4 if members==1 else 0)
            if flags&2: mask|=8
        test+=f'\tif patch[0]!={mask} or patch[1]!={prev} or ((patch[0]&8)!=0 and (patch[2]!={key} or patch[3]!={slot})): return false\n'
        before=after
        if int(op)<2:
            call=f'ce_keyed_put(edit rows:rows.as_mut_slice(),node:{n},present:{boolean(op=="0")},key:{k},outlet:{o})'
        else:
            call=f'ce_keyed_walked_with_key(edit rows:rows.as_mut_slice(),node:{n},back:{back},has_key:{boolean(op!="4")},key:{k},has_outlet:{boolean(op!="3")},outlet:{o})'
        test+=f'\tif {call}!=0 or rows[0]!={len(state)}: return false\n'
        test+=f'\tif ce_keyed_holds(rows:rows.as_slice(),node:{n})!={held}: return false\n'
        for i,s in enumerate(state):
            node,bits,key,outlet=map(int,s.split(','))
            at=3*i+1
            test+=f'\tif rows[{at}]!={(node<<32)|bits} or rows[{at+1}]!={key} or rows[{at+2}]!={outlet}: return false\n'
            if bits&2:
                test+=f'\tif ce_fields_keyed_find(rows:rows.as_slice(),by_key:true,want:{key},start:{i})!={at}: return false\n'
    test+='''
	if ce_keyed_put(edit rows:rows.as_mut_slice(),node:90,present:true,key:9,outlet:2)!=1: return false
	if ce_keyed_back(edit rows:rows.as_mut_slice(),node:0,back:false)!=0: return false
	if ce_keyed_back(edit rows:rows.as_mut_slice(),node:4,back:true)!=0: return false
	if rows[0]!=3 or rows[1]!=17179869187: return false
	return ce_keyed_put(edit rows:rows.as_mut_slice(),node:90,present:true,key:9,outlet:2)==0

@export_abi
pub fn test_ce_fields_flags() -> bool:
'''
    for _,i,split,flags,placeholder,navigates in (r for r in rows if r[0]=='nav'):
        i=int(i)
        tag='textarea' if i%2==0 else 'textarea!'
        test+=f'\tif ce_editor_flags(tag:b"{tag}",appearance:0,appkit:false)!={flags}: return false\n'
        test+=f'\tif ce_is_split_placeholder(b"{split}")!={placeholder}: return false\n'
        test+=f'\tif ce_navigates(key:{boolean(i&2)},back:{boolean(i&4)},split:b"{split}")!={navigates}: return false\n'
    test+='''
	if ce_editor_flags(tag:b"textarea",appearance:6,appkit:true)!=268959744: return false
	if ce_editor_flags(tag:b"textarEa",appearance:3,appkit:true)!=0: return false
	if ce_header_flags(select:128,appearance:32,declaration:0,section_header:true)!=1073741824: return false
	if ce_header_flags(select:0,appearance:32,declaration:0,section_header:true)!=0: return false
	if ce_header_flags(select:128,appearance:16,declaration:0,section_header:true)!=0: return false
	if ce_header_flags(select:128,appearance:32,declaration:0xffffffff,section_header:true)!=0: return false
	return ce_header_flags(select:128,appearance:32,declaration:0,section_header:false)==0

@export_abi
pub fn test_ce_fields_repeated() -> bool:
	var cache: FixedArray[u64,2]=fixed_new()
'''
    for select,app,decl,given,result in [(65536,1,1,0,-1),(65536,1,1,1,0),(65536,1,1,0,0),(65536,1,2,1,-2),(0,1,1,0,-1),(0,1,1,1,99),(65536,0,1,1,99)]:
        test+=f'\tif ce_repeated_site(select:{select},appkit:{boolean(app)},declared:{decl},supplied:{boolean(given)},handle:{0 if result==0 else 99},edit cache:cache.as_mut_slice())!={result}: return false\n'
    test+='''
	return cache[0]==1 and cache[1]==4294967296

@export_abi
pub fn test_ce_fields_sort() -> bool:
'''
    _,order,before,after=next(r for r in rows if r[0]=='sort')
    test+=f'\tvar order: FixedArray[u32,3]=fixed_new()\n\tvar tables: FixedArray[u32,{len(before.split())}]=fixed_new()\n\tvar keys: FixedArray[u64,{len(before.split())}]=fixed_new()\n'
    for i,n in enumerate(order.split(',')):
        test+=f'\torder[{i}]={n}\n'
    for i,pair in enumerate(before.split()):
        t,k=pair.split(',')
        test+=f'\ttables[{i}]={t}\n\tkeys[{i}]={k}\n'
    test+='\tif ce_sort_removals(order:order.as_slice(),edit tables:tables.as_mut_slice(),edit keys:keys.as_mut_slice())!=0: return false\n'
    for i,pair in enumerate(after.split()):
        t,k=pair.split(',')
        test+=f'\tif tables[{i}]!={t} or keys[{i}]!={k}: return false\n'
    _,item,size,count,nbytes=next(r for r in rows if r[0]=='extent')
    extra=''
    for tag,*row in rows:
        if tag=='sitefacts':
            extra+='\n@export_abi\npub fn test_ce_fields_stock_site() -> bool:\n'+stock_tests.test(tag,row)+'\treturn true\n'
    return test+f'''	return true

@export_abi
pub fn test_ce_fields_extent() -> bool:
	var c: FixedArray[u32,1]=fixed_new()
	var s: FixedArray[u32,1]=fixed_new()
	var totals: FixedArray[u64,2]=fixed_new()
	c[0]=2
	s[0]={size}
	if ce_extent(debug:true,item_size:{item},children:c.as_slice(),sizes:s.as_slice(),lengths:c.as_slice(),edit totals:totals.as_mut_slice())!=0: return false
	if totals[0]!={count} or totals[1]!={nbytes}: return false
	if ce_extent(debug:false,item_size:{item},children:c.as_slice(),sizes:s.as_slice(),lengths:c.as_slice(),edit totals:totals.as_mut_slice())!=0: return false
	return totals[0]==0 and totals[1]==0
'''+Path("oracle/publication_test.lsrk").read_text()+extra
