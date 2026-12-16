"""Isolate each change in its own copy of the affected K functions.
Call one existing differential case unchanged except for symbol routing."""
import re

# Function(s) to clone from leaf to caller, changed expression, replacement,
# zero-based vector in the replay list.
command='gc_authoring_description_check_command_value'
extents='gc_authoring_description_check_command_extents'
numeric='gc_authoring_description_numeric_kind'
within='gc_content_within'
case='gc_content_case'
faults=[
    (['gc_content_hash'],'gd_hash_bytes','gd_hash_raw',273),
    ([command,case],'r.code=2','r.code=0',0),
    ([command,case],'r.code=3','r.code=0',46),
    ([command,case],'r.code=4','r.code=0',38),
    ([command,case],'r.code=5','r.code=0',37),
    ([command,case],'r.code=7','r.code=0',2),
    ([command,case],'r.code=6','r.code=0',47),
    ([command,case],'if limit==0: return r','if limit==0: limit=1',57),
    ([command,case],'if tag==3 or tag==5: limit=b','if tag==3: limit=b',75),
    ([command,case],'if tag==4: limit=as_u32(data[0])','if tag==4: limit=0',75),
    ([command,case],'if tag==2: limit=data.read_u32_le(0)','if tag==2: limit=0',75),
    ([within,command,case],'raw<=gc_content_unsigned(hi)','raw<gc_content_unsigned(hi)',97),
    ([within,command,case],'v<lower or v>upper','v<=lower or v>upper',112),
    ([within,command,case],'x<=hi','x<hi',222),
    ([numeric,case],'child<=10','child<10',239),
    ([extents,case],'lo>hi','lo==hi',261),
    ([extents,case],'if bad.code!=0:', 'if bad.code==0:',264),
]
def mutants(src, tests):
    copies=[]
    for i,(chain,old,new,index) in enumerate(faults):
        names={name:f'{name}_seed_{i}' for name in chain}
        def reroute(line):
            return re.sub(r'\b\w+(?=\()',lambda m:names.get(m[0],m[0]),line)
        for j,name in enumerate(chain):
            match=re.search(r'^(?:pub )?fn '+name+r'\(.*\n(?:\t.*\n|\n)*',src,re.M)
            assert match,name
            fn=match[0]
            if j==0:
                assert fn.count(old)==1, (name,old)
                fn=fn.replace(old,new)
            copies.append(reroute(fn))
        trial=reroute(tests[index])
        assert trial!=tests[index], (chain,index)
        copies.append(re.sub(r'test_gc_\w+',f'test_gc_content_seed_{i}',trial))
    return src+''.join(copies)
rows='gc_content_rows_case'
part='gc_content_part_case'
read='gc_look_part_read'
decode='gc_look_part_decode'
reader='gc_content_reader'
lend='gc_sim_lend_look_rows'
global_read='gc_global_out_look_row'
faults.extend([
    ([lend,rows],'other.found==0 or not','other.found==0 or',288),
    ([lend,rows],'if other.found==0:\n','if other.found!=0:\n',288),
    (['gc_content_search',global_read,'gc_out_look_row',rows],'r.probes=r.probes+1\n\tr.at','r.probes=r.probes+2\n\tr.at',288),
    (['gc_content_install','gc_look_rows_set','gc_content_collision_case'],'if storage[start+i]!=spelling[i]: return r','if storage[start+i]==spelling[i]: break',290),
    (['gc_view_tick_look_row','gc_content_bake_case'],'delivery: true','delivery: false',291),
    (['gc_authoring_look_bake'],'found!=expected','found==expected',293),
    ([global_read],'not gc_content_declared','gc_content_declared',294),
    (['gc_look_part_digest',part],'bytes.tail(16)','bytes.tail(8)',296),
    (['gc_content_part_header',read,part],'found!=expected','found==expected',297),
    ([reader,read,part],'last_key>=key','last_key>key',299),
    ([reader,read,part],'gd_fnv1a(spelling)!=key','false',301),
    ([read,part],'if gc_content_codec','if 0!=0 and gc_content_codec',302),
    (['gc_content_part_header',read,part],'checksum!=actual','checksum==actual',381),
    ([decode],'r.code=7','r.code=0',382),
    ([decode],'r.code=5','r.code=0',383),
])
life='gc_content_life_case'
queue='gc_content_queue'
init='gc_content_initialise'
resolve='gc_content_resolve'
for code in [490,491,492,495,496,497]:
    faults.append((['gc_content_gate'],f'return {code}','return 0',399))
