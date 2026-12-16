from pathlib import Path
from site_tests import lit
import join, stock_tests

names = dict(carried=['keyboard','source','payload','word'], controls=['progress','range'],
             effects=['glass','points'], projection=['float','ordinal','window'], markdown=['md'], sides=['side'])


for group in names:
    names[group].extend(stock_tests.kinds.get(group, []))


def source(group):
    if group=='sides': return join.join('sides')
    if group=='markdown': return join.join(join.text)+join.md+join.join('markdown')
    if group=='carried': return join.words+join.ascii_eq+join.join('video','carried')
    return join.words+join.numbers+(join.scene if group=='effects' else join.ascii_eq)+join.join(group)


def differs(call, expected):
    # NaN payload and sign may differ between K, Wasm and the Rust host.
    if (int(expected)&0x7fffffffffffffff)>0x7ff0000000000000:
        return f'({call}&0x7fffffffffffffff)<=0x7ff0000000000000'
    return f'{call}!={expected}'


def zero_tie(kind,row):
    if kind=='range' and row[:2] in (['0','-0'],['-0','0']):
        return 5,64 if row[1]=='0' else 128
    if kind=='points' and set(row[:2])=={'0',str(1<<31)}:
        return 4,16 if row[0]!='0' else 32
    return None


def resolve_vectors(text,policy):
    """Select one exact answer per mixed-zero pair before comparing Rust."""
    lines=[]
    for line in text.splitlines():
        kind,*row=line.split('\t')
        tie=zero_tie(kind,row)
        if tie:
            pos,mask=tie
            second,first=row[pos].split('|')
            row[pos]=first if policy[kind]&mask else second
        lines.append('\t'.join([kind]+row))
    return '\n'.join(lines)+'\n'


def test(kind, row, flags=0):
    if kind=='side': return side_test(row)
    if kind=='keyboard':
        h,*answer=row
        text=lit(h)
        n=0 if answer else 2
        code=f'''	var result: FixedArray[u32,5]=fixed_new()
	let data={text}
	if ce_parse_keyboard_event(payload:data,edit result:result.as_mut_slice())!={n}: return false
'''
        if answer:
            k,c,f=answer
            code+=f'''	if result[1]!={len(k)//2} or result[3]!={len(c)//2} or result[4]!={f}: return false
	if not data.eq_at(result[0],{lit(k)}) or not data.eq_at(result[2],{lit(c)}): return false
'''
        return code
    if kind=='source':
        h,flags=row
        return f'\tif ce_video_props(present:true,tag:b"video",src:{lit(h)},columns:0)!={flags}: return false\n'
    if kind=='payload':
        name,present,props,answer=row
        return f'''	var buf: FixedArray[u8,64]=fixed_new()
	if ce_native_view_payload(tag:{lit(name)},props:{lit(props)},specified:{present},edit dst:buf.as_mut_slice())!={len(answer)//2}: return false
	if not buf.as_slice().eq_at(0,{lit(answer)}): return false
'''
    if kind=='word':
        h,shortcut,lazy,md,edges,button=row
        return f'''	let text={lit(h)}
	if ce_shortcut_prop(text)!={shortcut} or ce_image_is_lazy(text)!={lazy}: return false
	if ce_markdown(text)!={md} or ce_image_edges(rtl:false,text:)!={edges}: return false
	if ce_button_policy(present:true,style:text,disabled:false)!={button}: return false
'''
    if kind=='progress':
        value,high,result=row
        return f'\tif ce_progress_valued_state(present:true,value:b"{value}",max_text:b"{high}")!={result}: return false\n'
    if kind=='range':
        lo,hi,step,v,a,b,c,answer=row
        sanitize=f'ce_sanitize_range_value(low:bounds[0],high:bounds[1],step:bounds[2],value:{v})'
        return f'''	var bounds: FixedArray[u64,3]=fixed_new()
	if ce_range_bounds_from_props(low:b"{lo}",high:b"{hi}",step:b"{step}",kinds:{flags},a:0,b:0,c:0,edit bounds:bounds.as_mut_slice())!=0: return false
	if bounds[0]!={a} or bounds[1]!={b} or bounds[2]!={c}: return false
	if {differs(sanitize,answer)}: return false
'''
    if kind=='window':
        key,*out=row
        code=f"""	var row: FixedArray[u64,4]=fixed_new()
	let rc=ce_windowed_children(node:4,present:31,declaration:0xffffffff,list:8,key:b"{key}",edit result:row.as_mut_slice())
"""
        if out==['-']: return code+'\tif rc!=5: return false\n'
        node,group,offset=out
        return code+f'\tif rc!=0 or row[0]!={node} or row[1]!={group} or row[2]!=0 or row[3]!={offset}: return false\n'
    if kind=='ordinal':
        key,n=row
        return f"""	var row: FixedArray[u64,4]=fixed_new()
	if ce_windowed_children(node:4,present:31,declaration:0xffffffff,list:8,key:b"{key}",edit result:row.as_mut_slice())!=0: return false
	if row[2]!=1 or row[3]!={n}: return false
"""
    if kind=='points':
        r,c,v,mode,gap=row
        return f"""	var empty: FixedArray[u32,1]=fixed_new()
	var row: FixedArray[u32,9]=fixed_new()
	if ce_material_row(node:1,material:b"",style:b"",button:false,group_tag:3,group_bits:{v},display:3,direction:0,gap_tags:{10|flags},row_gap:{r},column_gap:{c},interactive:0,tint:empty.as_slice(),edit row:row.as_mut_slice())!=0: return false
	if row[2]!={mode} or row[3]!={gap}: return false
"""
    if kind=='glass':
        display,direction,r,c,v,mode,gap=row
        return f'''	var row: FixedArray[u32,9]=fixed_new()
	var tint: FixedArray[u32,2]=fixed_new()
	if ce_material_row(node:0,material:b"",style:b"",button:false,group_tag:3,group_bits:{v},display:{display},direction:{direction},gap_tags:5,row_gap:{r},column_gap:{c},interactive:0,tint:tint.as_slice(),edit row:row.as_mut_slice())!=0: return false
	if row[2]!={mode} or row[3]!={gap} or row[5]!=0: return false
'''
    if kind=='float':
        bits,answer=row
        return f'''	var row: FixedArray[u64,3]=fixed_new()
	var shown: FixedArray[u32,3]=fixed_new()
	var dst: FixedArray[u8,48]=fixed_new()
	row[1]=3
	row[2]={bits}
	if ce_carried(rows:row.as_slice(),text:b"",edit shown:shown.as_mut_slice(),edit dst:dst.as_mut_slice())!={len(answer)}: return false
	if shown[2]!={len(answer)} or not dst.as_slice().eq_at(0,b"{answer}"): return false
'''
    if kind=='md':
        h,answer=row
        if answer=='-': answer=''
        return f'''	var w: FixedArray[u32,16384]=fixed_new()
	var dst: FixedArray[u8,128]=fixed_new()
	if ce_markdown_text(text:{lit(h)},edit w:w.as_mut_slice(),edit dst:dst.as_mut_slice())!={len(answer)//2}: return false
	if not dst.as_slice().eq_at(0,{lit(answer)}): return false
'''
    return stock_tests.test(kind,row)


