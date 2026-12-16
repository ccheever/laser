fn render(op:u32,rc:u32,sk:u64,n:usize)->WidgetRenderState{
    let mut words=[0;3];
    let mut text=[0;96];
    assert_eq!(crate::k::sh_render(op,rc,sk,u64::try_from(n).unwrap(),&mut words,&mut text).unwrap(),0);
    match words[0] {
        0=>WidgetRenderState::Streaming,
        1=>WidgetRenderState::Mounted{skeleton_id:words[1],slots:usize::try_from(words[2]).unwrap()},
        2=>WidgetRenderState::FallbackQuarantined{reason:String::from_utf8(text[..words[2] as usize].to_vec()).unwrap()},
        _=>unreachable!()
    }
}
impl WidgetRegion {
    fn install(&mut self,host:&mut WidgetHost,id:u64,hash:u64,bytes:&[u8],quota:SubArenaQuota,
               replacement:Option<&str>)->Result<Result<WidgetStepOutcome,&'static str>,WireError>{
        let mut job=[0;2];
        let mut done=0;
        let mut rc=0;
        let mut frame=None;
        let mut parts=None;
        let mut graph=None;
        let mut nodes=vec![];
        let mut style=vec![];
        let mut presets=None;
        let mut skeleton=0;
        let mut projection=None;
        let mut rev=0;
        let mut committed=None;

