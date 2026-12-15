        use snapshot_abi::builder as k;
        let ids:Vec<_>=row.bindings.iter().collect();
        let fields:Vec<_>=ids.iter().flat_map(|&id| {
            let b=self.plan.binding(id);
            [u32::from(b.kind==BindingKind::Style),b.id as u32]
        }).collect();
        let mut schedule=vec![0;4*ids.len()+2];
        let n=k::ce_snapshot_binding_schedule(&fields,StyleId::Mode as u32,&mut schedule).unwrap();
        assert!(n>0);
        let mut commands=schedule[..2*n as usize].chunks_exact(2);
        let mut tuple=parent_tuple;
        for cmd in commands.by_ref() {
            if cmd[0]==0 { break; }
            let b=self.plan.binding(ids[cmd[1] as usize]);
            if let Some(next)=self.eval.eval_in(self.plan,b.expr,frames).ok()
                .and_then(|v|bridge::pinned(self.plan,v.as_str()?,parent_tuple)) {
                tuple=next;
            }
        }
