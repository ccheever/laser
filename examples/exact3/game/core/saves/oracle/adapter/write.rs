    fn save_caps(&self) -> Vec<u8> {
        let w=&mut Writer::new();
        let bodies=hook_bodies(&self.world);
        let mut words=[0;6];
        let mut matched=bodies.is_some();
        for &slot in &self.world.schema.capabilities_by_name {
            let item=&self.world.capabilities[slot];
            w.str(item.name());
            let start=w.as_bytes().len()+4;
            w.section(|body|item.save(body));
            if let Some(ids)=&bodies {
                let raw=&w.as_bytes()[start..];
                if matches!(ids[slot],3|4) {matched &= raw.is_empty();}
                else if let Ok(bytes)=raw.try_into() {words[slot]=claim_word(&self.world.schema,slot,ids[slot],item.name(),u64::from_le_bytes(bytes));}
                else {matched=false;}
            }
        }
        if let Some(ids)=bodies.filter(|_|matched) {
            let mut out=vec![0;77];
            let n=crate::ks::gc_saves_hooks(&ids,&words[..ids.len()],&mut out).unwrap();
            if n!=u32::MAX {
                out.truncate(n as usize);
                return out
            }
        }
        std::mem::take(w).into_bytes()
    }

    fn digest(&self, cached: bool, at: At) -> u64 {
        use crate::ks as k;
        self.whole();
        let (w,schema)=(&self.world,&self.world.schema);
        let mut scratch=Writer::new();
        encode_saved(self.calls,&*self.args,&mut scratch);
        let args=scratch.into_bytes();
        let mut scratch=Writer::new();
        let allocator=w.store.allocator_root(&mut scratch,cached,at);
        let mut resources=Vec::new();
        for &slot in &schema.resources_by_id {
            resources.push(schema.resources[slot].id);
            resources.push(w.resources.hash(slot,&mut scratch,cached,&w.store));
        }
        let outbox=w.outbox.borrow();
        let mut pending=Writer::new();
        self.pending().encode(&mut pending);
        let mut data=vec![0;pending.as_bytes().len()];
        let block=k::gc_events_pending(pending.as_bytes(),5,cfg!(exact_game_two_contacts),true,&mut data).unwrap();
        assert_eq!(block.status,0);
        data.truncate(block.length as usize);
        let mut samples=Writer::new();
        self.input.moves.encode(&mut samples);
        self.input.anchors.primary.encode(&mut samples);
        #[cfg(exact_game_two_contacts)]
        self.input.anchors.slots.encode(&mut samples);
        #[cfg(not(exact_game_two_contacts))]
        samples.u32(0);
        #[cfg(debug_assertions)]
        let omit=self.input.fault==Some(crate::InputFault::HashOmitsHeldMoves);
        #[cfg(not(debug_assertions))]
        let omit=false;
        let mut moves=vec![0;samples.as_bytes().len()+32];
        let mut offsets=vec![0;samples.as_bytes().len()];
        let used=k::gc_events_hash_moves(samples.as_bytes(),omit,&mut offsets,&mut moves).unwrap();
        let covers=w.store.work().fault(Fault::HashCoversOutbox);
        let mut messages=Writer::new();
        let mut cues=Writer::new();
        if covers {
            outbox.messages.encode(&mut messages);
            outbox.cues.encode(&mut cues);
        }
        let columns:Vec<_>=schema.saved.iter().map(|&s|w.store.columns()[s].root(&mut scratch,cached,at)).collect();
        let result=k::gc_saves_digest(w.tick,schema.registration.hz,w.seed,&args,allocator,
            &resources,&data,&moves[..used as usize],covers,messages.as_bytes(),cues.as_bytes(),
            outbox.digest,&columns,&self.save_caps()).unwrap();
        assert_eq!(result.code,0);
        result.value
    }
