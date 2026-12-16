"""Small hand-built loans for private APIs. Tags come from the caller's
wire contract. No implementation source is read or interpolated here."""
from pathlib import Path
import struct,re,textwrap

def literal(data):
    return 'b"'+''.join('\\x%02x'%b for b in data)+'"'

def suite():
    tags={k:int(v) for k,v in re.findall(r'T_(\w+): u8 = (\d+);',Path('oracle/adapter/tags.rs').read_text())}
    result=[]
    def case(name,rows,body,space=0,output=0,root=''):
        data=bytearray([0])
        at=[]
        def add(parent,t,s,*children):
            start=len(data)
            at.append(start)
            s,span,line,col=s if isinstance(s,tuple) else (s,0,1,1)
            text=s if isinstance(s,bytes) else s.encode()
            data.extend(struct.pack('<B6I',255 if t=='FILE' else tags[t],parent,0,span,line,len(text),col))
            data.extend(text)
            for child in children:add(start,*child)
            struct.pack_into('<I',data,start+5,len(data))
        add(0,'FILE',root,*rows)
        fields=['\npub fn test_'+name+'() -> bool:','  facets no_gc, fuel']
        if 'x:' in body or 'x.' in body:fields.append('  let x='+literal(data))
        if space:
            size=space if type(space)==int else len(data)+int(space)
            fields.append(f'  var w: FixedArray[u32, {size}]=fixed_new()')
        if output:fields.append(f'  var d: FixedArray[u8, {output}]=fixed_new()')
        body=re.sub(r'@(\d+)',lambda m:str(at[int(m[1])]),body)
        body=body.replace('W!','edit w: w.as_mut_slice()').replace('D!','edit d: d.as_mut_slice()').replace('W?','w: w.as_slice()')
        fields.append(textwrap.indent(textwrap.dedent(body).strip(),'  '))
        result.append('\n'.join(fields)+'\n')
    case('interface_full',[],'''
        w[0]=3
        if not ca_create(W!, c: 1, key: 1, decl: 1): return false
        if ca_create(W!, c: 2, key: 1, decl: 1): return false
        return ca_interface(x:, W?, c: 2, key: 1, t: 255)==0
    ''',13)
    case('empty_carrier',[],'''return ca_carried(x:, W!) and w[1]==3''',3)
    case('finite_set_storage',[('TYPE','string'),('TYPE','number'),('STR','abc')],'''
        w[23]=26
        if ca_typed(x:, W!, v: 1, ty: @1)!=4: return false
        if ca_typed(x:, W!, v: 1, ty: @2)!=1: return false
        let fruit=ca_literal_value(W!, item: @3)
        if fruit!=26: return false
        if ca_merge_values(x:, W!, a: fruit, b: 4)!=4: return false
        return ca_alloc(W!, n: 1)==0 and w[24]==1
    ''',28)
    case('distinct_literals',[('NUMBER','10'),('NUMBER','110'),('STR','10'),('NUMBER','-10')],'''
        if ca_same_lit(x:, a: 5, b: @1): return false
        if ca_same_lit(x:, a: @1, b: @3): return false
        if ca_same_lit(x:, a: @1, b: 20+@2): return false
        return ca_same_lit(x:, a: @1, b: 20+@4)
    ''')
    case('slot_spelling',[('MEMBER','field',('IDENT','owner#7')),('IDENT','owner@2')],'''
        if ca_path(x:, node: @1)!=@2: return false
        if ca_spelling(x:, node: @1, D!, pos: 0)!=11: return false
        if not d.as_slice().eq_at(0,b"owner.field"): return false
        return ca_spelling(x:, node: @3, D!, pos: 0)==5
    ''',0,30)
    case('slot_order',[('IDENT',v) for v in ['Z_A0a9z','0bad','bad:','bad/','abc','ab']],'''
        if not ca_identifier(x:, i: @1): return false
        if ca_identifier(x:, i: @2) or ca_identifier(x:, i: @3) or ca_identifier(x:, i: @4): return false
        return not ca_before(x:, a: @5, b: @6)
    ''')
    case('loop_bindings',[('LOOP','',('LIST','',('STR','a')),('BIND','row'),('BIND','idx'),('IDENT','idx'),('IDENT','row'),('NUMBER','idx'))],'''
        if ca_arg_type(x:, c: 1, arg: @6, D!, pos: 0)!=6: return false
        if not d.as_slice().eq_at(0,b"number"): return false
        if ca_arg_type(x:, c: 1, arg: @7, D!, pos: 0)!=6: return false
        return d.as_slice().eq_at(0,b"string")
    ''',0,20)
    case('type_constructor',[('LIST','',('IDENT','missing')),('EXPR','None'),('LIST','')],'''
        if ca_arg_type(x:, c: 1, arg: @1, D!, pos: 0)!=6: return false
        if not d.as_slice().eq_at(0,b"<type>"): return false
        if ca_arg_type(x:, c: 1, arg: @3, D!, pos: 0)!=6: return false
        return ca_arg_type(x:, c: 1, arg: @4, D!, pos: 0)==6
    ''',0,24)
    case('empty_tree_handles',[],'''
        if ca_parent(x:, i: 0)!=0 or ca_start(x:, i: 0)!=0 or ca_end(x:, i: 0)!=0: return false
        return ca_word(D!, p: 5, v: 0)==CA_FULL
    ''',0,4)
    case('memo_full',[],'''
        if not ca_begin(x:, W!): return false
        if ca_reused(x:, W!, def: 1, site: 0, field: 0, depth: 0)!=0: return false
        return ca_reused(x:, W!, def: 1, site: 0, field: 0, depth: 0)==CA_FULL
    ''','12')
    case('memo_item_full',[],'''
        if not ca_begin(x:, W!): return false
        w[x.len+4]=x.len+8
        w[x.len]=x.len+11
        return ca_reused(x:, W!, def: 1, site: 0, field: 0, depth: 0)==CA_FULL
    ''','15')
    case('memo_unchanged',[],'''
        if not ca_begin(x:, W!): return false
        w[x.len+4]=x.len+8
        w[x.len]=x.len+11
        if ca_reused(x:, W!, def: 1, site: 0, field: 0, depth: 0)!=0: return false
        return ca_reused(x:, W!, def: 1, site: 0, field: 0, depth: 0)==1
    ''','21')
    eq=lambda n:('EQ','',('IDENT','x'),('NUMBER',str(n)))
    case('conditional_scope',[eq(1),('AND','',eq(2),('IDENT','a')),('TERNARY','',eq(2),('IDENT','a'),('IDENT','b')),('OR','',eq(2),('IDENT','a'))],'''
        w[8]=@1
        if not ca_conditional(x:, W?, guard: 8, node: @8): return false
        if not ca_conditional(x:, W?, guard: 8, node: @13): return false
        if ca_conditional(x:, W?, guard: 8, node: @19): return false
        w[0]=@8
        return not ca_hidden(x:, W?, guard: 8, depth: 0)
    ''','12')
    case('join_same_write',[],'''
        w[3]=9
        w[4]=9
        w[6]=12
        w[7]=12
        w[9]=1
        w[12]=1
        if not ca_merge_history(x:, W!, h: 2, other: 5, mode: 2): return false
        return w[4]==9 and w[11]==0
    ''',16)
    case('diagnostic_identity',[],r'''
        let d=b"id\x00\x07\x00\x00\x00msg\x00\x00\x08\x00\x00\x00note\x00"
        if ca_seen(d:, start: 0, limit: d.len, at: 7, related: 9): return false
        if ca_seen(d:, start: 0, limit: d.len, at: 8, related: CA_FULL): return false
        return ca_seen(d:, start: 0, limit: d.len, at: 7, related: 8)
    ''')
    case('source_use',[('COMPONENT','App'),('COMPONENT','Child',('DERIVE','d',('NUMBER','1')),('ASSIGN','n',('IDENT','d'),('IDENT','z'))),('ROOT','',('DERIVE','d',('NUMBER','1')))],'''
        if ca_origin(x:, i: @4)!=@3: return false
        return ca_usage(x:, origin: @3, stmt: @5)==@6
    ''')
    case('settle_resets_derived',[('DERIVE','n',('NUMBER','1')),('STATE','n')],'''
        w[@1]=1
        w[@3]=2
        let ok=ca_settle(x:, c: 1, kind: CA_DERIVE, W!)
        return w[@1]==0 and w[@3]==2
    ''','0')
    case('clear_marks',[('DERIVE','n',('NUMBER','1'))],'''
        w[@1+5]=1
        let ok=ca_clear(x:, root: 1, offset: 5, W!)
        return w[@1+5]==0
    ''','0')
    case('ordered_derives',[('DERIVE','a',('IDENT','b')),('DERIVE','b',('STR','c')),('DERIVE','c',('NUMBER','1'))],'''
        if ca_order(x:, c: 1, W!)!=@3: return false
        return w[@3+7]==@1 and w[@1+7]==@5
    ''','0')
    case('prefix_modules',[('STATE','foo'),('MODULE','other'),('MODULE','foo'),('COMMAND','foo.bar')],'''
        if ca_module(x:, key: @4)!=@3: return false
        if ca_cap_name(x:, cap: @3, D!, p: 0)!=3: return false
        return d.as_slice().eq_at(0,b"foo")
    ''',0,8)
    case('origin_storage',[('APP','',('HTTP','https://a.test')),('STR','https://b.test')],'''
        if ca_http(x:, i: @2, D!, pos: 65)!=CA_FULL: return false
        if ca_normal(x:, i: @2, D!, pos: 65)!=CA_FULL: return false
        if ca_permitted(x:, app: @1, url: @3, size: 21, D!, pos: 64)!=CA_FULL: return false
        return ca_permitted(x:, app: @1, url: @3, size: 21, D!, pos: 0)==0
    ''',0,64)
    case('windows_variations',[],'''
        if ca_kept(x: b"Escape", key: 0, b: 6, m: 6, n: 2)!=0: return false
        if ca_kept(x: b"Delete", key: 0, b: 6, m: 2, n: 1)!=0: return false
        if ca_kept(x: b"z", key: 0, b: 1, m: 4, n: 1)!=0: return false
        if ca_plus(x: b"a", key: 0, b: 1): return false
        if not ca_plus(x: b"+", key: 0, b: 1): return false
        if ca_key(x: b"Ab", a: 0, b: 2)!=0: return false
        return ca_held(x: b"Meta++k", a: 0, key: 6, sibling: false, D!, pos: 0)==4
    ''',0,16)
    case('shortcut_suffix',[],'''
        if ca_finish_shortcut(x:, attr: 1, text: 1, W!, D!, start: 4, pos: 4)!=4: return false
        return ca_finish_shortcut(x:, attr: 1, text: 1, W!, D!, start: 0, pos: 5)==CA_FULL and w[2]==0
    ''',4,4)
    case('empty_number',[('NUMBER','')],'''
        return ca_float(x:, lit: @1, D!, pos: 0)==0
    ''',0,4)
    case('expanded_action',[('ACTION','run',('CALL','helper',('ARGS',''),('ASSIGN','y'))),('ACTION','helper',('ASSIGN','x'))],'''
        if ca_action(x:, c: 1, action: @1, suggest: false, W!)!=0: return false
        return w[1]==@4 and w[15]==2
    ''','64')
    case('empty_call',[('ACTION','run',('CALL','helper',('ARGS',''))),('ACTION','helper',('ASSIGN','y'))],'''
        if ca_action(x:, c: 1, action: @1, suggest: false, W!)!=0: return false
        return w[1]==@5
    ''','64')
    case('unresolved_expansion',[('ACTION','run',('CALL','missing',('ARGS','')))],'''
        if ca_action(x:, c: 1, action: @1, suggest: false, W!)!=0: return false
        return w[3]==0
    ''','32')
    case('clock_failure',[('TASK','start',('TIMER','a')),('TASK','tick',('TIMER','b')),('ACTION','a',('ASSIGN','x')),('ACTION','b',('ASSIGN','y'))],'''
        return ca_action(x:, c: 1, action: 0, suggest: false, W!)==CA_FULL
    ''','8')
    case('timer_order',[('MUTATION','done',('THEN','b')),('TASK','tick',('TIMER','a')),('ACTION','a',('ASSIGN','x')),('ACTION','b',('ASSIGN','x'))],'''
        if ca_action(x:, c: 1, action: 0, suggest: false, W!)!=0: return false
        return w[1]==@6 and w[15]==2
    ''','64')
    case('missing_timer',[('TASK','start',('TIMER','unknown'))],'''
        return ca_action(x:, c: 1, action: 0, suggest: false, W!)==0
    ''','0')
    case('unknown_operands',[('INVOKE','custom',('NUMBER','1')),('INVOKE','floor',('NUMBER','2'),('NUMBER','3')),('EXPR','other',('NUMBER','1'))],'''
        if ca_operands(x:, i: @1)!=0 or ca_operands(x:, i: @3)!=0: return false
        if ca_operands(x:, i: @6)!=0: return false
        w[@2]=2
        w[@4]=2
        if ca_apply(x:, c: 1, i: @1, W!)!=1: return false
        if ca_apply(x:, c: 1, i: @3, W!)!=1: return false
        return ca_apply(x:, c: 1, i: @6, W!)==1
    ''','0')
    case('list_contents',[('LIST','',('NUMBER','1')),('EXPR','match',('IDENT','a'),('NUMBER','1'),('NUMBER','2'))],'''
        w[23]=x.len
        w[@2]=2
        let result=ca_apply(x:, c: 1, i: @1, W!)
        if result<5 or w[result]!=33 or w[result+1]!=2: return false
        w[@5]=2
        w[@6]=2
        return ca_apply(x:, c: 1, i: @3, W!)==2
    ''','12')
    case('resource_advice',[('COMPONENT','App',('RESOURCE','feed'),('IDENT','feed'),('EXPR','feed'),('INVOKE','unresolved'),('EXPR','None',('NUMBER','1'))),('TYPE','App',('RESOURCE','number'))],'''
        if ca_arg_type(x:, c: @1, arg: @3, D!, pos: 0)!=6 or not d.as_slice().eq_at(0,b"number"): return false
        if ca_arg_type(x:, c: @1, arg: @4, D!, pos: 0)!=6 or not d.as_slice().eq_at(0,b"<type>"): return false
        if ca_arg_type(x:, c: @1, arg: @5, D!, pos: 0)!=6 or not d.as_slice().eq_at(0,b"<type>"): return false
        return ca_arg_type(x:, c: @1, arg: @6, D!, pos: 0)==6
    ''',0,32)
    case('call_only_reads',[('ACTION','run',('ASSIGN','x',('NUMBER','1')),('CALL','go',('ARGS','',('IDENT','x'))))],'''
        return not ca_later_read(x:, c: 1, a: @1)
    ''')
    case('arm_binding',[('ARM','',('BIND','x'),('IDENT','x')),('ACTION','',('BIND','x'),('IDENT','x'))],'''
        if ca_bound(x:, i: @3, stop: 1, mode: 2)!=@2: return false
        return ca_bound(x:, i: @6, stop: 1, mode: 2)==0
    ''')
    case('view_domains',[('VIEW','',('LETVIEW','',('NUMBER','1'),('BIND','a')),('LOOP','',('NUMBER','2'),('BIND','b')),('LOOP','',('LIST','',('STR','ok')),('BIND','c'),('BIND','index')))],'''
        w[23]=x.len
        let ok=ca_view_values(x:, c: 1, W!)
        if w[@4+21]<5 or w[@7+21]!=1: return false
        if w[@11+21]<5 or w[@12+21]!=2: return false
        return w[w[@11+21]+1]==@10
    ''','64')
    case('only_element_calls',[('ACTION','save',('PARAM','x')),('VIEW','',('USE','Other',('ATTR','press',('INVOKE','save',('NUMBER','1')))))],'''
        w[23]=x.len
        let ok=ca_view_values(x:, c: 1, W!)
        return w[@2+22]==0
    ''','20')
    for label,src in [('timer',('TASK','a',('TIMER','save'))),('module',('MODULE','a',('TARGET','save'))),('effect',('TARGET','save'))]:
        root=('ROOT','',('ACTION','save',('PARAM','x',('TYPE','string'))))
        rows=[root,src] if label=='module' else [(*root,src)]
        case('ambient_'+label,rows,'''
            if not ca_facts(x:, c: @1, W!): return false
            return w[@3+21]==4
        ''','256')
    case('settled_slots',[('STATE','n',('NUMBER','1')),('ACTION','go',('ASSIGN','n',('NUMBER','2')))],'''
        if not ca_facts(x:, c: 1, W!): return false
        return w[@3+22]==0 and w[@1+21]>=5
    ''','256')
    case('typed_event',[('ELT','iframe',('ATTR','navigate')),('ELT','input',('ATTR','beforeinput'))],'''
        if ca_control(x:, node: @1)!=1: return false
        if ca_record(x:, i: @2)!=21: return false
        return ca_record_name(D!, p: 0, r: 0)==0
    ''',0,24)
    case('ordinary_scalar',[],'''
        return not ca_escape_scalar(point: 0x4e00) and not ca_escape_scalar(point: 0x1f642)
    ''')
    case('short_type_table',[('COMPONENT','app')],'''
        return ca_type_tables(x:, D!)>0
    ''',0,180)
    for label,field in [('expanded','STATE'),('inject','INJECT')]:
        case('missing_'+label,[('COMPONENT','app'),('ROOT','app',(field,'x')),('TYPE','app')],'''
            return ca_type_tables(x:, D!)>0
        ''',0,180)
    case('action_prop_carry',[('COMPONENT','Child',('PROP','send')),('COMPONENT','App',('VIEW','',('USE','Child'))),('TYPE','Child',('PROP','action'))],'''
        if not ca_carried(x:, W!): return false
        return w[0]==13
    ''','0')
    case('last_component',[('COMPONENT','App',('VIEW',''))],'''
        if ca_controls(x:, c: @1, D!, pos: 0)!=0: return false
        return ca_arity(x:, W!, D!, pos: 0)==0
    ''','16',16)
    case('check_prefix',[('COMPONENT','App',('PROP','x'),('VIEW','',('ELT','button',('ATTR','press',('IDENT','bad'))))),('TYPE','App',('PROP','string')),('ROOT','App')],'''
        let n=ca_check_all(x:, W!, D!)
        if n==0 or n>512: return false
        let first=ca_check(x:, W!, edit d: d.as_mut_slice().take_mut(n))
        return first>0 and first<n
    ''','256',512)
    case('terminal_action',[('ACTION','go',('COMMAND','focus'))],'''
        w[23]=x.len
        if not ca_body_values(x:, c: 1, a: @1, W!): return false
        if ca_effect(x:, c: 1, W!, D!, pos: 0)==CA_FULL: return false
        if ca_sends(x:, c: 1, both: false, W!, D!, start: 0)!=0: return false
        return ca_read_after_assign(x:, W!, D!, start: 0)==0
    ''','120',160)
    case('gated_dependencies',[('TASK','a',('TIMER','go')),('ACTION','go',('ASSIGN','n')),('MUTATION','n',('THEN','other')),('ACTION','other',('ASSIGN','m')),('IDENT','m'),('DERIVE','d',('STR','z'))],'''
        w[@7+2]=1
        w[@9]=1
        if ca_writes(x:, c: 1, task: @1, W!): return false
        if w[@7+2]!=0: return false
        let change=ca_reads(x:, c: 1, root: @10, W!)
        return w[@11]==0
    ''','0')
    case('shallow_gate',[('RESOURCE','feed',('ARGS','',('ARG','',('INVOKE','performanceNow'))))],'''
        return ca_gates(x:, c: 1, W!, D!, pos: 0)==0
    ''','12',240)
    case('property_return',[('ROOT','',('DERIVE','a',('IDENT','b'),('IDENT','feed')),('DERIVE','b',('NUMBER','1')),('RESOURCE','feed')),('PROPERTY','',('HOLD','a'))],'''
        return ca_check_properties(x:, c: @1, W!, D!)>0
    ''','0',240)
    case('word_capacity',[],'''
        return ca_word(D!, p: 0, v: 17)==4 and d[0]==17
    ''',0,4)
    case('invalid_origin',[('STR','not-a-url')],'''
        if ca_http(x:, i: @1, D!, pos: 4)!=CA_FULL: return false
        return ca_normal(x:, i: @1, D!, pos: 4)==CA_FULL
    ''',0,4)
    case('separate_origin',[('APP','',('CAP','https://a.test'),('HTTP','https://a.test.other')),('STR','https://a.test.other')],'''
        if ca_permitted(x:, app: @1, url: @4, size: 21, D!, pos: 0)!=0: return false
        return ca_permitted(x:, app: @1, url: @4, size: 27, D!, pos: 0)==1
    ''',0,80)
    case('fresh_cap_table',[('APP','app'),('TASK','run')],'''
        w[0]=1
        return ca_require_cap(x:, app: @1, i: @2, cap: 9, W!, D!, pos: 0)>0
    ''',3,300)
    case('last_view',[('APP','app'),('ROOT','',('ACTION','go'),('VIEW',''))],'''
        return ca_capabilities(x:, W!, D!, pos: 0)==0
    ''','10',30)
    case('invoke_in_loop',[('LOOP','',('LIST','',('STR','hi')),('BIND','row'),('INVOKE','row'))],'''
        if ca_arg_type(x:, c: 1, arg: @5, D!, pos: 0)!=6: return false
        return d.as_slice().eq_at(0,b"<type>")
    ''',0,16)
    case('last_interface',[('TYPE','A',('PROP','action')),('COMPONENT','A',('PROP','f'),('VIEW',''))],'''
        return ca_arity(x:, W!, D!, pos: 0)==0
    ''','0',8)
    case('forwarding',[('ROOT','',('ACTION','go')),('COMPONENT','App',('PROVIDE','cb',('IDENT','go')),('VIEW','',('USE','Child'))),('COMPONENT','Child',('INJECT','cb'),('VIEW','')),('TYPE','Child',('PROP','action'))],'''
        if ca_arity(x:, W!, D!, pos: 0)!=0: return false
        return w[1]==w[0]+5
    ''','0',64)
    case('clock_independent',[('ARG','',('INVOKE','performanceNow'),('SCOPE','',('BIND','x'),('IDENT','x')))],'''
        let live=ca_live(x:, c: 1, root: @1, W!)
        return live and w[@5]==0
    ''','0')
    case('temporal_inputs',[('COMPONENT','A',('TASK','tick',('ARGS','',('ARG','',('INVOKE','performanceNow')))))],'''
        return ca_resource_clock_warnings(x:, W!, D!)==0
    ''','0',300)
    case('clock_observers',[('ROOT','',('TASK','a',('TIMER','save')),('ACTION','save',('PARAM','p'))),('MODULE','tools',('TIMER','save'))],'''
        if not ca_facts(x:, c: @1, W!): return false
        return w[@5+21]==1
    ''','64')
    case('focus_via_then',[('MUTATION','saved',('THEN','focus')),('ACTION','save',('SEND','saved')),('ACTION','focus',('COMMAND','focus'))],'''
        if ca_effect(x:, c: 1, W!, D!, pos: 0)==CA_FULL: return false
        return (w[12]&1)==1
    ''','96',180)
    case('write_annotation',[('AFTER','go'),('ACTION','go',('CAP','focus'),('WRITE','a')),('ALLOW','a')],'''
        return ca_check_only_writes(x:, W!, D!)==12 and d[9]==97
    ''','0',60)
    case('hold_retry',[('STATE','n',('NUMBER','1')),('HOLD','n',('WHOLE',''))],'''
        w[23]=x.len
        return ca_hold(x:, c: 1, line: @3, W!, D!, pos: 0)==CA_FULL
    ''','0',256)
    case('send_reason',[('ACTION','go',('SEND','n')),('STATE','n',('NUMBER','2')),('HOLD','n',('WHOLE',''))],'''
        w[23]=x.len
        w[@2+21]=1
        let n=ca_hold(x:, c: 1, line: @5, W!, D!, pos: 0)
        return n>15 and n<256 and d.as_slice().eq_at(7,b"send in ")
    ''','12',256)
    case('no_extra_pass',[('ROOT','',('TASK','a',('TIMER','go')),('ACTION','go',('ASSIGN','n')))],'''
        w[@2+2]=7
        if ca_gates(x:, c: @1, W!, D!, pos: 0)!=0: return false
        return w[@2+2]==7
    ''','8',16)
    case('missing_write_target',[('TASK','a',('TIMER','go')),('ACTION','go',('ASSIGN','n'))],'''
        if ca_writes(x:, c: 1, task: @1, W!): return false
        return w[2]==0
    ''','0')
    case('no_foreign_hold',[('COMPONENT','App',('WRITE','missing'))],'''
        return ca_check_properties(x:, c: 1, W!, D!)==0
    ''','0',24)
    def read(name,expr,wants,write=('NUMBER','2'),setup=''):
        case(name,[('ROOT','',('STATE','n'),('ACTION','go',('ASSIGN','n',write),('LET','t',expr)))],'''
            if not ca_begin(x:, W!): return false
            let h=w[x.len+1]
            if not ca_append_history(x:, W!, h:, node: @4, guard: 0): return false
            let stmt=ca_next(x:, i: @4)
            let expr=ca_child(x:, i: stmt)
            '''+setup+'''
            let n=ca_expr_reads(x:, c: @1, a: @3, stmt:, expr:, W!, D!, start: 0, pos: 0)
            return '''+wants,'128',1024)
    read('pending_status',('INVOKE','pending',('IDENT','n')),'n==0')
    update=('UPDATE','',('IDENT','n'),('NAMED','y',('NUMBER','1')))
    read('conditional_field',('MEMBER','x',('TERNARY','',('BOOL','true'),('IDENT','n'),('IDENT','n'))),'n==0',update)
    read('nonconditional_field',('MEMBER','x',('INVOKE','foo',('NUMBER','0'),('IDENT','n'))),'n>0 and n<1024',update)
    read('field_argument',('MEMBER','x',('INVOKE','foo',('IDENT','n'))),'n>0 and n<1024',update)
    case('terminal_read',[('ROOT','',('STATE','n'),('ACTION','go',('ASSIGN','n',('NUMBER','1')),('LET','a',('IDENT','n'))))],'''
        let n=ca_read_after_assign(x:, W!, D!, start: 0)
        return n>0 and n<1024
    ''','96',1024)
    case('cyclic_derive',[('ROOT','',('DERIVE','d',('IDENT','d')),('ACTION','run',('LET','a',('IDENT','d'))))],'''
        if not ca_begin(x:, W!): return false
        if ca_expr_reads(x:, c: @1, a: @4, stmt: @5, expr: @6, W!, D!, start: 0, pos: 0)!=0: return false
        return w[x.len]==x.len+12 and w[4]==@3 and w[5]==0
    ''','12',1024)
    case('stale_frames',[('ROOT','',('DERIVE','d',('NUMBER','2')),('ACTION','run',('LET','a',('IDENT','d'))))],'''
        if not ca_begin(x:, W!): return false
        w[5]=@2
        if ca_expr_reads(x:, c: @1, a: @4, stmt: @5, expr: @6, W!, D!, start: 0, pos: 0)!=0: return false
        return w[4]==@3
    ''','100',1024)
    case('previous_depth',[('ASSIGN','x'),eq(1),('AND','',eq(2),('IDENT','x'))],'''
        if not ca_begin(x:, W!): return false
        w[0]=@9
        w[4]=@2
        let h=w[x.len+1]
        if not ca_append_history(x:, W!, h:, node: @1, guard: 4): return false
        return ca_previous(x:, c: 1, a: 1, stmt: 1, read: @9, key: @9, field: 0, W?, depth: 0)==@1
    ''','64')
    case('terminal_double_send',[('MUTATION','m'),('ACTION','go',('SEND','m'),('SEND','m'))],'''
        let n=ca_twice(x:, a: @2, m: @1, i: @3, j: @4, D!, pos: 0)
        return n>0 and n<1024
    ''',0,1024)
    case('non_action_scope',[('MUTATION','m'),('VIEW','')],'''
        return ca_sends(x:, c: 1, both: true, W!, D!, start: 0)==0
    ''','0',32)
    case('cyclic_slots',[('DERIVE','d',('IDENT','d')),('VIEW','',('IDENT','d'))],'''
        let ok=ca_read_set(x:, c: 1, root: @3, scoped: true, W!)
        return w[11]==0 and w[@1+18]==1
    ''','0')
    def shortcut(key,tag='button'):
        return ('ELT',tag,('ATTR','aria-keyshortcuts',('STR',key)))
    case('no_text_shortcut',[('COMPONENT','A',('VIEW','',shortcut('Meta+j','text')))],'''
        return ca_shortcuts(x:, op: 14, W!, D!)==1 and d[0]==0
    ''','0',1)
    case('shortcut_after_view',[('COMPONENT','A',('VIEW','',('ELT','text')),shortcut('Meta+j'))],'''
        return ca_shortcuts(x:, op: 14, W!, D!)==1 and d[0]==0
    ''','0',1)
    case('shortcut_outer',[('COMPONENT','A',('VIEW','',('ELT','frame',shortcut('Meta+j'))))],'''
        return ca_shortcuts(x:, op: 14, W!, D!)==1 and d[0]==1
    ''','0',1)
    case('same_location_shortcuts',[('COMPONENT','A',('VIEW','',shortcut('Meta+j'))),('COMPONENT','B',('VIEW','',shortcut('Meta+k')))],'''
        let n=ca_shortcuts(x:, op: 15, W!, D!)
        return n>0 and n<2048 and w[3]==@4 and w[4]==@9
    ''','0',2048)
    case('unknown_surface',[('COMPONENT','App',('VIEW','',shortcut('j'))),('MODULE','Game',('ARG','KeyJ'))],'''
        return ca_shortcuts(x:, op: 16, W!, D!)==0
    ''','0',64)
    case('no_caller',[('COMPONENT','Child',('PROP','key'),('VIEW','',('ELT','button',('ATTR','aria-keyshortcuts',('IDENT','key'))))),('ROOT','',('USE','Child',('ATTR','key',('STR','Meta+j'))))],'''
        return ca_shortcuts(x:, op: 15, W!, D!)==0
    ''','0',64)
    case('view_boundary',[('COMPONENT','A',('VIEW','',('ELT','text')),('USE','Unknown'))],'''
        return ca_view(x:, c: @1, scoped: @1, D!, pos: 0)==0
    ''',0,256)
    case('unspellable_write',[('ROOT','',('STATE','n#1'),('ACTION','go',('ASSIGN','n#1'))),('SLOT','',('ROOT','')),('AFTER','go'),('ONLY','')],'''
        w[23]=x.len
        let n=ca_suggest_frame(x:, c: @1, kind: @7, line: @8, W!, D!, pos: 0)
        return n>0 and n<160 and w[22]==0
    ''','64',160)
    case('terminal_capability',[('APP','app'),('ROOT','',('VIEW',''),('ACTION','go',('COMMAND','copyText')))],'''
        let n=ca_capabilities(x:, W!, D!, pos: 0)
        return n>0 and n<256
    ''','16',256)
    case('component_capability_order',[('APP','app'),('ROOT','',('ACTION','go',('COMMAND','copyText')),('TASK','tick'))],'''
        let n=ca_capabilities(x:, W!, D!, pos: 0)
        return n>0 and n<480 and d.as_slice().eq_at(35,b"task")
    ''','16',480)
    case('two_ambient_edges',[('ROOT','',('ACTION','go')),('COMPONENT','App',('PROVIDE','cb',('IDENT','go')),('PROVIDE','other',('IDENT','go')),('VIEW','',('USE','Child'))),('COMPONENT','Child',('INJECT','other'),('INJECT','cb'),('VIEW','')),('TYPE','Child',('PROP','action'),('PROP','action'))],'''
        if ca_arity(x:, W!, D!, pos: 0)!=0: return false
        return w[1]==w[0]+10
    ''','0',256)
    case('second_edge_fails',[('ROOT','App',('ACTION','go')),('COMPONENT','App',('VIEW','',('USE','Child',('ATTR','a',('IDENT','go')),('ATTR','b',('IDENT','go'))))),('COMPONENT','Child',('PROP','a'),('PROP','b'),('VIEW','',('ELT','button',('ATTR','pan',('IDENT','b'))))),('TYPE','Child',('PROP','action'),('PROP','action')),('TYPE','App',('ACTION',''))],'''
        let n=ca_arity(x:, W!, D!, pos: 0)
        return n>0 and n<512
    ''','0',512)
    case('local_declaration',[('COMPONENT','A',('PROP',('cb',73,1,4)),('ATTR','pan'),('ATTR','press'))],'''
        w[0]=3
        if not ca_create(W!, c: @1, key: @2, decl: @2): return false
        w[2]=20
        if ca_require(x:, W!, id: 3, low: 0, high: 0, r: 0, l: @4, ld: @4, h: @4, hd: @4, edge: 0, D!, pos: 0)!=0: return false
        let n=ca_require(x:, W!, id: 3, low: 2, high: 2, r: 0, l: @3, ld: @3, h: @3, hd: @3, edge: 0, D!, pos: 0)
        if n==0 or n>512: return false
        let first=ca_skip_string(d: d.as_slice(), pos: 0, limit: n)
        let rest=ca_skip_string(d: d.as_slice(), pos: first+4, limit: n)
        return d.as_slice().read_u32_le(rest+1)==73
    ''',44,512)
    case('stop_at_first_component',[('COMPONENT','A',('TASK','tick')),('ROOT','A')],'''
        if ca_compute_footprints(x:, c: @3, W!, D!)!=CA_FULL: return false
        return w[12]==4
    ''','64',1)
    case('stop_before_clock',[('ROOT','A',('ACTION','go',('ASSIGN','n')))],'''
        if ca_compute_footprints(x:, c: @1, W!, D!)!=CA_FULL: return false
        return w[15]==1
    ''','64',16)
    case('stop_before_frame',[('ROOT','A',('ACTION','go',('ASSIGN','n')),('STATE','n',('NUMBER','1'))),('SLOT','',('ROOT','')),('PROPERTY','',('EXPR',''),('EXPR','')),('PROPERTY','',('AFTER','go'),('ONLY',''))],'''
        if ca_check_suggestions(x:, c: @1, W!, D!)!=CA_FULL: return false
        return w[15]==0
    ''','320',1)
    case('unrelated_clock',[('ROOT','',('TASK','tick',('TIMER','go'),('GATE','',('IDENT','n'))),('ACTION','go',('ASSIGN','n')))],'''
        if ca_gates(x:, c: @1, W!, D!, pos: 0)!=0: return false
        return w[@5]==0
    ''','0',64)
    case('queue_preserves_guard',[('MUTATION','x',('QUEUE','')),('ACTION','go',('IF','',eq(1),('ARM','',('SEND','x'))))],'''
        if ca_sends(x:, c: 1, both: false, W!, D!, start: 0)!=0: return false
        return w[w[x.len+1]]!=0
    ''','100',32)
    case('merge_write_guards',[('MUTATION','m'),('ACTION','go',('IF','',eq(1),('ARM','',('SEND','m'),('IF','',eq(2),('ARM','',('ASSIGN','x')),('ARM','')),('LET','a'))))],'''
        if ca_sends(x:, c: 1, both: true, W!, D!, start: 0)!=0: return false
        let head=w[w[x.len+1]+1]
        return head!=0 and w[head+2]==0
    ''','200',64)
    case('ordered_locations',[('COMPONENT','App',('VIEW','',('ELT','button',('ATTR',('aria-keyshortcuts',1,5,2),('STR','Meta+j'))),('ELT','button',('ATTR',('aria-keyshortcuts',2,3,9),('STR','Meta+k')))))],'''
        let n=ca_shortcuts(x:, op: 15, W!, D!)
        return n>0 and n<2048 and w[3]==@7 and w[4]==@4
    ''','0',2048)
    case('unmapped_shortcut',[('COMPONENT','App',('VIEW','',shortcut('UnknownKey'))),('ALLOW','Game',('ARG','Digit0'),('ARG','Digit\x00'))],'''
        return ca_shortcuts(x:, op: 16, W!, D!)==0
    ''','0',512)
    case('boolean_is_not_a_lexeme',[('VALUE','\0')],'''
        if ca_same_lit(x:, a: 5, b: @1): return false
        return not ca_same_lit(x:, a: @1, b: 6)
    ''')
    case('no_implicit_timer',[('APP','app',('TIMER','timers')),('ROOT','',('ACTION','timers',('PARAM','x')))],'''
        if not ca_facts(x:, c: @3, W!): return false
        return w[@5+21]==0
    ''','64')
    # Before publishing an origin the dependency rejects malformed UTF-8
    # with a tag and zero message bytes, even at the end of a loan.
    case('origin_invalid_utf8',[('STR',b'\xff')],'''
        if ca_http(x:, i: @1, D!, pos: 1)!=1: return false
        return ca_normal(x:, i: @1, D!, pos: 1)==1
    ''',0,1)
    case('missing_then_target',[('ACTION','run',('SEND','m')),('MUTATION','m',('THEN','lost'))],'''
        w[23]=x.len
        return ca_action(x:, c: 1, action: @1, suggest: true, W!)==@4
    ''','16')
    case('missing_scheduled_target',[('TASK','tick',('TIMER','lost'))],'''
        w[23]=x.len
        return ca_action(x:, c: 1, action: 0, suggest: true, W!)==@2
    ''','16')
    case('terminal_frame',[('ACTION','run',('LET','x'))],'''
        return ca_action(x:, c: 1, action: @1, suggest: false, W!)==0
    ''','3')
    case('empty_action_name',[('ACTION','',('ASSIGN','x'))],'''
        if ca_action(x:, c: 1, action: @1, suggest: false, W!)!=0: return false
        let n=ca_chain(x:, W?, start: w[@2+17], cycle: false, D!, pos: 0)
        return n==11 and d[0]==253 and d[1]==0 and d[2]==119 and d[8]==120 and d[9]==0 and d[10]==0
    ''','32',16)
    case('absent_fields',[],'''
        if ca_start(x:, i: 0)!=0 or ca_end(x:, i: 0)!=0: return false
        if ca_parent(x:, i: 0)!=0 or ca_span(x:, i: 0)!=0: return false
        if ca_line(x:, i: 0)!=1 or ca_col(x:, i: 0)!=1: return false
        return ca_len(x:, i: 0)==0 and ca_len(x:, i: 1)==5
    ''',root='Named')
    case('advice_member_length',[('COMPONENT','C'),('MEMBER','length',('STR','abc'))],'''
        if ca_arg_leaf(x:, c: @1, arg: @2, D!, pos: 0)!=6: return false
        return d.as_slice().eq_at(0,b"number")
    ''',output=12)
    case('advice_unbound',[('COMPONENT','C'),('IDENT','f'),('FUNCTION','f',('TYPE','bool'))],'''
        if ca_ident_type(x:, c: @1, key: @2)!=0: return false
        if ca_arg_leaf(x:, c: @1, arg: @2, D!, pos: 0)!=6: return false
        return d.as_slice().eq_at(0,b"<type>")
    ''',output=12)
    case('advice_computed_receiver',[('COMPONENT','C',('STATE','f')),('TYPE','C',('STATE','Pair')),('SHAPE','Pair',('FIELD','a',('TYPE','number'))),('MEMBER','a',('INVOKE','f'))],'''
        return ca_path_type(x:, c: @1, arg: @8)==0
    ''')
    case('advice_outside_loop',[('COMPONENT','C'),('LOOP','',('LIST','',('NUMBER','1')),('BIND','it'),('BIND','ix'),('IDENT','other'))],'''
        return ca_loop_type(x:, c: @1, arg: @7, D!, pos: 2)==2
    ''',output=12)
    case('advice_missing_signature',[('COMPONENT','C'),('ATTR','click',('INVOKE','go',('IDENT','x'))),('ACTION','go',('PARAM','longer'))],'''
        let a=ca_advice(x:, c: @1, i: @2, a: @5, sig: 0, r: 0, D!, pos: 0)
        let b=ca_advice(x:, c: @1, i: @2, a: 0, sig: 0, r: 0, D!, pos: 0)
        return a==b and a<256
    ''',output=256)
    case('literal_or_function',[('COMPONENT','C'),('FUNCTION','pick',('TYPE','Pair')),('SHAPE','Pair',('FIELD','length',('TYPE','string'))),('MEMBER','length',('STR','pick')),('MEMBER','length',('INVOKE','pick'))],'''
        if ca_path_type(x:, c: @1, arg: @7)!=0: return false
        if ca_path_type(x:, c: @1, arg: @9)!=@6: return false
        if ca_arg_leaf(x:, c: @1, arg: @7, D!, pos: 0)!=6: return false
        if not d.as_slice().eq_at(0,b"number"): return false
        if ca_arg_leaf(x:, c: @1, arg: @9, D!, pos: 0)!=6: return false
        return d.as_slice().eq_at(0,b"string")
    ''',output=6)
    case('typed_advice',[('TYPED','number[]',('LIST',''))],'''
        if ca_arg_type(x:, c: 1, arg: @1, D!, pos: 0)!=8: return false
        return d.as_slice().eq_at(0,b"number[]")
    ''',output=8)
    case('class_and_flips',[('NUMBER','2.5'),('STR','word'),('BOOL','false'),('BOOL','true')],'''
        if ca_lit(x:, i: @3)!=5 or ca_lit(x:, i: @4)!=6: return false
        w[23]=x.len
        let number=ca_literal_value(W!, item: @1)
        if ca_class(x:, W?, v: number)!=3: return false
        let neg=ca_negate(x:, W!, v: number)
        if ca_equal_value(x:, W?, left: neg, right: number): return false
        let twice=ca_negate(x:, W!, v: neg)
        if not ca_equal_value(x:, W?, left: twice, right: number): return false
        let text=ca_literal_value(W!, item: @2)
        let mix=ca_merge_values(x:, W!, a: number, b: text)
        return ca_class(x:, W?, v: mix)==1
    ''',space='40')
    # A true handle (6) is not a numeric row, even when the document's
    # low length byte at offset 6 equals the number tag (65).
    case('boolean_at_number_tag',[],'''
        return not ca_integer(x:, lit: 6)
    ''',root='\0'+'x'*38)
    case('list_no_space',[],'''
        w[23]=25
        if ca_list_value(W!, v: 2)!=1: return false
        return w[24]==1 and w[23]==25
    ''',space=26)
    case('literal_prefix_equality',[],'''
        w[5]=2
        w[6]=5
        w[7]=6
        w[8]=2
        w[9]=5
        w[10]=5
        if ca_equal_value(x:, W?, left: 5, right: 8): return false
        w[10]=6
        return ca_equal_value(x:, W?, left: 5, right: 8)
    ''',space=11)
    case('first_vector_slot',[],'''
        w[23]=26
        w[5]=1
        w[6]=5
        w[7]=1
        w[8]=6
        let pair=ca_merge_values(x:, W!, a: 5, b: 7)
        if pair!=26 or w[pair]!=2: return false
        w[5]=33
        w[6]=2
        w[7]=33
        w[8]=3
        let joined=ca_join_value(x:, W!, left: 7, right: 5)
        return joined>=5 and w[joined]==33 and w[joined+1]==3
    ''',space=40)
    return ''.join(result)
