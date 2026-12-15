"""Small hand-built loans for private APIs. Tags come from the caller's
wire contract. No implementation source is read or interpolated here."""
from pathlib import Path
import struct,re,textwrap

def literal(data):
    return 'b"'+''.join('\\x%02x'%b for b in data)+'"'

def suite():
    tags={k:int(v) for k,v in re.findall(r'T_(\w+): u8 = (\d+);',Path('oracle/adapter/tags.rs').read_text())}
    result=[]
    def case(name,rows,body,space=0,output=0):
        data=bytearray([0])
        at=[]
        def add(parent,t,s,*children):
            start=len(data)
            at.append(start)
            text=s.encode()
            data.extend(struct.pack('<B6I',255 if t=='FILE' else tags[t],parent,0,0,1,len(text),1))
            data.extend(text)
            for child in children:add(start,*child)
            struct.pack_into('<I',data,start+5,len(data))
        add(0,'FILE','',*rows)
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
        if ca_same_lit(x:, a: @1, b: 0x80000000+@2): return false
        return ca_same_lit(x:, a: @1, b: 0x80000000+@4)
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
    return ''.join(result)