        loop {
            done=crate::k::sh_mount(done,rc,replacement.is_some(),id==self.message_id,self.graph.is_some(),&mut job).unwrap();
            let step:Result<(),WireError>=(|| {
                match done {
                    1=>rc=(crate::k::sh_profile(false,host.arenas.profile(self.arena_id)
                        .map_or(0,|p|p as u32+1),2).unwrap()!=0) as u32,
                    2=>rc=host.arenas.is_quarantined(id,hash) as u32,
                    3=>rc=host.arenas.begin_widget_attempt(id,hash).is_err() as u32,
                    4=>frame=Some(decode_x3wd(bytes,&mut DecodeBudget::sandboxed_widget().track())?),
                    5=>{
                        let Frame::Skeleton{skeleton_id,cells,tables,calcs,series,nodes:n,style_ir,..}=frame.take().unwrap()
                            else{return Err(WireError::InvalidTag)};
                        parts=Some((cells,tables,calcs,series)); skeleton=skeleton_id; nodes=n; style=style_ir;
                    }
                    6=>presets=Some(StylePresetTable::decode(&style)?),
                    7=>{
                        let (a,b,c,d)=parts.take().unwrap();
                        graph=Some(WidgetCellGraph::build(a,b,c,d)?);
                    }
                    8=>graph.as_mut().unwrap().migrate_from(&self.graph.as_ref().unwrap().snapshot())?,
                    9=>projection=Some(build_widget_nodes(&nodes,graph.as_ref().unwrap(),presets.as_ref().unwrap())?),
                    10=>{
                        rev=host.next_revision();
                        committed=Some(commit_projected_scene(&mut host.session,&mut host.arenas,self.arena_id,
                            SubArenaProfile::Sandboxed,quota,skeleton,rev,&self.mounted_slots,
                            (!self.mounted_slots.is_empty()).then_some(&self.projected),projection.take().unwrap())?);
                    }
                    12=>host.arenas.quarantine_widget(id,hash),
                    _=>()
                }
                Ok(())
            })();
            if let Err(e)=step {rc=e as u32+1;}
            match done {
                0=>return Err(crate::bridge::error(job[1]).unwrap_err()),
                11=>{
                    let (slots,projected)=committed.take().unwrap();
                    self.message_id=id;
                    self.widget_hash=hash;
                    if let Some(s)=replacement{self.fallback_summary=s.into();}
                    self.skeleton_id=skeleton;
                    self.revision=rev;
                    self.graph=graph;
                    self.nodes=nodes;
                    self.style_presets=presets.unwrap();
                    self.state=render(done,rc,skeleton,slots.len());
                    self.mounted_slots=slots; self.quota=quota; self.projected=projected.clone();
                    return Ok(Ok(WidgetStepOutcome{rendered_texts:projected.visible_texts(),projected,emitted_event:None}));
                }
                13=>{
                    let e=crate::bridge::error(job[1]).unwrap_err();
                    let _=self.enter_fallback(host,render(job[0],job[1],0,0));
                    return Err(e)
                }
                14=>return self.enter_fallback(host,render(done,rc,0,0)).map(Ok),
                15=>{
                    let WidgetRenderState::FallbackQuarantined{reason}=render(done,rc,0,0) else{unreachable!()};
                    assert_eq!(reason,QUARANTINE);
                    return Ok(Err(QUARANTINE))
                }
                _=>()
            }
        }
    }
    fn release(&mut self,host:&mut WidgetHost,save:bool)->Vec<(String,ScalarValue)>{
        let mut snap=vec![];
        let mut done=0;
        loop {
            done=crate::k::sh_release(done,save,self.graph.is_some()).unwrap();
            match done {
                1=>snap=self.graph.as_ref().unwrap().snapshot(),
                2=>{let _=host.arenas.evict_checked(&mut host.session,self.arena_id,SubArenaProfile::Sandboxed);}
                3=>{self.mounted_slots.clear();self.projected.nodes.clear();}
                4=>self.graph=None,
                _=>return snap
            }
        }
    }
    fn edit(&mut self,host:&mut WidgetHost,mut write:Option<(u16,ScalarValue)>,index:usize,gesture:bool)
      ->Result<WidgetStepOutcome,WireError>{
        let press=write.is_none();
        let a=self.nodes.get(index).map(|n|&n.action);
        let bytes=match &write{Some((_,ScalarValue::Str(s)))=>s.len(),_=>0};
        let (assignments,event)=match (press,a){
            (true,Some(NodeAction::Local{assignments,emit}))=>(assignments.as_slice(),emit.as_ref()),
            _=>(&[][..],None)
        };
        crate::bridge::error(crate::k::sh_edit_guard(u64::try_from(bytes).unwrap(),!press||a.is_some(),event.is_some(),gesture,self.graph.is_some()).unwrap())?;
        let graph=self.graph.as_mut().unwrap();
        let (mut prev,mut projected,mut result,mut emitted)=(None,None,None,None);
        let mut rev=0;
        let mut rc=0;
        let mut changed=false;
        let mut done=0;
        loop {
            done=crate::k::sh_edit(done,rc,press,!assignments.is_empty(),event.is_some(),changed).unwrap();
            let step:Result<(),WireError>=(||{
                match done {
                    1=>{
                        let (state,live)=graph.sh_loan();
                        let cells=graph.cell_values().len();
                        let mut words=vec![0;state.len()];
                        let mut pair=crate::bridge::Slots{rows:vec![0;cells*3],data:vec![0;live.len()]};
                        let count=crate::bridge::count(cells)?;
                        let saved=crate::k::sh_checkpoint(count,state,live,&mut words,&mut pair.data,&mut pair.rows).unwrap();
                        crate::bridge::error(saved.err)?;
                        prev=Some((saved,count,words,pair));
                    }
                    2=>{let (idx,v)=write.take().unwrap();changed=graph.set_cell(idx,v)?;}
                    3=>{graph.apply_assignments(assignments)?;}
                    4=>{
                        let (name,fields)=event.unwrap();
                        let values=fields.iter().map(|(k,e)|Ok((k.as_str(),graph.eval(e)?))).collect::<Result<Vec<_>,WireError>>()?;
                        let refs:Vec<_>=values.iter().map(|(k,v)|(*k,v)).collect();
                        emitted=Some((name.clone(),encode_widget_event_json(&refs)?));
                    }
                    5=>{
                        let (_,count,_,pair)=prev.as_mut().unwrap();
                        for v in graph.cell_values(){pair.push(0,v)?;}
                        changed=crate::k::sh_cells_changed(&pair.rows,*count,&pair.data).unwrap();
                    }
                    6=>projected=Some(build_widget_nodes(&self.nodes,graph,&self.style_presets)?),
                    7=>{
                        rev=host.next_revision();
                        result=Some(commit_projected_scene(&mut host.session,&mut host.arenas,self.arena_id,
                            SubArenaProfile::Sandboxed,self.quota,self.skeleton_id,rev,&self.mounted_slots,
                            Some(&self.projected),projected.take().unwrap())?);
                    }
                    8=>{self.revision=rev;(self.mounted_slots,self.projected)=result.take().unwrap();}
                    9=>{
                        if let Some((saved,_,words,mut pair))=prev.take(){
                            pair.data.truncate(saved.bytes as usize);
                            graph.sh_restore(words,pair.data);
                        }
                    }
                    _=>()
                }
                Ok(())
            })();
            if let Err(e)=step{rc=e as u32+1;}
            match done {
                0|9=>return Err(crate::bridge::error(rc).unwrap_err()),
                8|10=>return Ok(WidgetStepOutcome{rendered_texts:self.projected.visible_texts(),projected:self.projected.clone(),emitted_event:emitted}),
                _=>()
            }
        }
    }
}
impl WidgetHost {
    fn start(session_id:u64,mut ledger:Option<Box<dyn PoisonLedger>>)->Self{
        let mut revision=[0];
        let mut session=None;
        let mut arenas=None;
        let mut done=0;
        loop {
            done=crate::k::sh_host(done,ledger.is_some(),&mut revision).unwrap();
            match done {
                1=>session=Some(CoreSession::new(session_id)),
                2=>arenas=Some(SubArenaTable::default()),
                3=>arenas=Some(SubArenaTable::with_poison_ledger(ledger.take().unwrap())),
                _=>return Self{session:session.unwrap(),arenas:arenas.unwrap(),next_revision:revision[0]}
            }
        }
    }
}
