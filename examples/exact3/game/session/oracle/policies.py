"""Extract private decisions at the Rust provider boundaries."""
from pathlib import Path as P
import re
import floats

def seed_test(seeds):
    code='pub fn test_gs_seed_tags() -> bool:\n'
    for i,name in enumerate(seeds):
        symbol=re.sub('([a-z])([A-Z])',r'\1_\2',name).upper()
        code+=f'\tif GS_SEED_{symbol}!={i}: return false\n'
    return code+'\treturn true\n'

def with_content(src,w):
    """Session::with_content from lib.rs, with core's content as a parameter."""
    lib=(src/'lib.rs').read_text()
    source_line='        let source = self.sim().and_then(Sim::content).unwrap_or_default();\n'
    a=lib.index('        let mut with = data::Writer::new();')
    content=lib[a:lib.index('\n    }\n',a)]
    assert content.count(source_line)==1
    code='fn with_content(save:&[u8],source:exact_game_core::Content)->Vec<u8>{use exact_game_core::data;\n'+content.replace(source_line,'')+'}\n'
    (w/'with_content.rs').write_text(code)
    return code

def harvest(src,w):
    def file(name):
        return (src/(name+'.rs')).read_text()
    def span(text,start,end):
        a=text.index(start)
        return text[a:text.index(end,a)]
    def body(text,start):
        return span(text,start,'\n'+' '*(len(start)-len(start.lstrip()))+'}')+'\n}\n'
    level(src,w)
    live=file('live')
    frame=span(live[live.index('    pub fn frame('):],'if !(0.0..=1.0)', '            #[cfg(debug_assertions)]')
    report=span(live[live.index('    fn report_of('):],'if !(0.0..=1.0)', '        let (renderer, sim)')
    (w/'live.rs').write_text('fn frame(s:&Live,phase:f32)->Result<u32,u32>{'+frame+'Ok(if phase<0.{3}else{1})}\nfn check_report(phase:f32)->Result<u32,u32>{'+report+'Ok(2)}\n')
    (w/'supplied.rs').write_text(body(file('origin'),'pub(crate) fn supplied('))
    views=file('views')
    code=body(views,'fn validate_safe_area(')
    code+=body(file('hosted/native'),'fn supported(')
    code+=body(file('origin'),'fn split_supplied_blob(')
    code+='impl Keys {\n'+file('keys').split('Session<V> {')[1].rsplit('}',1)[0]+'}\n'
    seeds=re.findall(r'^    (\w+),$',file('seed'),re.M)
    assert seed_test(seeds)==P('oracle/seed.lsrk').read_text()
    code+='const SEEDS:&[Seed]=&['+','.join('Seed::'+x for x in seeds)+'];\n'
    # Keep the expressions unchanged. Fixtures supply only the fields they read.
    arrive=file('arrive')
    code+='fn open(a:Gate,renderer:Gate,copied:bool)->bool{'+span(arrive,'a.written &&',' {')+'}\n'
    code+='fn bound(a:Gate,ignored:bool)->u32{'+span(arrive,'[a.bound, BOUND]', ';')+'}\n'
    lib=file('lib')
    code+='fn rebuild(s:&mut World,generation:u32)->Result<bool,u32>{'+span(lib,'if generation <= s.generation','            rebuild(s.renderer')+'Ok(s.pending.is_empty())}\n'
    code+=with_content(src,w)
    code+='fn reopen(s:&mut World){'+span(lib,'s.arriving |= s.arrive.is_some()', '            Ok(())')+'}\n'
    # Identical page and transaction bodies. Adapt the fixture's type names
    # and widen the native refusal into its public String result.
    driver=body(file('hosted/native'),'    pub fn rebuild_for(').replace('crate::Renderer','Renderer').replace('generation, rebuild)?','generation, rebuild).map_err(|e|e.to_string())?')
    (w/'rebuild.rs').write_text('impl World {\n'+body(lib,'    pub(crate) fn rebuild_inner(')+body(file('hosted'),'    pub fn rebuild(')+driver+'}\n')
    pubs=file('publications')
    (w/'publication.rs').write_text('impl Reader {\n'+body(pubs,'    fn accept(')+body(pubs,'    pub fn retained(')+'}\n')
    code+='impl History{\n'+body(pubs,'    fn history(')+'}\n'
    code+='fn changed(reset:bool,held:Value,value:Value)->bool{!('+span(pubs,'!reset && held.born()', ' {')+')}\n'
    tape=file('tape')
    (w/'attachment.rs').write_text('impl Host {\n'+body(tape,'    pub fn tape(')+body(tape,'    pub fn untape(')+'}\n')
    code+='impl World{fn queue(&self,p:Move,next:bool)->u32{'+span(tape,'let holds = self.taped','            let anchor')+'return 1;} '+span(tape,'if next && self.seeded','            self.commit')+'return 2;} 3}\n'
    code+='fn retry(&self,queued:Result<(),()>)->bool{'+span(tape,'queued.is_err() &&',' {')+'}\n'
    code+='fn commit(&mut self)->bool{!('+span(tape,'self.sim_mut().is_paused() &&',' {')+')}\n}\n'
    reload=file('reload')
    code+='fn reconcile(event:InputEvent,still_held:&[(Player,String)])->u32{loop{'+span(reload,'let kind = match event.kind','                s.queue(').replace('continue','return 0')+'return match kind{InputKind::Released(_)=>1,InputKind::Axis(..)=>2,_=>3}}}\n'
    report=file('report')
    # Select the wasm body as a second callable Rust oracle on native.
    native,wasm=report.split('#[cfg(all(target_arch = "wasm32", not(debug_assertions)))]')
    (w/'colours.rs').write_text(native.replace('use exact_game_render_core::LookReport;', '')+
        wasm.split('#[cfg(test)]')[0].replace('fn bytes(', 'fn binary('))
    code+='fn paint(width:u32,height:u32,p:&Rect,painted:&mut [([u8;4],f32)])->f32{'+span(report,'let [left, top, right, bottom]', '        if let Some(entry)')+span(report,'let x0 =','\n    }\n    for (rgba')+'perimeter}\n'
    (w/'decisions.rs').write_text(code)
    (w/'policies.rs').write_bytes(P('oracle/policies.rs').read_bytes())