faults.extend([
    (['gc_content_codec'],'if bytes.len<4 or bytes.read_u32_le(0)!=bytes.len-4: return 493','if bytes.len<4 or bytes.read_u32_le(0)!=bytes.len-4: return 0',399),
    (['gc_content_make_blob','gc_content_maker_case'],'bytes[i]=value','bytes[i]=0',384),
    (['gc_content_admit',life],'table[j]>tick','table[j]>=tick',394),
    (['gc_content_enqueue',queue,init,life],'table[prev]<=tick','table[prev]<tick',398),
    (['gc_content_reuse',queue,init,life],'if duplicate:', 'if not duplicate:',398),
    ([resolve,'gc_content_resolver_case'],'work.decoded=work.decoded+as_u64(bytes.len)','work.decoded=work.decoded+1',400),
    ([resolve,'gc_content_resolver_case'],'if resolver==2:', 'if resolver==3:',400),
    (['gc_content_canonical',resolve,'gc_content_resolver_case'],'if not trust','if trust',400),
    (['gc_content_check_bytes','gc_content_limit_case'],'size>GC_CONTENT_LIMIT-used','size>=GC_CONTENT_LIMIT-used',401),
    (['gc_content_install','gc_content_add_seeded'],'r.code=499','r.code=0',402),
])
writer='gc_authoring_description_unchecked'
faults.extend([
    (['gc_authoring_description_export'],'digest>>(i*8)','digest>>0',403),
    (['gc_content_node',writer],'gc_content_float(node[4])','gc_content_float(node[3])',403),
    (['gc_authoring_description_declare',writer],'assets[j+6]','assets[j+2]',404),
    ([writer],'span: tools[j+2], raw: false, name: true','span: tools[j+2], raw: false, name: false',404),
])
faults.extend([
    (['gc_authoring_describe'],'if listing[j+1]==0:', 'if listing[j+1]!=0:',405),
    (['gc_authoring_describe'],'code: 2, first: k','code: 0, first: k',405),
])
faults.extend([
    (['gc_content_construct'],'if result.code!=0:', 'if result.code==0:',406),
    (['gc_content_provider'],'if overrides: return 3','if overrides: return 0',407),
    (['gc_content_read_complete'],'or not decoded','or decoded',407),
    (['gc_content_intern'],'return ends.len','return 0',408),
])
text='gc_content_command_text'
decimal='gc_content_decimal'
faults.extend([
    ([text,case],'b"value"','b"Value"',0),
    ([text,case],'b"["','b"("',69),
    ([text,case],'mag=0-%mag','mag=1-%mag',49),
    ([decimal],'b"NaN"','b"nan"',411),
    ([decimal],'if (bits>>63)!=0','if (bits>>63)==0',412),
    ([decimal],'if exponent==0 and mantissa==0','if exponent==0',410),
    ([decimal],'point=point-1','point=point-2',416),
    ([decimal],'point=point+1\n\tvar digits','point=point+2\n\tvar digits',415),
])
faults.extend([
    (['gc_content_start'],'if starts[i*2]==id:', 'if starts[i*2]!=id:',423),
    (['gc_content_check_source'],'if not supplied: continue','if supplied: continue',423),
    (['gc_content_check_source'],'size>GC_CONTENT_LIMIT-used','size>=GC_CONTENT_LIMIT-used',423),
    (['gc_content_publish'],'content: true','content: false',424),
    (['gc_registration_content_seeded'],'or fault==8','or fault==7',425),
])
faults.append(([command],'as_u64(b)>as_u64(members.len/2)','as_u64(b)>=as_u64(members.len/2)',426))
faults.extend([
    (['gc_content_digest_matches','gc_content_resolve'],'actual==digest','actual!=digest',421),
    (['gc_content_string'],'not raw and not gd_utf8(bytes)','false',427),
    (['gc_content_node_equal'],'a.len<10','a.len<=10',427),
])
faults.extend([
    (['gc_registration_computed'],'if plan.len<6:', 'if plan.len<=6:',429),
    (['gc_registration_supplied'],'plan[2]=1','plan[2]=0',429),
])
faults.extend([
    (['gc_content_describe_request'],'present and not delivery','present or not delivery',431),
    (['gc_content_read_request'],'read.count>bytes.len-read.first','read.count>=bytes.len-read.first',431),
    (['gc_content_read_request'],'if provider==3: return 2','if provider==3: return 1',431),
])
faults.extend([
    (['gc_content_part_pack'],'x: checksum','x: description',432),
    (['gc_content_part_unpack'],'r.count>entries.len/4','r.count>=entries.len/4',432),
    (['gc_look_rows_work'],'if decode:','if not decode:',432),
])
faults.extend([
    (['gc_content_node_index'],'ends.len<count-1','ends.len<=count-1',433),
    (['gc_content_tool_rows'],'return 1+keys.len','return keys.len',433),
])
faults.extend([
    (['gc_content_setup_request'],'if failed or','if false or',434),
    (['gc_content_setup_request'],'if step<=n','if step<n',434),
    (['gc_content_lookup_hook'],'plan[j]==id','plan[j]!=id',434),
    (['gc_content_pending'],'return 495','return 496',434),
    (['gc_content_charge'],'work.encoded+size','work.encoded+1',434),
])
faults.append(([init],'if source and session.supplied:', 'if false:',436))
faults.extend([
    (['gc_content_word'],'at>dst.len','at>=dst.len',437),
    (['gc_content_strings'],'first>names.len or count','first>names.len and count',437),
    (['gc_content_node_equal'],'if step!=0:', 'if false:',437),
    ([extents],'a>members.len/2 or b>', 'a>members.len/2 and b>',438),
])
faults.extend([
    (['gc_content_row_fits'],'rows[j+4]>0xffffffff','rows[j+4]>=0xffffffff',439),
    ([command],'nodes[p+2]>0xffffffff','false',440),
    (['gc_content_word'],'(x>>(n*%8))!=0','false',441),
])
faults.extend([
    ([command],'tag!=5 or flags==0','tag!=5 and flags==0',442),
    ([command],'flags==0 or b!=1','flags==0 and b!=1',442),
])