def group_cases(rows, group):
    include=[r for r in rows if r[0] in names[group]]
    assert include
    tests=''
    for i,(kind,*r) in enumerate(include):
        tie=zero_tie(kind,r)
        variants=[(0,r)]
        if tie:
            pos,mask=tie
            second,first=r[pos].split('|')
            variants=[(0,r[:pos]+[second]+r[pos+1:]),(mask,r[:pos]+[first]+r[pos+1:])]
        for flags,values in variants:
            suffix='_first' if flags else ''
            tests+=f'\n@export_abi\npub fn test_ce_fields_{kind}_{i}{suffix}() -> bool:\n'+test(kind,values,flags)+'\treturn true\n'
    extra=Path("oracle")/(group+"_test.lsrk")
    if extra.exists(): tests+="\n"+extra.read_text()
    return tests,len(include)

def side_test(row):
    table,a,b,key,count,up,removed,merged,after,final=row
    return f'''	var held: FixedArray[u64,4]=fixed_new()
	var now: FixedArray[u64,4]=fixed_new()
	var dst: FixedArray[u64,4]=fixed_new()
	var removed: FixedArray[u64,3]=fixed_new()
	var ids: FixedArray[u32,1]=fixed_new()
	ids[0]={table}
	var tags: FixedArray[u8,1]=fixed_new()
	var left: FixedArray[u64,1]=fixed_new()
	var right: FixedArray[u64,1]=fixed_new()
	left[0]={a}
	right[0]={b}
	let same=ce_fields_record_equal(tags:tags.as_slice(),a:left.as_slice(),b:right.as_slice())
	let visit=ce_fields_side_visit(op:3,wanted:0,table:{table},by_node:true,held_empty:{str(a=='0').lower()},now_empty:{str(b=='0').lower()},old_entry:{str(a!='0' and key=='1').lower()},new_entry:{str(b!='0' and key=='1').lower()},same_record:same,before:b"",after:b"")
	if visit!={5 if up!='0' else 6 if removed!='0' else 4 if count!='0' else 0}: return false
	held[0]={int(a!='0')}
	held[1]={table}
	held[2]=1
	held[3]={a}
	now[0]={int(b!='0')}
	now[1]={table}
	now[2]=1
	now[3]={b}
	if ce_diff_node_sides(key:{key},by_node:ids.as_slice(),held:held.as_slice(),now:now.as_slice(),edit changes:dst.as_mut_slice(),edit removals:removed.as_mut_slice())!={count}: return false
	if dst[0]!={int(up!='0')} or (dst[0]>0 and (dst[1]!={table} or dst[2]!={key} or dst[3]!={up})): return false
	if removed[0]!={removed} or (removed[0]>0 and (removed[1]!={table} or removed[2]!={key})): return false
	if ce_merge_sides(held:held.as_slice(),src:now.as_slice(),edit dst:dst.as_mut_slice())!=0: return false
	if dst[0]!={int(merged!='0')} or (dst[0]!=0 and dst[3]!={merged}): return false
	if ce_remove_table_key(edit rows:dst.as_mut_slice(),table:{table},key:{key})!=0 or dst[0]!={int(after!='0')}: return false
	if ce_remove_rows(edit rows:dst.as_mut_slice(),by_node:ids.as_slice(),node:1)!=0 or dst[0]!={int(final!='0')}: return false
'''
