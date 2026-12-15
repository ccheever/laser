        let target = Target::new(record.revision, record.node, record.node_generation);
        let held=self.receiver.composing.get(&record.node);
        let same=held.is_some_and(|(g,i,_)|(*g,*i)==(target.generation,record.interaction));
        let id=self.displayed(target,exact_scene::Snapshot::accepts_target);
        let scene=self.view.scene.snapshot();
        let change=scene.item(record.node).is_some_and(|i| i.node.kind==exact_scene::Kind::Field as u32
            && i.node.flags & flag::FIELDCHANGE!=0);
        let op=input_k::ce_input_field_observation(
            record.kind==exact_scene::Observed::Composition as u32,phase as u32,held.is_some(),same,
            id.is_some(),scene.inert(record.node),change,record.value_offset,text.len() as u32,value
        ).unwrap();
        if op==32 {
            self.receiver.composing.entry(record.node).or_insert_with(|| {
                let held=scene.row::<Text>(record.node).map(|(_,value)|value.clone());
                (target.generation,record.interaction,held)
            });
            return Verdict::Accepted;
        }
        if matches!(op,35..=37) {
            self.receiver.composing.remove(&record.node);
            self.view.status.changed(true);
        }
        match op {
            35=>Verdict::Accepted,36=>Verdict::Dropped,
            34=>self.deliver_action(id.unwrap(),EventKind::Change,Some(Value::str(text)),writes),
            33|37=>self.dispatch(&mut Event::Text{node:record.node,text:text.into()},writes),
            _=>Verdict::ALL[op as usize],
        }
