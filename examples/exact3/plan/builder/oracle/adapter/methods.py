"""Generate typed boundary methods, using only the stock signatures.

Arguments cross as primitive words, text bytes and scalar slices. Nested
lists carry input lengths. IDs in the plan are allocated by the owner.
"""
from pathlib import Path
import re
from join import root

stores='b header pool tables cells capacity spans text index code bodies links bytes labels keys pending targets saved'.split()
record_fields={
    'SequencesRow':'name:str gated:bool gate:code keyed:bool key:code tracks:code bpm:code from:code count_in:code clock:code clock_out:code ended:opt',
    'ComponentSlotsRow':'def:id parent:opt arm:opt order:u32',
    'ComponentUsesRow':'def:id parent:opt arm:opt order:u32 args:range',
    'BindingsRow':'kind:BindingKind id:u32 expr:code written:bool',
    'Face':'source:text weight:u32 weight_max:u32 stretch_min:u32 stretch_max:u32 italic:bool',
}
def split(source):
    at=depth=0
    for i,c in enumerate(source+','):
        if c in '[(<': depth+=1
        if c in '])>': depth-=1
        if c==',' and depth==0:
            s=source[at:i].strip()
            if s: yield s
            at=i+1

def k_params(signature):
    names=[]
    for part in split(signature):
        name,_,ty=part.partition(': ')
        names.append(name.removeprefix('edit '))
        if ty:
            for n in names: yield n,ty,part.startswith('edit ')
            names=[]

def methods(rust):
    k='\n'.join(p.read_text() for p in (root/'builder').glob('*.lsrk'))
    methods=dict((m,(list(k_params(a)),t)) for m,a,t in
                 re.findall(r'(?m)^fn plan_builder_(\w+)\((.*?)\) -> (\w+):',k))
    signatures=re.findall(r'pub fn (\w+)\(([^{}]*)\)\s*(?:->\s*([^{}]+?))?\s*\{',rust)
    assert len(signatures)==92
    for m,args,result in signatures:
        if m in ('new','from_plan','finish','plan'): continue
        yield project(m,args,result,*methods[m])