faults.extend([
    ([init],'plan.len%6!=0 or starts.len%2!=0','plan.len%6!=0 and starts.len%2!=0',443),
    ([init],'starts.len%2!=0 or restored.len%3!=0','starts.len%2!=0 and restored.len%3!=0',443),
    ([init],'plan[p+5]>255','false',443),
])
for word in (1, 3, 5):
    faults.append(([init],f'plan[p+{word}]>0xffffffff',f'plan[p+{word}]>=0xffffffff',443))
for word in ('defaults[m*2]', 'defaults[m*2+1]', 'members[m*2+1]'):
    faults.append(([extents],word+'>0xffffffff',word+'>=0xffffffff',444))
faults.extend([
    (['gc_content_resolve_edit'],'held.first>storage.len','held.first>=storage.len',445),
    (['gc_content_resolve_edit'],'held.count>storage.len-held.first','held.count>=storage.len-held.first',445),
    ([queue],'table[j+3]>0xffffffff or table[j+4]', 'table[j+3]>0xffffffff and table[j+4]',446),
    (['gc_content_declared'],'not gd_utf8(key)','false',447),
    (['gc_content_provider'],'if listing:', 'if true:',447),
])
faults.append((['gc_authoring_description_commands'],'roles[i]==6','roles[i]==5',448))
faults.extend([
    ([numeric],'nodes[at+2]!=1','nodes[at+2]==0',449),
    (['gc_content_position'],'ticks[mid]<=tick','ticks[mid]<tick',451),
    (['gc_authoring_look_bake'],'found!=expected','found==expected',453),
    (['gc_authoring_look_bake'],'and not delivery','and delivery',453),
])
faults.extend([
    (['gc_authoring_describe'],'role<listing[old]','role<=listing[old]',454),
    (['gc_content_sort'],'if kind==2:', 'if false:',455),
    ([queue],'active>plan.len/6 or active>=table.len/5','active>plan.len/6 and active>=table.len/5',456),
    ([queue],'active>=table.len/5 or pending>=','active>=table.len/5 and pending>=',456),
    ([within],'if lo>0.0:', 'if true:',457),
    ([text],'start>names.len','start>=names.len',458),
    (['gc_content_command_tool'],'roles[i]==6','roles[i]==5',459),
    (['gc_content_extent_text',case],'b" default: "', 'b" Default: "',264),
])
faults.extend([
    (['gc_content_codec'],'if bytes[0]>1:', 'if true:',460),
    (['gc_content_part_unpack'],'if r.code!=0: return r', 'if false: return r',461),
])
strides=['lists.len%2!=0','columns.len%6!=0','tools.len%3!=0','nodes.len%9!=0',
         'members.len%6!=0','assets.len%7!=0']