def replay(op,args):
    if op=='pending':
        value,error,initial,previous,now,sampled,playing=args
        return op,f'''	let p=gs_pending(pending: {initial}, previous: {previous}, now: {now}, sampled: {sampled}, playing: {playing})
	return p.error=={error} and p.value=={value}
'''
    if op=='level_limit':
        pos,start,delta,valid,status,after,elapsed=args
        return op,f'''	var level=GsLevel(elapsed: {start}, position: {pos}, phase: 0)
	var msgs: FixedArray[u64, 2]=fixed_new()
	var splits: FixedArray[u64, 1]=fixed_new()
	msgs[0]={1 if valid=="true" else 7}
	msgs[1]={delta}
	if gs_tick(edit level:, messages: msgs.as_slice(), edit splits: splits.as_mut_slice())!={status}: return false
	return level.position=={after} and level.elapsed=={elapsed}
'''
    if op=='colours':return op,colour_test(args)
    if op=='level':return op,test_level(args)
    if op=='key_request':
        which,made,recording,value,msg=args
        message=bytes.fromhex(msg[1:])
        encoded=''.join('\\x%02x'%b for b in message)
        n=len(message)
        test=f'''	facets fuel
	let action=gs_key_request(op: {which}, made: {made}, recording: {recording})
	if action!={value}: return false
	var dst: FixedArray[u8, {max(1,n)}]=fixed_new()
	if gs_key_message(action: action&255, edit dst: dst.as_mut_slice())!={n}: return false
	return dst.as_slice().eq_at(0, b"{encoded}")
'''
        return op,test
    if op=='rebuild_trace':
        n,count,native,fail,early,forget,arriving,shelved,leave,refusal,final,cleared,gate,*trace=args
        code=f'''	var state=gs_rebuild_start(held: 17, generation: {n}, views: {count}, native: {native}, early: {early}, forget: {forget}, arriving: {arriving}, shelved: {shelved}, leave_open: {leave})
	var generation: u32=17
	var pending=true
	var opened={arriving}
'''
        def check(tag):
            return f'\tif state.effect!={tag}: return false\n'
        def finish(failed='false'):
            return f'\tif gs_rebuild_done(edit state:, refused: {failed})!=state.effect: return false\n'
        def publish(tag):
            return check(tag)+'\tgeneration=state.generation\n\tpending=false\n'+finish()
        if not trace:
            code+=check(0)
        else:
            if early=='true':code+=publish(1)
            driver,g,*trace=trace
            code+=check(driver)+f'\tif state.generation!={g}: return false\n'+finish(fail)
            if refusal=='true':
                code+=check(9)
                assert not trace
            else:
                code+=publish(4)
                while trace:
                    tag=trace.pop(0)
                    code+=check(tag)
                    if tag=='6':code+=f'\tif state.at!={trace.pop(0)}: return false\n'
                    code+=finish()
                code+=check(8)+'\topened=state.gate!=0\n'
        return op,code+f'\treturn generation=={final} and pending!={cleared} and opened=={gate}\n'
    if op=='publication':
        stated,found,changed,at,count,expected,n,size=args
        double=int(size)-int(n)*2
        code=f'''	let action=gs_publication_edit(stated: {stated}, found: {found}, changed: {changed}, at: {at}, count: {count})
	if action!={expected}: return false
	var sizes: FixedArray[u64, 4]=fixed_new()
	for i in 0..<{n}: sizes[i]=2
'''
        if double:code+=f'\tsizes[{at}]=3\n'
        return op,code+f'\treturn gs_retained(sizes.as_slice().take({n}))=={size}\n'
    if op=='content':
        raw,tag,at,*rows=args
        def literal(s):return 'b"'+''.join('\\x'+s[i:i+2] for i in range(1,len(s),2))+'"'
        code=f'\tlet bytes={literal(raw)}\n\tvar r=gs_content_row(bytes:, start: 0, remaining: 0, initial: true)\n'
        for key,b in zip(rows[::2],rows[1::2]):
            code+=f'\tif r.tag!=4 or r.key!={key} or r.end-r.first!={len(b)//2} or not bytes.eq_at(r.first, {literal(b)}): return false\n'
            code+='\tr=gs_content_row(bytes:, start: r.end, remaining: r.left, initial: false)\n'
        if tag!='0':
            code+='\tfor i in 0..<2:\n\t\tif r.tag==4: r=gs_content_row(bytes:, start: r.end, remaining: r.left, initial: false)\n'
            code+=f'\treturn r.tag=={tag} and r.at=={at}\n'
        else:code+=f'\treturn r.tag==0 and r.end=={at} and r.left==0\n'
        return op,code
    if op=='attach':
        old,early,blind,failed,supplying,keep,attach_failed,status,present,supplied,cleared,*effects=args
        if cleared=='true':effects.append('6')
        effects.append(status)
        code='\tvar action: u32=0\n'
        prev='0'
        for action in effects:
            err=failed if prev=='3' else attach_failed if prev=='4' else 'false'
            gives=supplying if prev=='3' and failed=='false' else 'false'
            code+=f'\taction=gs_attach(completed: action, old: {old}, early: {early}, blind: {blind}, failed: {err}, supplying: {gives}, keep: {keep})\n\tif action!={action}: return false\n'
            prev=action
        code+=f'\tif ((action==7) or (action==5 and {old}))!={present}: return false\n\treturn (action==7 and {supplying})=={supplied}\n'
        return op,code
    if op=='check':
        name,v,*args=args
        src='\n'.join(P(f).read_text() for f in P('join').read_text().split() if 'vendor/' not in f)
        sig=src.split('pub fn gs_'+name+'(',1)[1].split(')')[0]
        params=[e.split(':')[0].strip() for e in sig.split(',')]
        def expr(x):
            if x.startswith('f:'):return 'f32_from_bits('+x[2:]+')'
            if x.startswith('b:'):return 'b"'+x[2:]+'"'
            return x
        assert len(params)==len(args),(params,args)
        call=', '.join(f'{p}: {expr(x)}' for p,x in zip(params,args))
        return name,f'\treturn gs_{name}({call})=={v}\n'
    if op=='withcontent':
        def lit(x):
            return 'b"'+''.join('\\x'+x[i:i+2] for i in range(1,len(x),2))+'"'
        save,n,*rest=args
        n=int(n)
        rows,out=rest[:-1],rest[-1]
        assert len(rows)==2*n
        m=max(n,1)
        code=f'\tvar digests: FixedArray[u64, {m}]=fixed_new()\n\tvar ends: FixedArray[u32, {m}]=fixed_new()\n'
        end=0
        for i,(d,b) in enumerate(zip(rows[::2],rows[1::2])):
            end+=len(b)//2
            code+=f'\tdigests[{i}]={d}\n\tends[{i}]={end}\n'
        payload='x'+''.join(b[1:] for b in rows[1::2])
        size=len(out)//2
        code+=f'\tlet payload={lit(payload)}\n\tlet save={lit(save)}\n'
        code+=f'\tif gs_with_content_size(save: save.len, rows: {n}, payload: payload.len)!={size}: return false\n'
        code+=f'\tvar dst: FixedArray[u8, {size}]=fixed_new()\n'
        code+=f'\tif not gs_with_content(save:, digests: digests.as_slice().take({n}), ends: ends.as_slice().take({n}), payload:, edit dst: dst.as_mut_slice()): return false\n'
        code+=f'\treturn dst.as_slice().eq_at(0, {lit(out)})\n'
        return op,code
    if op in ['splitblob','refusal']:
        def lit(x):
            return 'b"'+''.join('\\x'+x[i:i+2] for i in range(1,len(x),2))+'"'
        if op=='splitblob':
            b,v=args
            return op,f'\treturn gs_split_blob({lit(b)})=={v}\n'
        c,s,v=map(lit,args)
        n=len(args[2])//2
        return op,(f'\tvar b: FixedArray[u8, {n}]=fixed_new()\n'
                   f'\tif gs_refusal(code: {c}, sentence: {s}, edit dst: b.as_mut_slice())!={n}: return false\n'
                   f'\treturn b.as_slice().eq_at(0, {v})\n')
    if op=='edge':
        x,limit,out=args
        return op,f'\treturn gs_edge(x: f32_from_bits({x}), limit: {limit})=={out}\n'
    if op=='paint':
        a='\tvar plane: FixedArray[u64, 12]=fixed_new()\n'
        while len(args)>12:
            x,y,r,b,d,t,p,*args=args
            f=', '.join(f'{n}: f32_from_bits({v})' for n,v in zip(['left','top','right','bottom'],[x,y,r,b]))
            condition=floats.equal(f'f32_to_bits(gs_perimeter({f}))',p)
            a+=f'\tif not ({condition}): return false\n'
            a+=f'\tif not gs_paint(edit plane: plane.as_mut_slice(), width: 4, height: 3, {f}, depth: f32_from_bits({d}), tint: {t}): return false\n'
        for j,x in enumerate(args):a+=f'\tif plane[{j}]!={x}: return false\n'
        return op,a+'\treturn true\n'

