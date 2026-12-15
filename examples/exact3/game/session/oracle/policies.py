"""Extract private decisions at the Rust provider boundaries."""
from pathlib import Path as P
import re

def harvest(src,w):
    def file(name):
        return (src/(name+'.rs')).read_text()
    def span(text,start,end):
        a=text.index(start)
        return text[a:text.index(end,a)]
    def body(text,start):
        return span(text,start,'\n'+' '*(len(start)-len(start.lstrip()))+'}')+'\n}\n'
    views=file('views')
    code=body(views,'fn validate_safe_area(')
    code+='impl ViewIndex {\n'+body(views,'    fn remove_dirty(')+body(views,'    fn touch_dirty(')+'}\n'
    code+=body(file('hosted/native'),'fn supported(')
    code+=body(file('origin'),'fn split_supplied_blob(')
    code+='impl Keys {\n'+body(file('keys'),'    pub fn record_shader_selections(')+'}\n'
    seeds=re.findall(r'^    (\w+),$',file('seed'),re.M)
    code+='const SEEDS:&[Seed]=&['+','.join('Seed::'+x for x in seeds)+'];\n'
    # Keep the expressions unchanged. Fixtures supply only the fields they read.
    arrive=file('arrive')
    code+='fn open(a:Gate,renderer:Gate,copied:bool)->bool{'+span(arrive,'a.written &&',' {')+'}\n'
    code+='fn bound(a:Gate,ignored:bool)->u32{'+span(arrive,'[a.bound, BOUND]', ';')+'}\n'
    lib=file('lib')
    code+='fn rebuild(s:&mut World,generation:u32)->Result<bool,u32>{'+span(lib,'if generation <= s.generation','            rebuild(s.renderer')+'Ok(s.pending.is_empty())}\n'
    code+='fn reopen(s:&mut World){'+span(lib,'s.arriving |= s.arrive.is_some()', '            Ok(())')+'}\n'
    pubs=file('publications')
    code+='impl History{\n'+body(pubs,'    fn history(')+'}\n'
    code+='fn changed(reset:bool,held:Value,value:Value)->bool{!('+span(pubs,'!reset && held.born()', ' {')+')}\n'
    tape=file('tape')
    code+='impl World{fn queue(&self,p:Move,next:bool)->u32{'+span(tape,'let holds = self.taped','            let anchor')+'return 1;} '+span(tape,'if next && self.seeded','            self.commit')+'return 2;} 3}\n'
    code+='fn retry(&self,queued:Result<(),()>)->bool{'+span(tape,'queued.is_err() &&',' {')+'}\n'
    code+='fn commit(&mut self)->bool{!('+span(tape,'self.sim_mut().is_paused() &&',' {')+')}\n}\n'
    reload=file('reload')
    code+='fn reconcile(event:InputEvent,still_held:&[(Player,String)])->u32{loop{'+span(reload,'let kind = match event.kind','                s.queue(').replace('continue','return 0')+'return match kind{InputKind::Released(_)=>1,InputKind::Axis(..)=>2,_=>3}}}\n'
    report=file('report')
    code+='fn paint(width:u32,height:u32,p:&Rect,painted:&mut [([u8;4],f32)])->f32{'+span(report,'let [left, top, right, bottom]', '        if let Some(entry)')+span(report,'let x0 =','\n    }\n    for (rgba')+'perimeter}\n'
    (w/'decisions.rs').write_text(code)
    (w/'policies.rs').write_bytes(P('oracle/policies.rs').read_bytes())

def replay(op,args):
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
    if op=='dirty':
        at,last,pos,end,n,tail,drop,fill,moved,visits=args
        return op,(f'\tlet p=gs_remove_dirty(at: {at}, last: {last}, pos: {pos}, end_pos: {end}, n: {n}, tail: {tail})\n'
                   f'\treturn p.drop_at=={drop} and p.fill=={fill} and p.moved=={moved} and p.visits=={visits}\n')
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
    if op=='paint':
        a='\tvar plane: FixedArray[u64, 12]=fixed_new()\n'
        while len(args)>12:
            x,y,r,b,d,t,p,*args=args
            f=', '.join(f'{n}: f32_from_bits({v})' for n,v in zip(['left','top','right','bottom'],[x,y,r,b]))
            a+=f'\tif f32_to_bits(gs_perimeter({f}))!={p}: return false\n'
            a+=f'\tif not gs_paint(edit plane: plane.as_mut_slice(), width: 4, height: 3, {f}, depth: f32_from_bits({d}), tint: {t}): return false\n'
        for j,x in enumerate(args):a+=f'\tif plane[{j}]!={x}: return false\n'
        return op,a+'\treturn true\n'