for a,b in zip(strides,strides[1:]):
    faults.append(([writer],a+' or '+b,a+' and '+b,462))
for fn,old,new in [('gc_content_latest','if duplicate:', 'if false:'),
                   ('gc_content_latest','i>q.first','i>=q.first'),
                   ('gc_content_latest','r.id==id and r.digest==digest','r.id==id or r.digest==digest'),
                   ('gc_content_latest','seed.id==id and seed.digest==digest','seed.id==id or seed.digest==digest'),
                   ('gc_content_take_due','r.tick>tick','r.tick>=tick'),
                   ('gc_content_take_due','q.first==q.end','false')]:
    faults.append(([fn],old,new,463))
faults.extend([
    (['gc_content_resource_sort'],'ids[i]==id','ids[i]!=id',464),
    (['gc_content_list_entry'],'return record_shape','return true',465),
    (['gc_content_eligible'],'b"a parameter record"','b"a record"',465),
    (['gc_content_eligible'],'b"a look row"','b"a row"',466),
])
faults.append((['gc_content_eligible'],'b"a row type"','b"row"',467))
faults.append((['gc_authoring_authored_list'],'tools.len<3 or role>6','tools.len<3 and role>6',459))
for old,new in [('part.count>entries.len/4','part.count>=entries.len/4'),
                ('r.size>bytes.len-r.name','r.size>=bytes.len-r.name'),
                ('part.decoded==part.count','part.decoded!=part.count'),
                ('if r.reader==GC_CONTENT_NONE','if false')]:
    faults.append((['gc_content_part_next'],old,new,468))
faults.append((['gc_content_scope'],'if mode==0:', 'if mode==2:',469))
faults.append((['gc_content_scope'],'if mode==1:', 'if false:',469))
for expr in ['x>as_u64(data.len)','y>as_u64(previous.len)']:
    faults.append((['gc_content_row_equal'],expr,expr.replace('>','>='),470))
for i,code in enumerate([121,*range(490,500)]):
    faults.append((['gc_content_refusal'],f'code=={code}:','false:',471+i))