def project(m,args,result,params,returns):
    signature=f'pub fn {m}({args.replace("mut row:", "row:")})'
    if result: signature+=' -> '+result
    signature=re.sub(r'\s+',' ',signature)
    rs=['let mut f = Frame::default();']
    ks=['facets no_gc, fuel','var pos: u32=0']
    inputs=['words: Slice[u64]','blob: Slice[u8]']
    send=['&f.words','&f.blob']
    bound={}
    # A tag in the high word distinguishes an explicitly invalid ID
    # during projection. Normal option values still use the wire ID.
    optional={}
    positions={
        'route':('ROUTES',{'parent':2}),
        'route_guard_full':('ROUTE_GUARDS',{'hold_slot':6}),
        'set_derive_unsettled':('DERIVES',{'owner':3}),
        'tool':('TOOLS',{'returns':7,'fails':8,'available':9}),
        'sequence':('SEQUENCES',{'row.ended':11}),
        'region':('REGIONS',{'parent':1,'arm':2}),
        'node':('NODES',{'parent':1,'arm':2,'surface':6}),
        'component_use':('COMPONENT_USES',{'row.parent':1,'row.arm':2}),
        'component_use_frame':('COMPONENT_USE_FRAMES',{'slot_arm':2}),
        'component_slot':('COMPONENT_SLOTS',{'row.parent':1,'row.arm':2}),
    }
    helpers=[]
    arenas={}
    def item(expr,cast):
        rs.append(f'f.words.push(({expr}) as u64);')
        name='w'+str(len(rs))
        ks.extend([f'let {name}=words[pos]','pos+=1'])
        return cast.replace('$',name)
    def packed(expr,first='offset'):
        return item(f'pair({expr}.{first},{expr}.len)','$')
    def string(expr,span=False):
        rs.append(f'f.bytes({expr}.as_bytes());')
        name='s'+str(len(rs))
        ks.extend([f'let {name}=plan_bridge_text(words[pos])','pos+=1'])
        if span: return name
        return f'blob.tail({name}.offset).take({name}.len)'
    def scalar(expr,ty):
        if ty=='code' or ty=='Code': return 'plan_bridge_code('+packed(expr)+')'
        if ty in ('range','ArgsRange','DerivesRange','SlotsRange','ActionsRange'):
            return 'plan_bridge_range('+packed(expr,'start')+')'
        if ty=='bool': return item(expr,'$!=0')
        if ty=='str': return item(expr+'.0','PlanStrId(index: as_u32($))')
        if ty=='text': return string(expr,True)
        if ty=='&str': return string(expr)
        if ty=='u8': return item(expr,'as_u8($)')
        if ty in ('u16','u32'): return item(expr,'as_u32($)')
        if ty=='id' or ty.endswith('Id'): return item(expr+'.0','as_u32($)')
        if ty=='opt' or ty.startswith('Option<') and ty.endswith('Id>'):
            raw=item(expr+'.map_or(u64::from(u32::MAX), |v| (1u64<<32)|u64::from(v.0))','$')
            optional[expr]=raw
            return 'as_u32('+raw+')'
        if ty in record_fields:
            fields=[]
            for pair in record_fields[ty].split():
                key,t=pair.split(':')
                src={'weight':'weight[0]','weight_max':'weight[1]','stretch_min':'stretch[0]','stretch_max':'stretch[1]'}.get(key,key)
                fields.append(key+': '+scalar(expr+'.'+src,t))
            return 'Plan'+ty+'('+', '.join(fields)+')'
        if ty.endswith(('Mode','Kind','Presentation','Policy')):
            return item(expr,'Plan'+ty+'(wire: as_u8($))')
        raise ValueError((m,expr,ty))

    def arena(name,kind):
        if name not in bound:
            bound[name]='arr_'+name
            arenas[bound[name]]=kind
            ks.append('var arr_'+name+': Arena['+kind+']=arena_new(0)')
        return bound[name]
    def push(name,expr):
        ks.append(f'if not {name}.push({expr}): return 4294967295')
    def array(expr,pattern,fn):
        count=item('('+expr+').len()','as_u32($)')
        start=len(ks)
        rs.append('for '+pattern+' in '+expr+' {')
        fn()
        rs.append('}')
        # Keep each cursor loop small enough for Lean to track independently.
        body='\n'.join('\t\t'+line for line in ks[start:])
        helper=f'plan_bridge_read_{m}_{start}'
        arrays=[a for a in arenas if re.search(r'\b'+a+r'\b',body)]
        signature=''.join(f', edit {a}: Arena[{arenas[a]}]' for a in arrays)
        edits=''.join(', edit '+a+':' for a in arrays)
        helpers.append(f'''
fn {helper}(words: Slice[u64], blob: Slice[u8], at, count: u32{signature}) -> u32:
	facets no_gc, fuel
	var pos=at
	for i in 0..<count:
{body}
	return pos
''')
        ks[start:]=[f'pos={helper}(words:, blob:, at: pos, count: {count}{edits})',
                    'if pos==PLAN_NONE: return 4294967295']
    def codes(expr):
        dst=arena('exprs','PlanCode')
        array(expr,'c',lambda:push(dst,scalar('c','Code')))
    def bindings(expr):
        dst=arena('items','PlanBindingsRow')
        array(expr,'binding',lambda:push(dst,scalar('binding','BindingsRow')))
    def val(expr):
        arena('slots','PlanValuesSlot')
        arena('values','PlanValue')
        rs.append('f.bytes(&'+expr+'.to_bytes());')
        u='v'+str(len(rs))
        ks.extend([f'let span{u}=plan_bridge_text(words[pos])','pos+=1',
           f'var r{u}=plan_reader_new()',
           f'let {u}=plan_value_from_bytes(edit slots: arr_slots, edit cells: arr_values, edit r: r{u}, data: blob.tail(span{u}.offset).take(span{u}.len))',
           f'if plan_sticky_failed(r{u}): return 4294967295'])
        if m=='data': bound['cells']='arr_values'
        return u
    def scalar_slice(name,expr,ty='u32'):
        inputs.append(f'in_{name}: Slice[{ty}]')
        send.append(expr)
        bound[name]='in_'+name

    for raw in split(args):
        if 'self' in raw: continue
        name,ty=raw.removeprefix('mut ').split(': ',1)
        if name=='interface':
            bound.update(extension=string('interface.0'),package=string('interface.1'))
        elif name.startswith('['):
            for component in split(name[1:-1]):
                bound[component]=scalar(component,ty[1:].split(';')[0])
        elif ty=='Asm':
            rs.append('f.bytes(&asm.finish());')
            ks.extend(['let span=plan_bridge_text(words[pos])','pos+=1',
                       'var assembled: Arena[u8]=arena_new(0)',
                       'if not plan_writer_bytes(edit dst: assembled, b: blob.tail(span.offset).take(span.len)): return 4294967295'])
            bound['body']='assembled'
        elif ty=='Option<std::num::NonZeroU32>':
            bound[name]=item(name+'.map_or(0, |v| v.get())','as_u32($)')
        elif ty=='TypeKind': bound[name]=item(name,'as_u8($)')
        elif ty=='Option<Code>':
            bound[{'gate':'gated','key':'keyed'}[name]]=item(name+'.is_some()','$!=0')
            bound[name]='plan_bridge_code('+item(name+'.map_or(0, |v| pair(v.offset,v.len))','$')+')'
        elif ty=='&Value': bound['v']=val(name)
        elif ty=='Option<&Value>':
            bound['has_initial']=item(name+'.is_some()','$!=0')
            bound['v']=val('initial.unwrap_or(&Value::Unit)')
        elif ty=='&[Value]':
            arena('slots','PlanValuesSlot')
            arena('values','PlanValue')
            dst=arena('args','PlanValue')
            array(name,'v',lambda:push(dst,val('v')))
        elif ty=='&[Code]': codes(name)
        elif ty=='&[u32]': scalar_slice(name,name)
        elif ty in ('&[ResourcesId]','&[TypesId]','&[SlotsId]'):
            scalar_slice(name,'&'+name+'.iter().map(|v|v.0).collect::<Vec<_>>()')
        elif name=='members':
            scalar_slice(name,'&members.iter().map(|(k,f)|pair(*k as u32 | ((f.is_some() as u32)<<8),f.map_or(u32::MAX,|id|id.0))).collect::<Vec<_>>()','u64')
        elif name=='faces':
            dst=arena('faces','PlanFace')
            bound['data']='blob'
            array(name,'face',lambda:push(dst,scalar('face','Face')))
        elif name=='bindings': bindings(name)
        elif name in ('looks','handlers','actions') and ty.startswith('&['):
            if name=='looks':
                arena('items','PlanBindingsRow')
                dst=arena('looks','PlanLooksRow')
                def look():
                    state=scalar('*st','u8')
                    ks.append('let first=arr_items.len')
                    bindings('items')
                    push(dst,'PlanLooksRow(node: 0, state: '+state+', bindings: PlanRange(start: first, len: arr_items.len-first))')
                array(name,'(st,items)',look)
            else:
                handler=name=='handlers'
                arena('exprs','PlanCode')
                dst=arena('events' if handler else 'actions','PlanHandlersRow' if handler else 'PlanComponentUseActionsRow')
                def action():
                    if handler: event=scalar('*ev','EventKind')
                    target=scalar('target','id')
                    ks.append('let first=arr_exprs.len')
                    codes('*parts')
                    field=f'PlanHandlersRow(event: {event}, action: {target}, args: ' if handler else f'PlanComponentUseActionsRow(target: {target}, curried: '
                    push(dst,field+'PlanRange(start: first, len: arr_exprs.len-first))')
                array(name,'(ev,target,parts)' if handler else '(target,parts)',action)
        elif ty.startswith('&['):
            key={'axis':'values','theme_token':'slices','locale':'pairs'}.get(m,'pairs' if name=='headers' else 'names')
            dst=arena(key,'PlanText')
            if ty=='&[(&str, &str)]':
                def texts():
                    push(dst,string('key',True))
                    push(dst,string('value',True))
                array(name,'(key,value)',texts)
            elif ty in ('&[(&str, TypesId)]','&[(&str, Code)]'):
                if m=='record': arena('types','u32')
                if m=='action': scalar_slice('types','&params.iter().map(|v|v.1.0).collect::<Vec<_>>()')
                if m=='surface': arena('exprs','PlanCode')
                def named():
                    push(dst,string('key',True))
                    if m=='record': push('arr_types',scalar('v','id'))
                    if m=='surface': push('arr_exprs',scalar('v','Code'))
                array(name,'(key,_)' if m=='action' else '(key,v)',named)
            else:
                assert ty in ('&[String]','&[&str]'),(m,ty)
                array(name,'s',lambda:push(dst,string('s',True)))
            bound['data']='blob'
        else:
            key={'timer':'id','mutation':'id','row':'row' if m=='component_use' else 'value'}.get(name,name)
            bound[key]=scalar(name,ty)
    if m=='region':
        ks.append('var range=PlanRange(start: 0, len: 0)')
        bound['arms']='range'
    actual=[]
    for key,ty,edit in params:
        valname=bound.get(key,key if key in stores else None)
        assert valname,(m,key,ty,bound)
        actual.append(('edit ' if edit else '')+key+':'+(' '+valname if valname!=key else ''))
    ks.append('if pos!=words.len: return 4294967295')
    if m in ('set_router','set_locale','set_format'): ks.append('var header=headers.at(0)')
    ks.append('let answer=plan_builder_'+m+'('+', '.join(actual)+')')
    if m in ('set_router','set_locale','set_format'):
        bit={'set_router':1,'set_locale':2,'set_format':4}[m]
        ks.extend(['headers[0]=header',f'header_mask=header_mask|{bit}'])
    if optional or m in positions:
        table,number=positions[m]
        assert set(optional)==set(number),(m,optional,number)
        row=bound['id'] if m=='set_derive_unsettled' else 'answer'
        for key,word in optional.items():
            ks.append(f'if {word}==PLAN_BUILDER_INVALID_ID:')
            ks.append(f'\tif not plan_builder_present(tables:, edit cells:, id: PLAN_TABLE_{table}, row: {row}, field: {number[key]}): return 4294967295')
    if m=='region': ks.append('return plan_builder_pair(first: answer, second: range.start)')
    elif returns=='bool': ks.extend(['if not answer: return 4294967295','return 0'])
    elif returns=='PlanRange': ks.append('return plan_builder_range(answer)')
    elif returns in ['PlanCode','PlanBytes']: ks.append('return plan_builder_pair(first: answer.offset, second: answer.len)')
    else:
        assert returns=='u32',returns
        ks.append('return as_u64(answer)')
    if m!='no_data': rs.append('self.view.take();')
    rs.append('let answer=self.session.borrow_mut().make_'+m+'(0,'+', '.join(send)+').unwrap();')
    rs.append('let lo=answer as u32;')
    rs.append('assert_ne!(lo, u32::MAX, "K builder '+m+' refused");')
    if result in ('Code','Bytes'): rs.append(result+'{offset:lo,len:(answer>>32) as u32}')
    elif result=='ArgsRange': rs.append('ArgsRange{start:lo,len:(answer>>32) as u32}')
    elif m=='region': rs.append('(RegionsId(lo),(0..arm_count).map(|i| ArmsId((answer>>32) as u32+i)).collect())')
    elif result:
        assert result.endswith('Id'),(m,result)
        rs.append(result+'(lo)')
    if not any('f.bytes(' in l or 'f.words.push(' in l for l in rs):
        rs[0]='let f = Frame::default();'
    rust_body=signature+' {\n'+'\n'.join(rs)+'\n}\n'
    k_body='\n\tfn make_'+m+'('+', '.join(inputs)+') -> u64:\n'+'\n'.join('\t\t'+l for l in ks)+'\n'
    return rust_body,k_body,"".join(helpers)
