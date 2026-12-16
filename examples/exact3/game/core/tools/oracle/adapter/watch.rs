    use crate::tools_k::ffi;
    struct Watch {
        slot:usize, fallback:Option<usize>, index:u32,
        schema:Vec<u8>, names:Vec<u8>, history:Vec<u8>,
        changes:Vec<RowChange>,
    }
    impl Watch {
        fn enter(&mut self, tick:Tick, how:How, values:(Bytes,Bytes), at:&'static Location) {
            let used=self.history.len();
            let mut nodes=vec![0;64];
            let grow=|n:usize|{
                let m=n.saturating_mul(2).clamp(128,u32::MAX as usize);
                assert!(m>n);
                m
            };
            let row=loop {
                let r=ffi::gc_tools_enter(&self.schema,&self.names,tick.0,how as u32,values.0.is_some(),values.1.is_some(),
                    values.0.as_deref().unwrap_or_default(),values.1.as_deref().unwrap_or_default(),
                    &mut nodes,&mut self.history,used.try_into().unwrap()).unwrap();
                match r.status {
                    0=>break r,
                    2=>nodes.resize(grow(nodes.len()),0),
                    3=>self.history.resize(grow(self.history.len()),0),
                    _=>panic!("a row's own encoding is read by its shape"),
                }
            };
            self.history.truncate(row.end as _);
            let text=|l:u32,r:u32|String::from_utf8(self.history[l as usize..r as usize].to_vec()).unwrap();
            let before=values.0.map(|_|text(row.before,row.after));
            let after=values.1.map(|_|text(row.after,row.end));
            let how=[How::Changed,How::Inserted,How::Removed,How::Despawned,How::Restored][row.how as usize];
            self.changes.push(RowChange{tick:Tick(row.tick),how,before,after,at});
        }
    }
    impl Sim {
        pub(super) fn gather(&mut self,ticked:bool) {
            let tick=Tick(ffi::gc_tools_tick(self.world.tick,ticked).unwrap());
            if !self.tools.watches.is_empty() {
                for w in self.world.store.wrote() {
                    for (i,watch) in self.tools.watches.iter_mut().enumerate() {
                        let route=ffi::gc_tools_match(&self.tools.rows,i.try_into().unwrap(),w.component,w.index).unwrap();
                        let own=route==2 && self.world.store.own_has_slot(watch.slot,watch.index);
                        if ffi::gc_tools_accept(route,own).unwrap() {
                            watch.enter(tick,w.how,(w.before.clone(),w.after.clone()),w.at);
                        }
                    }
                }
            }
            crate::warn::gather(self);
            if ticked {crate::warn::after_tick(self,tick);}
        }

        pub(super) fn watched_rows(&self,at:&'static Location<'static>)->Vec<Bytes> {
            self.tools.watches.iter().map(|w|self.world.store.column_encoded(w.slot,w.index,at)).collect()
        }

        pub(super) fn enter_restore(&mut self,before:Vec<Bytes>,at:&'static Location<'static>){
            let tick=self.tick();
            let store=&self.world.store;
            if !ffi::gc_tools_restored(&mut self.tools.streaks,store.work().fault(Fault::WatchForgetsRestore)).unwrap(){return;}
            self.tools.began=crate::engine::marks(&self.world,&self.world.key).revision();
            store.work().ties();
            for (w,prev) in self.tools.watches.iter_mut().zip(before) {
                w.enter(tick,How::Restored,(prev,store.column_encoded(w.slot,w.index,at)),at);
            }
        }

        pub fn watch<C:Stored>(&mut self,entity:Entity)->WatchId {
            self.whole();
            let name=std::any::type_name::<C>();
            let columns=self.world.store.columns();
            let ids:Vec<_>=columns.iter().map(|c|c.kind().id()).collect();
            let pos=ffi::gc_tools_watch_slot(self.world.alive(entity),&ids,C::ID).unwrap();
            if pos==u32::MAX-1 {panic!("entity {entity} is not alive, so it has no row of `{name}` to watch: watch an entity that is");}
            if pos==u32::MAX {panic!("`{name}` belongs to a list this game does not register; add its crate's `list()` to the game's registration");}
            let slot=pos as usize;
            let shape=columns[slot].kind().shape().or_else(||match C::ID {
                crate::WorldPose::ID=>Some(columns[slot].watch_as::<crate::WorldPose>()),
                crate::WorldMatrix::ID=>Some(columns[slot].watch_as::<crate::WorldMatrix>()),
                _=>None,
            });
            let fallback=self.world.store.fallback(slot);
            let count=self.tools.watches.len();
            self.tools.rows.resize((count+1)*6,0);
            let id=ffi::gc_sim_watch(&mut self.tools.rows,count.try_into().unwrap(),self.tools.next,pos,entity.index,C::ID,
                fallback.map_or(u32::MAX,|i|i.try_into().unwrap()),fallback.map_or(0,|i|ids[i]),shape.is_some()).unwrap();
            if id.status!=0 {
                self.tools.rows.truncate(count*6);
                if id.status==1 {panic!("`{name}` has no watch codec: watch the saved component it reads");}
                panic!("attempt to add with overflow");
            }
            let shape=shape.unwrap();
            let mut bytes=crate::data::Writer::new();
            shape.encode(&mut bytes);
            columns[slot].watch(entity.index);
            if let Some(fb)=fallback {columns[fb].watch(entity.index);}
            self.tools.next=id.next;
            self.tools.watches.push(Watch{slot,index:entity.index,fallback,schema:bytes.as_bytes().to_vec(),
                names:crate::tools_k::labels(&shape),history:vec![],changes:vec![]});
            WatchId(self.lifetime().clone(),id.serial)
        }

        fn checked(pos:u32,id:&WatchId)->usize {
            if pos==u32::MAX-1 {panic!("watch belongs to another simulation: use its simulation's watch ID");}
            if pos==u32::MAX {panic!("{id:?} is no watch of this simulation: it was ended, or is another's");}
            pos as _
        }

        pub fn unwatch(&mut self,id:&WatchId) {
            self.whole();
            let same=&id.0==self.lifetime();
            let fault=self.world.store.work().fault(Fault::WatchOtherHistory);
            let pos=ffi::gc_sim_unwatch(&mut self.tools.rows,same,fault,id.1).unwrap();
            let w=self.tools.watches.remove(Self::checked(pos,id));
            self.tools.rows.truncate(self.tools.watches.len()*6);
            let columns=self.world.store.columns();
            columns[w.slot].unwatch(w.index);
            if let Some(fb)=w.fallback {columns[fb].unwatch(w.index);}
        }

        pub fn watched(&self,id:&WatchId)->&[RowChange] {
            self.whole();
            let pos=ffi::gc_sim_watched(&self.tools.rows,&id.0==self.lifetime(),self.world.store.work().fault(Fault::WatchOtherHistory),id.1).unwrap();
            &self.tools.watches[Self::checked(pos,id)].changes
        }
    }
}
