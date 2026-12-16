"""Connect the original public entry points to one K session per projection."""
import re


def snapshot(text, splice, snippet):
    text=splice(text,'/// One lexical frame','/// Snapshot of committed',snippet('projection')+'\n')
    text=text.replace("frames: &'a [Rc<DevFrame>]", "frames: Frames<'a>").replace(
        'frames: &[Rc<DevFrame>]',"frames: Frames<'_>")
    text=re.sub(r'(eval(?:_tracking)?_in\([^\n]*), &\[\]\)',r'\1, None)',text)
    text=splice(text,'    core_to_kernel: HashMap','    eval: EvalState,','    sites: Projection,\n')
    text=text.replace('        self.viewport_dark\n','        self.sites.k.borrow_mut().dark(0).unwrap()\n')

    def method(name,body):
        nonlocal text
        i=text.index(' {\n',text.index('    pub fn '+name+'('))+3
        text=text[:i]+'        '+body+text[text.index('\n    }',i):]
    method('view_site','self.sites.view(view).map(|v|NodesId(v[0]))')
    method('view_site_path','self.sites.view(view).map(|v|(NodesId(v[0]),frames_to_steps(&self.sites,v[1])))')
    method('view_sites_all','''(1..=self.sites.count()).map(|id|{
            let (site,path)=self.view_site_path(id).unwrap();
            (id,site,path)
        }).collect()''')
    method('collection','self.sites.collection(view)')
    method('node','self.tree.node(self.sites.resolve(node)?)')
    method('map_back','self.sites.reverse(view,false).unwrap()')
    method('site_of','self.view_site(self.sites.resolve(node)?)')
    method('sites_all','''let mut k=self.sites.k.borrow_mut();
        (0..k.pair_count(0).unwrap()).map(|index|{
            let mut pair=[0;2];
            assert!(k.pair_at(0,index,&mut pair).unwrap());
            (pair[0], NodesId(pair[1]))
        }).collect()''')
    method('row_token','self.sites.tokens(self.sites.resolve(node)?,row)')
    method('view_row_token','self.sites.tokens(view,row)')
    method('node_tokens','''let Some(id)=self.sites.resolve(node) else { return vec![] };
        let mut link=self.sites.view(id).unwrap()[3];
        let mut out=vec![];
        while link!=0 {
            let [style,_,_,text,next]=self.sites.token(link).unwrap();
            let name=StyleId::from_bit(style).unwrap().name();
            out.push((name.to_owned(),self.sites.text(text).to_owned()));
            link=next;
        }
        out.sort();
        out''')
    method('tuple_at','self.sites.resolve(node).map_or(0,|id|self.view_tuple_at(id))')
    method('view_tuple_at','self.sites.view(view).map_or(0,|v|v[2])')
    method('active_regions','self.sites.active()')
    method('journal','''let n=self.sites.k.borrow_mut().note_count(0).unwrap();
        (0..n).map(move |i|self.sites.text(self.sites.k.borrow_mut().message_at(0,i).unwrap()))''')
    method('visit_location','self.locate_visit(id,false)')
    method('location_beneath','self.locate_visit(id,true)')
    text=text.replace('impl DevStyleSnapshot {', 'impl DevStyleSnapshot {\n'+snippet('visits'),1)
    method('eval_at','''let view=self.sites.resolve(node).ok_or_else(||format!("no node {node} is mounted"))?;
        self.eval.eval_in(program,code,self.sites.frames(view))''')
    method('eval_at_view','''let frames=self.sites.view(view).and_then(|_|self.sites.frames(view));
        self.eval.eval_in(&self.plan,code,frames)''')
    text=text.replace('self.kernel_to_core.get(&id).copied()','self.sites.reverse(id,true)')
    text=text.replace('let Some((site, _)) = self.sites.get(&view)','let Some(site) = self.view_site(view)').replace(
        'self.plan.node(*site)','self.plan.node(site)')
    text=text.replace('&eval);','&eval)?;').replace('builder.build_roots();','builder.build_roots()?;')
    text=splice(text,'        let mut core_entries:', '        let mut stack:', '        let mut core_entries=Vec::new();\n')
    text=splice(text,'                        core_entries\n','                    }','                        core_entries.push((orig,keys,node,id));\n')
    text=splice(text,'        let mut snap_entries:', '        let mut rstack', '        let mut snap_entries=Vec::new();\n')
    text=splice(text,'            if let Some((site, frames)) = builder.sites','            rstack.extend','''            if let Some(v)=builder.sites.view(view) {
                let keys=builder.sites.path(v[1],true).chunks_exact(3)
                    .filter(|step|step[0]==0).map(|step|builder.sites.text(step[2]).to_owned()).collect();
                snap_entries.push((v[0],keys,view));
            }
''')
    text=splice(text,'        let mut core_to_kernel','        let mut strings =','')
    text=text.replace('if !builder.ops.is_empty() {','let ops=builder.batch()?;\n    if !ops.is_empty() {')
    text=text.replace('tree.apply(&builder.ops)','tree.apply(&ops)')
    text=text.replace('        if !live_overrides.is_empty()', '        let live_overrides=builder.batch()?;\n        if !live_overrides.is_empty()')
    text=splice(text,'            let _ = tree.apply(&live_overrides);','\n    }\n}', '''            tree.apply(&live_overrides).map_err(|e|format!("live override apply failed: {e}"))?;
        }
        accepted(builder.sites.k.borrow_mut().publish(0,false,!ops.is_empty() || !live_overrides.is_empty()))?;
        let sites=builder.sites;
        Ok(DevStyleSnapshot {plan:authored_arc,tree,sites,eval})''')
    text=splice(text,'    let mut core_to_kernel','\n}', '''    accepted(builder.sites.k.borrow_mut().publish(0,true,!ops.is_empty()))?;
    Ok(DevStyleSnapshot {plan:Arc::clone(plan),tree,sites:builder.sites,eval})''')
    return text


