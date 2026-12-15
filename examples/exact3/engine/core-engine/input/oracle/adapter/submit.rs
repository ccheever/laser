        let target = Target::new(record.revision, record.node, record.node_generation);
        let rows=&self.receiver.composing;
        let held=input_k::ce_input_lookup(rows,record.node).unwrap().checked_sub(1);
        let same=held.is_some_and(|i|rows[i as usize+1]==target.generation&&rows[i as usize+2]==record.interaction);
        let id=self.displayed(target,exact_scene::Snapshot::accepts_target);
        let scene=self.view.scene.snapshot();
        let change=scene.item(record.node).is_some_and(|i| i.node.kind==exact_scene::Kind::Field as u32
            && i.node.flags & flag::FIELDCHANGE!=0);
        let op=input_k::ce_input_field_observation(
            record.kind==exact_scene::Observed::Composition as u32,phase as u32,held.is_some(),same,
            id.is_some(),scene.inert(record.node),change,record.value_offset,text.len() as u32,value
        ).unwrap();
        if op==32 {
            let text=scene.row::<Text>(record.node).map(|(_,value)|value.as_bytes());
            let bytes=text.unwrap_or_default();
            let rows=&mut self.receiver.composing;
            let pool=&mut self.receiver.pool;
            let (n,used)=(rows.len(),pool.len());
            rows.resize(n+4,0);
            if text.is_some(){pool.resize(used+4+bytes.len(),0)}
            let result=input_k::ce_input_overlay(rows,record.node,target.generation,record.interaction,
                pool,used as u32,text.is_some(),bytes).unwrap();
            if result!=1{
                rows.truncate(n);
                pool.truncate(used);
                if result!=2{return Verdict::Dropped}
            }
            return Verdict::Accepted;
        }
        if matches!(op,35..=37) {
            self.receiver.ce_release(&[record.node]);
            self.view.status.changed(true);
        }
        match op {
            35=>Verdict::Accepted,36=>Verdict::Dropped,
            34=>self.deliver_action(id.unwrap(),EventKind::Change,Some(Value::str(text)),writes),
            33|37=>self.dispatch(&mut Event::Text{node:record.node,text:text.into()},writes),
            _=>Verdict::ALL[op as usize],
        }