faults.append((['gc_content_digest_text','gc_content_refusal'],'if nibble<10:', 'if nibble<=10:',481))
faults.append((['gc_content_digest_text'],'dst.len-pos<18','dst.len-pos<=18',482))
faults.extend([
    (['gc_content_argument_words'],'state.setup.value','state.current.value',483),
    (['gc_content_argument_words'],'state.current.value','state.setup.value',483),
    (['gc_content_argument_words'],'first.code!=0 or next.code!=0','first.code!=0 and next.code!=0',483),
    (['gc_content_hold_blob'],'claims!=4','claims!=3',484),
    (['gc_content_seal_blob','gc_content_blob_history'],'origin.setup.value','origin.current.value',485),
    (['gc_content_blob_history'],'setup:, current:)', 'setup: current, current:)',485),
    (['gc_content_owned_digest'],'take(cell.size)','take(0)',485),
])
faults.extend([
    (['gc_content_capture_args','gc_content_argument_words'],
     'not gc_args_admit(edit state:, edit rows:, now: 0, due: plan.due)', 'false',483),
    (['gc_content_hold_blob'],
     'not gc_payload_put(edit pool:, edit cells:, edit bytes:, edit root: live, value: data.take(data.len))','false',484),
    (['gc_content_hold_blob'],
     'not gc_payload_share(edit cells:, source: capture, edit dst: opened)','false',484),
    (['gc_content_hold_blob'],
     'not gc_payload_read(edit cells:, edit bytes:, root: fork, edit dst: data)','false',484),
])
ordinary='gc_content_ordinary'
faults.extend([
    ([ordinary],'game: GC_CONTENT_ORDINARY','game: 1',505),
    ([ordinary],'args: args.setup','args: GcQueuedArgs(tick: 0, value: next.ty, paused: false)',505),
    ([ordinary],'value: next.ty','value: first.ty',505),
    ([ordinary],'due: plan.due','due: 0',505),
    ([ordinary],'gc_calls_tick(edit state: calls, edit rows:, args: args.current)','1',505),
    ([ordinary],'blob[j]=as_u8(value)','blob[j]=0',505),
    ([ordinary],'if first.code!=0: return 3','if false: return 3',507),
    ([ordinary],'if next.code!=0: return 3','if false: return 3',507),
    ([ordinary],'if result!=1: return result','if result!=1: return 3',507),
    (['gc_content_setup_word'],'bits: origin.setup.value','bits: 0',508),
    (['gc_content_setup_word'],'if value.code!=0: return false','if false: return false',508),
])
registered='gc_content_registered'
faults.extend([
    ([registered],'gc_game_register_new(GC_CONTENT_ORDINARY)','gc_game_register_new(1)',509),
    ([registered], 'name:)', 'name: b"content")',509),
    ([registered], 'game: reg.game', 'game: 3',509),
    ([registered], 'settings[2]=lists.at(0).id', 'settings[2]=lists.at(1).id',509),
    ([registered], 'as_u64(reg.hz)', 'as_u64(reg.page_rows)',509),
    ([registered], 'as_u64(reg.page_rows)', 'as_u64(reg.hz)',510),
    ([registered], 'if n==4294967295: return 0','if false: return 0',510),
])
for expr in ['installed[i*4]!=item.id','installed[i*4+1]!=as_u64(item.columns)',
             'installed[i*4+2]!=as_u64(item.looks)','installed[i*4+3]!=as_u64(item.resources)']:
    faults.append(([registered],expr,'false',510))

# These use the separate stock command graph in oracle/reference.rs.
edge = 'gc_content_edge_case'
number = 'gc_content_number'
faults.extend([
    ([within, command, edge], 'x-x==0.0 and ', '', 511),  # A3
    ([command, edge], 'tag!=5 or flags==0 or b!=1', 'tag!=5 or b!=1', 521),  # A4
    ([number, command, edge], 'value>=2147483648', 'value>=2147483647', 527),  # A8
    ([number, command, edge], 'value>=2147483648', 'value>2147483648', 528),
    ([number, command, edge], 'value>=32768', 'value>=32767', 539),
    ([number, command, edge], 'value>=32768', 'value>32768', 540),
    ([number, command, edge], 'value>=128', 'value>=127', 543),
    ([number, command, edge], 'value>=128', 'value>128', 544),
    ([command, edge], 'tag!=5 or flags==0 or b!=1', 'tag!=5 or flags!=0 or b!=1', 524),
])

fragment='gc_content_fragment'
faults.extend([
    ([fragment], 'if code==121:', 'if false:', 563),
    ([fragment], 'plan[1]=id','plan[1]=0',564),
    ([fragment], 'plan[5]=a','plan[5]=b',566),
    ([fragment], 'code<=494','code<494',568),
    ([fragment], 'plan[7]=b','plan[7]=a',568),
    ([fragment], 'code==498 or code==499','code==499',572),
    ([fragment], 'if code==499:', 'if false:',573),
    ([fragment], 'code>499','code>500',574),
    ([fragment], 'code<490','code<489',574),
    ([fragment], 'pairs.len<8','pairs.len<=8',564),
])
faults.append((['gc_content_print'],'pos>dst.len','pos>=dst.len',575))