def builder(text,splice,snippet):
    text=splice(text,'    pub(super) next_id:', '    keyframes: bridge::KeyframesTable,','    pub(super) sites: Projection,\n')
    text=splice(text,'            next_id: 1,','            keyframes: bridge::keyframes(plan),','            sites: Projection::new(eval)?,\n')
    text=splice(text,'        }\n    }\n\n    fn alloc','    pub(super) fn build_roots','        })\n    }\n\n')
    text=text.replace('-> Self {\n        Self {','-> Build<Self> {\n        Ok(Self {')
    text=splice(text,'struct DevSlotLink {',"impl<'a> Builder",'')
    text=text.replace('pub(super) ops: Vec<Op>,','payloads: Vec<Option<Op>>,').replace(
        '            ops: Vec::new(),','            payloads: Vec::new(),')
    text=text.replace('    pub(super) fn build_roots',snippet('ops')+'    pub(super) fn build_roots')
    text=text.replace('        let mut slot_links = Vec::new();\n','').replace('&mut slot_links,','0,')
    text=text.replace('slot_links: &mut Vec<DevSlotLink>','slot_links: u32')
    text=re.sub(r'self.ops.push\((Op::.*?})\);',r'self.emit(\1)?;',text,flags=re.S)
    text=text.replace('frames: &mut Vec<Rc<DevFrame>>','frames: u32')
    text=text.replace('fn build_roots(&mut self) {\n        let mut frames = Vec::new();','fn build_roots(&mut self) -> Build<()> {')
    text=text.replace('None, None, &mut frames,','None, None, 0,').replace('0, None);','0, None)?;')
    text=text.replace('    }\n\n    fn collect_children','        Ok(())\n    }\n\n    fn collect_children')
    text=text.replace(') -> Vec<ViewId> {',') -> Build<Vec<ViewId>> {').replace(') -> ViewId {',') -> Build<ViewId> {')
    text=text.replace('tuple, use_id));','tuple, use_id)?);').replace('tuple, use_id, &mut out);','tuple, use_id, &mut out)?;')
    text=splice(text,'                    let mut args = HashMap','                    for (arg_idx','''                    let child=self.sites.frame(frames,3,carrier_region,0,None,None,u.def.0,cid.0)?;
''')
    text=text.replace('args.insert(prop_id.0, arg.expr);','self.sites.code(child,prop_id.0,arg.expr)?;')
    text=text.replace('values.insert(prop_id.0, val);','self.sites.bind(child,6,prop_id.0,val)?;')
    text=splice(text,'                    let caller_frames = slot_arm','                    let children = self.collect_children','''                    let slot_links=handle(self.sites.k.borrow_mut().enter(
                        0,slot_links,u.def.0,slot_arm.map_or(0,|a|a.0),slot_arm.is_some() as u32,
                        frames,use_id.map_or(0,|u|u.0),use_id.is_some() as u32))?;
                    let frames=child;
                    self.init_arm_slots(def.arm, frames)?;
''')
    text=text.replace('                        Some(cid),\n                    );','                        Some(cid),\n                    )?;')
    text=text.replace('                    slot_links.pop();\n','')
    text=splice(text,'                    if let Some(pos) = slot_links.iter().rposition','\n                }',snippet('link').rstrip())
    text=text.replace('        out\n    }','        Ok(out)\n    }')
    text=text.replace('fn init_arm_slots(&self, arm: ArmsId, frames: &mut [Rc<DevFrame>]) {','fn init_arm_slots(&mut self, arm: ArmsId, frames:u32) -> Build<()> {')
    text=splice(text,'                let frame = frames','    fn emit_region','''                self.sites.bind(frames,4,sid.0,v)?;
            }
        }
        Ok(())
    }

''')
    text=text.replace('        out: &mut Vec<ViewId>,\n    ) {','        out: &mut Vec<ViewId>,\n    ) -> Build<()> {')
    text=text.replace('return;', 'return Ok(());')
    text=text.replace('self.active_regions.insert((region_id, idx, use_id));','self.sites.activate(region_id,idx,use_id)?;')
    text=text.replace('self.active_regions.insert((region_id, 0, use_id));','self.sites.activate(region_id,0,use_id)?;')
    text=splice(text,'                    frames.push(Rc::new(DevFrame::When','                    self.init_arm_slots','''                    let frames=self.sites.frame(frames,0,region_id.0,idx,None,None,0,0)?;
''')
    text=splice(text,'                    let frame = match bound','                    self.init_arm_slots','''                    let tag=if bound.is_some(){2}else{0};
                    let frames=self.sites.frame(frames,tag,region_id.0,idx,bound,None,0,0)?;
''')
    text=re.sub(r'frames.push\(Rc::new\(DevFrame::Row \{\s+region: region_id.0,.*?\}\)\);',
                'let frames=self.sites.frame(frames,1,region_id.0,index,Some(item.clone()),Some((key,key_value)),0,0)?;',text,flags=re.S)
    text=text.replace('    }\n\n    fn eval_row_key(\n        &self,','        Ok(())\n    }\n\n    fn eval_row_key(\n        &mut self,')
    text=text.replace(') -> (String, Value) {',') -> Build<(String, Value)> {')
    text=text.replace('r.key, item, index, frames);','r.key, item, index, frames)?;')
    text=re.sub(r'\n +frames.pop\(\);','',text)
    text=re.sub(r'(self.init_arm_slots\((?:row_)?arm, frames\));',r'\1?;',text)
    text=text.replace('let id = self.alloc();','let id=handle(self.sites.k.borrow_mut().mount(0,node_id.0,frames,parent_tuple))?;')
    text=text.replace('self.tokens.insert((id,style_id),(names_vec,text));','self.sites.put_token(id,style_id,names_vec,text)?;')
    text=re.sub(r'self.journal\s+.push\((format!\(.*\))\);',r'self.sites.note(\1)?;',text)
    text=re.sub(r'self.journal.extend\((self.keyframes.resolve\(.*?\))\);',r'for msg in \1 {self.sites.note(msg)?;}',text)
    # A rejected K write must restore the caller's tuple too.
    text=text.replace('        let mut style_patch =', '        let applied=(|| -> Build<()> {\n        let mut style_patch =')
    text=text.replace('        bridge::set_tuple(prev_tuple);','''        Ok(())
        })();
        bridge::set_tuple(prev_tuple);
        applied?;''')
    text=splice(text,'        self.tuples.insert','        let children = if node_type','''        accepted(self.sites.k.borrow_mut().set_tuple(0,id,tuple))?;

''')
    text=text.replace('        };\n        if !children.is_empty()', '        }?;\n        if !children.is_empty()').replace('        id\n    }','        Ok(id)\n    }')
    text=splice(text,'            self.collections.insert','        if !items.is_empty()','''            accepted(self.sites.k.borrow_mut().list_begin(0,list_view,0))?;
            return Ok(Vec::new());
        };
        accepted(self.sites.k.borrow_mut().list_begin(0,list_view,word(items.len())?))?;
        let Some(row_arm)=r.arms.iter().next() else {return Ok(Vec::new())};
''')
    text=text.replace('        let mut rows = Vec::with_capacity(cap);\n','')
    text=text.replace('rows.push(SsrCollectionRow { index, root });','accepted(self.sites.k.borrow_mut().list_add(0,list_view,word(index)?,root))?;')
    text=splice(text,'        self.collections.insert','\n    }','        Ok(children)')
    text=re.sub(r'(self.collect_children\(None, Some\(\w+\), frames, slot_links, tuple, use_id\));',r'\1?;',text)
    text,count=re.subn(r'(eval_in\(self.plan,\s*[^,\n]+,\s*)frames\)',r'\1Some((&self.sites,frames)))',text)
    assert count==7, 'expected every builder evaluation to borrow the mounted leaf'
    return text