def level(src,w):
    app=(src.parent/'examples/appkit/session.rs').read_text()
    game=(src.parent/'examples/elapsed_level.rs').read_text()
    def span(text,a,b):
        i=text.index(a)
        return text[i:text.index(b,i)]
    code='fn update(actor:&mut Actor,player:Buttons){'+span(app,'actor.x =','\n    }')+'}\n'
    code+='fn key(code:u16)->Option<&\'static str>{'+span(app,'let key = match code','    checked(').replace('return false','return None')+'Some(key)}\n'
    code+='fn tick(level:&mut Level,input:&Messages){'+span(game,'if level.phase == Phase::Playing','\n    }')+'}\n'
    code+='fn charge(pending:&mut u64,now_ns:u64,previous:u64){'+span(game,'self.pending_ns +=','\n').replace('self.pending_ns','*pending')+'}\n'
    (w/'scripts_level.rs').write_text(code)
    (w/'examples.rs').write_bytes(P('oracle/examples.rs').read_bytes())

def test_level(args):
    phase,result,pos,elapsed,n,*rest=args
    n=int(n)
    code=f'\tvar level=GsLevel(elapsed: 31, position: 8, phase: {phase})\n'
    code+=f'\tvar msgs: FixedArray[u64, {max(1,2*n)}]=fixed_new()\n'
    for i,t in enumerate(rest[:n]):code+=f'\tmsgs[{2*i}]={t}\n\tmsgs[{2*i+1}]=19\n'
    code+='\tvar splits: FixedArray[u64, 8]=fixed_new()\n'
    code+=f'\tif gs_tick(edit level:, messages: msgs.as_slice().take({2*n}), edit splits: splits.as_mut_slice())!={len(rest)-n}: return false\n'
    for i,x in enumerate(rest[n:]):code+=f'\tif splits[{i}]!={x}: return false\n'
    return code+f'\treturn level.phase=={result} and level.position=={pos} and level.elapsed=={elapsed}\n'

