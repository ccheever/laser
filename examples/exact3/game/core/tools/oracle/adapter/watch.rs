    use crate::tools_k::ffi;
    struct Watch {
        storage: Vec<u8>,
        changes: Vec<RowChange>,
    }
    impl Watch {
        fn enter(&mut self, owners:&mut [ffi::GcToolsSubscription], i:u32,tick:Tick,how:How,values:(Bytes,Bytes),at:&'static Location){
            let mut nodes=vec![0;64];
            let grow=|n:usize|{
                let m=n.saturating_mul(2).clamp(128,u32::MAX as usize);
                assert!(m>n);
                m
            };
            let first=owners[i as usize].first as usize;
            let row=loop{
                let (header,tail)=self.storage.split_at_mut(first);
                let r=ffi::gc_tools_change(owners,i,header,tick.0,how as u32,values.0.is_some(),values.1.is_some(),
                    values.0.as_deref().unwrap_or_default(),values.1.as_deref().unwrap_or_default(),&mut nodes,tail).unwrap();
                match r.status{
                    0=>break r,
                    2=>nodes.resize(grow(nodes.len()),0),
                    3=>self.storage.resize(grow(self.storage.len()),0),
                    _=>panic!("a row's own encoding is read by its shape"),
                }
            };
            let text=|l:u32,r:u32|String::from_utf8(self.storage[first+l as usize..first+r as usize].to_vec()).unwrap();
            let before=values.0.map(|_|text(row.before,row.after));
            let after=values.1.map(|_|text(row.after,row.end));
            let how=[How::Changed,How::Inserted,How::Removed,How::Despawned,How::Restored][row.how as usize];
            self.changes.push(RowChange{tick:Tick(row.tick),how,before,after,at});
        }
    }
    impl Sim {
        pub(super) fn gather(&mut self,ticked:bool) {
            let tick=Tick(ffi::gc_tools_tick(self.world.tick,ticked).unwrap());
            if !self.tools.owners.is_empty() {
                for w in self.world.store.wrote() {
                    let mut start=0;
                    loop{
                        let v=ffi::gc_tools_visit(&self.tools.rows,start,false,w.component,w.index).unwrap();
                        if v.route==0 {break;}
                        let own=v.route==2 && self.world.store.own_has_slot(v.slot as usize,v.index);
                        if ffi::gc_tools_accept(v.route,own).unwrap() {
                            self.tools.watches[v.which as usize].enter(&mut self.tools.owners,v.which,tick,w.how,(w.before.clone(),w.after.clone()),w.at);
                        }
                        start=v.which+1;
                    }
                }
            }
            crate::warn::gather(self);
            if ticked {crate::warn::after_tick(self,tick);}
        }

        pub(super) fn watched_rows(&self,at:&'static Location<'static>)->Vec<Bytes> {
            (0..self.tools.owners.len()).map(|i|{
                let v=ffi::gc_tools_visit(&self.tools.rows,i as u32,true,0,0).unwrap();
                self.world.store.column_encoded(v.slot as _,v.index,at)
            }).collect()
        }

        pub(super) fn enter_restore(&mut self,before:Vec<Bytes>,at:&'static Location<'static>){
            let tick=self.tick();
            let store=&self.world.store;
            if !ffi::gc_tools_restored(&mut self.tools.streaks,store.work().fault(Fault::WatchForgetsRestore)).unwrap(){return;}
            self.tools.began=crate::engine::marks(&self.world,&self.world.key).revision();
            store.work().ties();
            for (i,prev) in before.into_iter().enumerate(){
                let v=ffi::gc_tools_visit(&self.tools.rows,i as u32,true,0,0).unwrap();
                let after=store.column_encoded(v.slot as _,v.index,at);
                self.tools.watches[i].enter(&mut self.tools.owners,v.which,tick,How::Restored,(prev,after),at);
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
            let shape=columns[slot].kind().shape();
            let shape=match ffi::gc_tools_codec(shape.is_some(),C::ID,crate::WorldPose::ID,crate::WorldMatrix::ID).unwrap(){
                1=>shape.unwrap(),
                2=>columns[slot].watch_as::<crate::WorldPose>(),
                3=>columns[slot].watch_as::<crate::WorldMatrix>(),
                _=>panic!("`{name}` has no watch codec: watch the saved component it reads"),
            };
            let mut bytes=crate::data::Writer::new();
            shape.encode(&mut bytes);
            let names=crate::tools_k::labels(&shape);
            let mut storage=vec![0;bytes.as_bytes().len()+names.len()];
            let fallback=self.world.store.fallback(slot);
            let count=self.tools.owners.len();
            self.tools.rows.resize((count+1)*6,0);
            self.tools.owners.push(Default::default());
            columns[slot].watch(entity.index);
            if let Some(fb)=fallback {columns[fb].watch(entity.index);}
            let id=ffi::gc_tools_subscribe(&mut self.tools.rows,&mut self.tools.owners,count.try_into().unwrap(),
                self.tools.next,pos,entity.index,C::ID,fallback.map_or(u32::MAX,|i|i.try_into().unwrap()),
                fallback.map_or(0,|i|ids[i]),bytes.as_bytes(),&names,&mut storage).unwrap();
            if id.status!=0 {
                self.tools.owners.pop();
                self.tools.rows.truncate(count*6);
                if id.status==2 {panic!("attempt to add with overflow");}
                unreachable!()
            }
            self.tools.next=id.next;
            self.tools.watches.push(Watch{storage,changes:vec![]});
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
            let v=ffi::gc_tools_unsubscribe(&mut self.tools.rows,&mut self.tools.owners,same,fault,id.1).unwrap();
            self.tools.watches.remove(Self::checked(v.which,id));
            self.tools.owners.pop();
            self.tools.rows.truncate(self.tools.owners.len()*6);
            let columns=self.world.store.columns();
            columns[v.slot as usize].unwatch(v.index);
            if v.fallback!=u32::MAX {columns[v.fallback as usize].unwatch(v.index);}
        }
        pub fn watched(&self,id:&WatchId)->&[RowChange] {
            self.whole();
            let pos=ffi::gc_sim_watched(&self.tools.rows,&id.0==self.lifetime(),self.world.store.work().fault(Fault::WatchOtherHistory),id.1).unwrap();
            &self.tools.watches[Self::checked(pos,id)].changes
        }
    }
}
