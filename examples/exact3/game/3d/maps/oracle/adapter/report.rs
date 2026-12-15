    out.each(|posed|{
        let owner=g3_native::g3_model_draw_owner(posed.record.sort,posed.record.words[1]).unwrap();
        if owner.status==0 {return None}
        let m=&s.models[owner.detail as usize];
        let plan=g3_native::g3_model_draw_report(&owner,m.first,m.ready,MOVING,a.seeded(SolidsFault::StandInKept),a.seeded(SolidsFault::StandInUnreported)).unwrap();
        let op=plan.status;
        if op==0 {return None}
        let part=plan.detail as usize;
        REPORT
        let matrix=MATRIX;
        if op&1!=0 && matrix.is_none(){
            return solids.place(view,posed).filter(|_|op&2==0);
        }
        let bounds=if op&1!=0 {
            let (l,h)=solids.shapes[owner.completed as usize].1.bounds;
            [[l.x,l.y,l.z],[h.x,h.y,h.z]]
        }else if op&32!=0 {m.parts[part].bounds} else {[[0.;3];2]};
        let mut camera=[0u32;26];
        camera[..16].copy_from_slice(&view.matrix().map(f32::to_bits));
        camera[16..20].copy_from_slice(&view.viewport());
        let mut rect=[0.;5];
        let pose;
        let rows=if let Some(m)=matrix.as_ref(){m.as_ref()?.0.as_flattened()}else{
            let p=solids.drawn(posed);
            let (t,q,s)=(p.translation,p.rotation,p.scale);
            pose=[t.x,t.y,t.z,q.x,q.y,q.z,q.w,s.x,s.y,s.z];
            &pose[..]
        };
        match g3_native::g3_model_draw_box(op&16!=0,matrix.is_some(),bounds.as_flattened(),rows,&camera,&mut rect).unwrap(){
            0=>Some(Placed::new(rect[..4].try_into().unwrap(),rect[4])),
            1=>None,
            _=>unreachable!()
        }
    });
}