def colour_test(args):
    tick,phase,n,c,json,binary,*values=args
    n,c=int(n),int(c)
    rows,order,table=values[:8*n],values[8*n:9*n],values[9*n:]
    assert len(table)==2*c
    a='\tfacets fuel\n'
    for name,t,size in [('rows',32,8*n),('order',64,2*n),('work',64,2*n),
                        ('nodes',64,6*n),('table',64,2*n),('plane',64,6),
                        ('rects',32,4*n),('dst',8,len(json)//2)]:
        a+=f'\tvar {name}: FixedArray[u{t}, {max(1,size)}]=fixed_new()\n'
    for i,v in enumerate(rows):a+=f'\trows[{i}]={v}\n'
    for i,token in enumerate(order):
        offset=int(token)*8+3
        for j,x in enumerate(rows[offset:offset+4]):a+=f'\trects[{i*4+j}]={x}\n'
    skip='' if n else '.tail_mut(1)'
    for i,slow in enumerate(['false','true']):
        a+=f'\tlet result{i}=gs_colours(rows: rows.as_slice().take({8*n}), width: 3, height: 2, slow: {slow}, edit plane: plane.as_mut_slice(), edit order: order.as_mut_slice(){skip}, edit work: work.as_mut_slice(), edit nodes: nodes.as_mut_slice(), edit colours: table.as_mut_slice())\n'
        a+=f'\tif result{i}.ok!=1 or result{i}.count!={c}: return false\n'
        for j,v in enumerate(order):a+=f'\tif order[{2*j+1}]!={v}: return false\n'
        for j,v in enumerate(table):
            if j%2 and floats.nan(int(v)&0xffffffff):
                a+=f'\tif (table[{j}]>>32)!={int(v)>>32} or (table[{j}]&2147483647)<=2139095040: return false\n'
            else:a+=f'\tif table[{j}]!={v}: return false\n'
        if slow=='true' and rows[2:3]==['99']:a+='\tif result1.moves!=3: return false\n'
    for mode,data in [('false',json),('true',binary)]:
        b=bytes.fromhex(data[1:])
        a+=f'\tif gs_report_bytes(tick: {tick}, phase: {phase}, w: 3, h: 2, rects: rects.as_slice().take({4*n}), colours: table.as_slice().take({2*c}), binary: {mode}, edit dst: dst.as_mut_slice())!={len(b)}: return false\n'
        start=0
        for end in range(29+16*n+8,len(b),12) if mode=='true' else []:
            if not floats.nan(int.from_bytes(b[end:end+4],'little')):continue
            literal=''.join('\\x%02x'%v for v in b[start:end])
            a+=f'\tif not dst.as_slice().eq_at({start}, b"{literal}"): return false\n'
            a+=f'\tif (dst.as_slice().read_u32_le({end})&2147483647)<=2139095040: return false\n'
            start=end+4
        if start<len(b):
            literal=''.join('\\x%02x'%v for v in b[start:])
            a+=f'\tif not dst.as_slice().eq_at({start}, b"{literal}"): return false\n'
    return a+'\treturn true\n'
