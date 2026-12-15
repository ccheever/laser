    fn append(b:&mut Vec<u8>,op:u32,row:&[u32],text:&[u8])->u32{
        let at=b.len();
        b.resize(at+29+text.len(),0);
        let result=k::ah_gesture_tail(op,row,text,&mut b[at..]).unwrap();
        assert!(result>=0);
        b.truncate(at+result as u32 as usize);
        (result>>32) as u32
    }
    append(buf,0,&[gesture_updates.len() as u32],&[]);
    for (id,spec) in gesture_updates{
        match append(buf,1,&[*id],spec.as_bytes()){
            1=>{gesture_nodes.insert(*id);}
            2=>{gesture_nodes.remove(id);prev_gesture_styles.remove(id);}
            _=>unreachable!()
        }
    }
    append(buf,0,&[removed_gestures.len() as u32],&[]);
    for id in removed_gestures{
        if append(buf,2,&[*id],&[])==2{gesture_nodes.remove(id);prev_gesture_styles.remove(id);}
    }
    if whole{
        gesture_nodes.clear();
        prev_gesture_styles.clear();
        for (id,spec) in gesture_updates{
            if append(&mut Vec::new(),1,&[*id],spec.as_bytes())==1{gesture_nodes.insert(*id);}
        }
    }else{
        for id in removed{gesture_nodes.remove(id);prev_gesture_styles.remove(id);}
    }
    let mut styles=Vec::new();
    #[cfg(exact_native)]
    for &id in gesture_nodes.iter(){
        let Some((g,_))=snapshot.row::<crate::Gesture>(id) else {continue};
        let values=[g.tx,g.ty,g.scale,g.rotate,g.opacity,g.height].map(f32::to_bits);
        let prev=prev_gesture_styles.get(&id).copied().unwrap_or_default();
        let mut row=[0;16];
        row[0]=id;row[1]=g.style_mask as u32;row[2..8].copy_from_slice(&values);
        row[8]=whole as u32;row[9]=prev.0.into();row[10..].copy_from_slice(&prev.1);
        let at=styles.len();
        if append(&mut styles,3,&row,&[])==3{prev_gesture_styles.insert(id,(styles[at+4],values));}
    }
    append(buf,0,&[(styles.len()/29) as u32],&[]);
    buf.extend_from_slice(&styles);
    #[cfg(exact_native)]
    {
        let reorders=snapshot.rows::<exact_scene::Reorder>();
        append(buf,0,&[reorders.len() as u32],&[]);
        for (r,s) in reorders.values(){
            append(buf,4,&[r.node,r.role as u32,r.flags as u32,r.parent_list,r.row_node,r.index,r.id_len],s.as_bytes());
        }
    }
    #[cfg(not(exact_native))]
    append(buf,0,&[0],&[]);
