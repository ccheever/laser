pub(super) fn frame<const ENABLED:bool>(s:&mut Sockets<ENABLED>,at:&FrameAt,out:&mut FrameData<'_>){
    let ids:Vec<u64>=s.views.iter().map(|v|u64::from(v.id.0)).collect();
    let v=k::g3_animation_locate(u64::from(at.view.0),&ids).unwrap() as usize;
    let all=|rows:&[Socket]|rows.iter().filter(|r|visible(r.key.0,at.view)).map(|r|r.key.clone()).collect::<Vec<Key>>();
    if v==ids.len(){s.views.push(SocketView{id:at.view,dirty:all(&s.rows),reset:vec![]});}
    for key in std::mem::take(&mut s.fresh_hosts){
        if let Some((before,now))=out.pair(key.0,&key.1,1){s.pose_pair(&key,before,now,at.tick);}
    }
    let plan=|key:&Key,tick:u64,live:bool,playing:bool,queued:bool|{
        k::g3_socket_frame(scope_id(key.0),at.view.0,tick,at.tick.0,live,playing,queued).unwrap()
    };
    let mut candidates=Vec::new();
    for key in &s.pending {
        if plan(key,0,false,false,false)&1!=0{insert(&mut candidates,key.clone());}
    }
    #[cfg(debug_assertions)]
    {assert!(k::g3_motion_note(&mut s.palettes.borrow_mut().book,2,s.pending.len() as u64,0).unwrap());}
    for key in s.playing.iter().chain(s.moving.iter().filter(|k|plan(k,0,true,false,index(&s.playing,*k).is_ok())&16!=0)){
        let h=index(&s.hosts,key).unwrap();
        for child in &s.hosts[h].children {
            #[cfg(debug_assertions)]
            {assert!(k::g3_motion_note(&mut s.palettes.borrow_mut().book,2,1,0).unwrap());}
            if plan(child,0,false,false,false)&1!=0{insert(&mut candidates,child.clone());}
        }
    }
    s.palettes.borrow_mut().frame(at,out);
    for key in &candidates{s.evaluate(key,(at.tick,at.phase));}
    {
        let p=s.palettes.borrow();
        s.playing.retain(|key|{
            let live=p.find(key.0,&key.1);
            plan(key,0,live.is_some(),live.is_some_and(|i|k::g3_playing_find(p.play_index,&p.playing,i as u32).unwrap()),false)&8!=0
        });
    }
    s.pending.retain(|key|plan(key,0,false,false,false)&2!=0);
    s.moving.retain(|key|{
        let host=index(&s.hosts,key).ok();
        plan(key,host.map_or(0,|i|s.hosts[i].tick.0),host.is_some(),false,false)&4!=0
    });
    if out.fresh(){s.views[v].dirty=all(&s.rows);}
    let capacity=s.palettes.borrow().capacity;
    for slot in s.views[v].reset.drain(..) {
        let cmd=k::g3_socket_write(capacity,slot,false,true,false).unwrap();
        if cmd.detail==2{out.write(cmd.remaining as _,cmd.completed,&encoded(None,true));}
    }
    let mut dirty=std::mem::take(&mut s.views[v].dirty);
    for key in dirty.drain(..) {
        let Some(matrix)=s.evaluate(&key,(at.tick,at.phase)) else {continue};
        let slot=s.palettes.borrow().find(key.0,&key.1);
        let cmd=k::g3_socket_write(capacity,slot.unwrap_or_default() as u32,false,false,slot.is_some()).unwrap();
        if cmd.detail==3{
            out.write(cmd.remaining as _,cmd.completed,&encoded(matrix,false));
            #[cfg(debug_assertions)]
            {assert!(k::g3_motion_note(&mut s.palettes.borrow_mut().book,5,1,0).unwrap());}
            out.moving();
        }
    }
    s.views[v].dirty=dirty;
}
