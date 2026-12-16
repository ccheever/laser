impl RemoteRegion {
    fn stream_op(&mut self,op:u32,id:u64,epoch:u64)->Result<bool,WireError>{
        let pending=self.pending_cold_sync.as_ref();
        let rc=k::sh_connect(op,id,epoch,self.active_stream_id,self.active_stream_gen,
            pending.is_some(),pending.map_or(0,|v|v.stream_id),&mut self.push).unwrap();
        if rc==17{return Ok(false)}
        bridge::error(rc)?;
        self.active_stream_id=self.push.active;
        self.active_stream_gen=self.push.generation;
        if self.push.staged==0 {self.pending_cold_sync=None;}
        if self.push.reset!=0 {self.push_decoder.reset();}
        Ok(true)
    }
    fn dispatch(&self,index:usize)->Result<DispatchedServerAction,WireError>{
        let item=self.nodes.get(index).and_then(|n|match &n.action {
            NodeAction::ServerAction{action_name,envelope_digest}=>Some((action_name,*envelope_digest)),
            _=>None
        });
        let mut bytes=vec![];
        let names:Vec<_>=self.allowed_actions.iter().map(|name|crate::bridge::put(&mut bytes,name.as_bytes())).collect();
        let (name,digest)=item.map_or(("",0),|(n,d)|(n.as_str(),d));
        crate::bridge::error(crate::k::sh_dispatch(item.is_some(),digest,self.local_envelope_digest,name.as_bytes(),&bytes,&names).unwrap())?;
        Ok(DispatchedServerAction{action_name:name.to_owned(),envelope_digest:digest})
    }
}