# Independent audit at aa4e82d684. M2 and M3 already run at 201 and 202.
# Keep the original f64 and nonnegative i8 cases alongside M1 and M6.
faults.extend([
    ([within, command, edge], 'x-x==0.0 and ', '', 511 + 5),  # M1
    ([within, command, edge], 'hi<0.0', 'hi<=0.0', 511 + 36),  # M5
    ([number, command, edge], 'value>=128', 'value>128', 511 + 40),  # M6
    ([command, edge], '>as_u64(members.len/2)', '>=as_u64(members.len/2)', 511 + 47),  # M8
    ([command, edge], 'limit=i+1\n\t\t\t\t\t\tbreak', 'limit=i+1', 511 + 43),  # M16
])

seeds = 'gc_content_seeds'
faults.extend([
    ([seeds], 'supplied: true', 'supplied: false', 576),
    ([seeds], 'root: i', 'root: count', 576),
    ([seeds], 'slot: row.slot', 'slot: i', 576),
    ([seeds], 'let other=count-1-j', 'let other=j', 576),
])

faults.extend([
    ([seeds], 'let other=count-1-j', 'let other=count-1+j', 576),
    (['gc_content_command_text'], 'stack[j]>=nodes.len/6', 'false', 575),
])

resource = 'gc_content_resource_info'
faults.extend([
    ([resource], 'if names.len<used:', 'if names.len<=used:', 578),
    ([resource], 'info[3]=about.form', 'info[3]=0', 578),
    ([resource], 'types[about.root.name+i]', 'types[4+i]', 578),
])

style = 'gc_content_style_rows'
look_error = 'gc_content_look_error'
faults.extend([
    ([style], 'n>keys.len-pos', 'n>=keys.len-pos', 579),
    ([style], 'rows[p+5]=as_u64(i)', 'rows[p+5]=0', 579),
    (['gc_content_style_read'], 'c.pos!=src.len', 'false', 579),
    ([look_error], 'tag=3', 'tag=1', 580),
    ([look_error], 'bits: b', 'bits: a', 582),
])

tracking = 'gc_content_record_look'
faults.extend([
    ([tracking], 'if bank.count==prior:', 'if false:', 590),
    ([tracking], 'if inside: return 1', 'if inside: return 2', 590),
    ([tracking], 'wake: false, faults:', 'wake: false, faults: 0', 590),
])
faults.append(([tracking], 'entries.len<3 or entries.len%3!=0',
               'entries.len<3 and entries.len%3!=0', 590))

restore = 'gc_content_restore_blob'
faults.extend([
    (['gc_content_start_budget'], 'source: as_u64(source)', 'source: 0', 591),
    ([restore], 'second.len!=0', 'false', 592),
    ([restore], 'item.digest=restored.item.digest', 'item.digest=0', 592),
    ([restore], 'dst[9]=live.session.work.resolutions', 'dst[9]=0', 592),
])

faults.extend([
    (['gc_content_build_intern'], 'item: as_u32(nodes[at+1])', 'item: 0', 596),
    (['gc_content_build_export'], 'line: as_u32(assets[at+6])', 'line: 0', 596),
    (['gc_content_description_shape'], 'codec: 1', 'codec: 0', 597),
    (['gc_content_checked_tools'], 'node:, path:, probe:', 'node: 0, path:, probe:', 597),
])

decode_style = 'gc_content_decode_style'
faults.extend([
    ([decode_style], 'value.row.first+1', 'value.row.first', 598),
    ([decode_style], 'name: row, key:', 'name: name, key:', 598),
    ([decode_style], 'wire[17]=3', 'wire[17]=4', 598),
])

faults.extend([
    (['gc_content_validate_bake'], 'listed:, description:', 'listed: false, description:', 599),
    (['gc_content_baked_scope'], 'game: 1', 'game: 0', 599),
    (['gc_content_baked_scope'], 'keys:, view:', 'keys:, view: false', 599),
])