use crate::{k,bridge};
impl RemoteRegion {
    fn cursor_words(&self)->[u64;15] {
        let c=self.pending_cold_sync.as_ref();
        [self.has_skeleton as _,self.skeleton_id,self.skeleton_version as _,self.last_seq,0,self.push_epoch,
         self.push.epoch,c.is_some() as _,c.map_or(0,|v|v.skeleton_id),c.map_or(0,|v|v.skeleton_version as _),
         c.map_or(0,|v|v.last_seq),self.push.rejected,self.push.refused,
         self.local_envelope_digest,0]
    }
    fn live(&self)->Result<StagedColdSync,WireError>{
        Ok(StagedColdSync{stream_id:self.active_stream_id,skeleton_id:self.skeleton_id,skeleton_version:self.skeleton_version,
            skeleton_bytes:self.skeleton_bytes.clone(),nodes:self.nodes.clone(),style_presets:self.style_presets.clone(),
            slot_values:bridge::Slots::from_map(&self.slot_values)?,last_seq:self.last_seq})
    }
    fn publish(&mut self,session:&mut CoreSession,arenas:&mut SubArenaTable,rev:u32,c:StagedColdSync,w:&[u64])->Result<(),WireError>{
        let slots_by_key=c.slot_values.into_map();
        let (islands,degraded)=reconcile_islands_pure(&self.islands,&self.registered_components,&c.nodes,&slots_by_key);
        let (slots,projected)=self.stage_commit_projection(session,arenas,c.skeleton_id,rev,&c.nodes,&slots_by_key,&c.style_presets)?;
        self.has_skeleton=w[0]!=0;
        self.skeleton_id=w[1];self.skeleton_version=w[2] as _;
        self.last_seq=w[3]; self.push_epoch=w[5]; self.push.epoch=w[6];
        if w[7]==0 {self.pending_cold_sync=None;}
        self.skeleton_bytes=c.skeleton_bytes;self.nodes=c.nodes;self.style_presets=c.style_presets;
        self.slot_values=slots_by_key;self.islands=islands;self.degraded_islands=degraded;
        self.revision=rev; self.mounted_slots=slots; self.projected=projected;
        Ok(())
    }
    fn replay_frames(&mut self,mode:u32,session:&mut CoreSession,arenas:&mut SubArenaTable,id:u64,
        frames:Vec<(Frame,Vec<u8>)>,applied:&mut usize,rev:&mut impl FnMut()->u32)->Result<(),WireError>{
        let mut w=self.cursor_words();
        let mut pending=None;
        for item in frames.into_iter().map(Some).chain((mode==1).then_some(None)) {
            let (op,sk,arg,n)=match item.as_ref().map(|x|&x.0) {
                Some(Frame::Init{envelope_digest,..})=>(1,*envelope_digest,0,0),
                Some(Frame::Skeleton{skeleton_id,version,..})=>(2,*skeleton_id,*version as u64,0),
                Some(Frame::SlotDelta{skeleton_id,seq,patches})=>(3,*skeleton_id,*seq,u64::try_from(patches.len()).unwrap()),
                Some(Frame::Done{skeleton_id})=>(4,*skeleton_id,0,0),
                Some(_)=>(0,0,0,0),
                None=>(5,0,0,0)
            };
            let req=k::sh_receive(mode,op,id,sk,arg,n,&mut self.push,&mut w).unwrap();
            if req<20 {
                if w[7]==0{self.pending_cold_sync=None;}
                return bridge::error(req)
            }
            let action=match req{
                20=>continue,
                21|22=>{
                    let (Frame::Skeleton{nodes,style_ir,..},raw)=item.unwrap() else{unreachable!()};
                    let c=StagedColdSync{stream_id:id,skeleton_id:sk,skeleton_version:arg as _,nodes,
                        skeleton_bytes:raw,style_presets:decode_optional_spt1(&style_ir)?,slot_values:bridge::Slots::default(),last_seq:0};
                    if req==22 {self.pending_cold_sync=Some(c);continue}
                    pending=Some(c);
                    k::sh_advance(mode,true,&mut w).unwrap()
                }
                23|24=>{
                    let (Frame::SlotDelta{patches,..},_)=item.unwrap() else{unreachable!()};
                    if req==23 {
                        let c=self.pending_cold_sync.as_mut().unwrap();
                        patch(c,patches)?;
                        c.last_seq=w[10];
                        continue
                    }
                    if pending.is_none(){pending=Some(self.live()?);}
                    let changed=patch(pending.as_mut().unwrap(),patches)?;
                    k::sh_advance(mode,changed,&mut w).unwrap()
                }
                26=>{pending=self.pending_cold_sync.take();k::sh_advance(mode,true,&mut w).unwrap()}
                x=>x
            };
            match action{
                20=>continue,
                27=>self.publish(session,arenas,rev(),pending.take().unwrap(),&w)?,
                28=>{self.last_seq=w[3];self.push_epoch=w[5];pending=None;}
                _=>unreachable!()
            }
            *applied=w[14] as usize;
        }
        Ok(())
    }
}
fn patch(c:&mut StagedColdSync,patches:Vec<(u16,ScalarValue)>)->Result<bool,WireError>{
    let kinds:Vec<_>=c.nodes.iter().map(|n|n.kind as u8).collect();
    let mut idx=vec![0;c.nodes.len()];
    let mut input=c.slot_values.clone();
    let old=bridge::count(input.rows.len()/3)?;
    for (key,v) in &patches {input.push((*key).into(),v)?;}
    let mut staged=bridge::Slots{rows:vec![0;input.rows.len()],data:vec![0;input.data.len()]};
    let patch=k::sh_apply(&input.rows,old,&kinds,&input.data,&mut idx,&mut staged.rows,&mut staged.data).unwrap();
    bridge::error(patch.status&255)?;
    staged.rows.truncate(patch.words as usize);
    staged.data.truncate(patch.bytes as usize);
    c.slot_values=staged;
    Ok(patch.status!=0)
}
fn child(idx:usize,node:&WireNode,values:&BTreeMap<u16,ScalarValue>)->Option<String>{
    let mut bytes=vec![];
    let mut tape=vec![];
    let slot=u16::try_from(idx).ok().and_then(|key|values.get(&key)).map_or(u64::MAX,|s|bridge::put(&mut bytes,s.to_display().as_bytes()));
    for a in &node.attrs {
        if let NodeAttr::TextSink{sink,expr:exact_sdui_wire::FormulaExpr::Lit(v)}=a{
            tape.extend([*sink as u64,bridge::put(&mut bytes,v.to_display().as_bytes())]);
        }
    }
    let s=k::sh_child(node.kind as _,slot,&tape).unwrap();
    (s!=u64::MAX).then(||String::from_utf8(bridge::span(&bytes,s).to_vec()).unwrap())
}

impl RemoteRegion {
    fn committed(&self)->[u64;5] {
        let mut out=[0;5];
        k::sh_cursor(&self.cursor_words(),&mut out).unwrap();
        out
    }
    pub(crate) fn island_index(&self,component:&str,slot:&str)->Option<usize>{
        let mut bytes=vec![];
        let keys:Vec<_>=self.islands.keys().flat_map(|(a,b)|
            [bridge::put(&mut bytes,a.as_bytes()),bridge::put(&mut bytes,b.as_bytes())]).collect();
        let row=k::sh_find(&bytes,&keys,component.as_bytes(),slot.as_bytes()).unwrap();
        row.checked_sub(1).map(|i|i as usize)
    }
}
