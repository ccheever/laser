use col_boundary as k;
use output::render;
struct History {
    shape:Shape,
    rows:usize,
    versions:Vec<u64>,
}
fn durability(strict:bool)->Durability{if strict{Durability::Strict}else{Durability::Relaxed}}
fn count_io(total:&mut FileIo,sample:FileIo){store::sum(total,sample,true,false)}
impl History{
    fn new(shape:Shape,rows:usize)->Self{
        let mut versions=vec![0;rows*3+1];
        assert!(k::col_probe_history(rows.try_into().unwrap(),&mut versions).unwrap());
        Self{shape,rows,versions}
    }
    fn fill(&mut self,engine:&mut Engine<'_,impl Store>){
        let mut h=[0;5];
        loop{
            let action=k::col_probe_fill(&mut h,u32::try_from(self.rows).expect("collection ABI range"),self.shape as u32,false).unwrap();
            self.versions[0]=h[0];
            match action{
                0=>break,
                1=>{apply(engine,&batch(h[0],durability(h[3]!=0),[DeltaEdit::Mark(Mark{span:rows::span(0..self.rows,self.rows),coverage:Coverage::Loaded})]));},
                2=>{
                    let input=batch(h[0],durability(h[3]!=0),(h[1]..h[2]).map(|id|DeltaEdit::Put(self.row(id as usize))));
                    let ack=apply(engine,&input);
                    assert!(k::col_probe_check(0,u32::try_from(input.deltas.len()).expect("collection ABI range"),ack.counts.inserted,0,h[0],ack.seq).unwrap());
                },
                _=>unreachable!()
            }
        }
    }
    fn input(&mut self,edit:Edit,width:usize,index:usize,mode:Durability)->Batch{
        let mut deltas=Vec::with_capacity(width);
        for i in 0..width{
            let mut header=[0;3];
            let id=k::col_probe_version(&mut self.versions,u32::try_from(index).expect("collection ABI range"),u32::try_from(width).expect("collection ABI range"),u32::try_from(i).expect("collection ABI range"),edit as u32,&mut header).unwrap();
            assert_ne!(id,u32::MAX);
            deltas.push(DeltaEdit::Put(Version::project(header).row(self.shape,id as usize)));
        }
        batch(self.versions[0],mode,deltas)
    }
    fn age(&mut self,engine:&mut Engine<'_,impl Store>,edit:Edit){
        let mut state=[0;3];
        for i in 0..{
            if !k::col_probe_age(i,&mut state).unwrap(){break}
            apply(engine,&self.input(edit,state[0]as usize,state[1]as usize,durability(state[2]!=0)));
        }
    }
    fn row(&self,id:usize)->Row{
        let mut header=[0;3];
        assert!(k::col_probe_current(&self.versions,u32::try_from(id).expect("collection ABI range"),&mut header).unwrap());
        Version::project(header).row(self.shape,id)
    }
}
// body edit_once
let(ack,commit)=measured(engine,input);
assert!(k::col_probe_check(edit as u32,u32::try_from(input.deltas.len()).expect("collection ABI range"),ack.counts.edited,ack.counts.identical,input.seq,ack.seq).unwrap());
commit
// body rest
let mut calls=vec![];
loop{
    let more=store.maintain().unwrap();
    calls.push(store.take_maintenance().unwrap());
    match k::col_probe_rest(calls.len()as u64,more).unwrap(){
        0=>return calls,1=>{},_=>panic!("store did not reach rest")
    }
}
// body prepare
let mut initial=open.engine(label.layout);
let mut history=History::new(label.shape,label.rows);
history.fill(&mut initial);
let mut store=Some(initial.into_store());
let mut engine=None;
let mut step=0;
let mut more=false;
loop{
    step=k::col_probe_prepare(step,more).unwrap();
    match step{
        1=>{barrier(store.as_mut().unwrap());},
        2=>{rest(store.as_mut().unwrap());},
        3=>engine=Some(Engine::new(label.layout.schema(),store.take().unwrap()).unwrap()),
        4=>history.age(engine.as_mut().unwrap(),edit),
        5=>more=engine.as_mut().unwrap().maintain().unwrap(),
        6=>{let e=engine.take().unwrap();e.store().take_maintenance();e.store().take_io();return(e,history)},
        _=>unreachable!()
    }
}
// body end_work
let mut io=FileIo::default();
let service=render(30,&[],&[phase,"service"]);
let mut h=[0;2];
for call in calls{
    count_io(&mut io,call.io());
    assert!(k::col_probe_drain(&mut h,output::ns(call.end-call.start)).unwrap());
    let fields=render(21,&[h[0]],&[&output::event(origin,call)]);
    label.line(out,&service,format_args!("{fields}"))?;
}
let fields=render(22,&h,&[&Traffic(io).to_string()]);
label.line(out,&render(30,&[],&[phase,"summary"]),format_args!("{fields}"))
// body visible
let key=rows::key(first);
let mut cursor=[0];
engine.current(lease).unwrap().rows().filter_map(move|item|{
    let code=k::col_probe_visible(&mut cursor,item.at.identity.key==key,u32::try_from(width).expect("collection ABI range")).unwrap();
    (code==2).then_some(&item.row)
})
// body read
let(engine,history)=prepare(open,label,Edit::Field);
drop(engine);
let mut current=None;
let mut h=[0;4];
for step in 0..{
    let action=k::col_probe_read(u32::try_from(label.rows).expect("collection ABI range"),step,&mut h).unwrap();
    let first=h[0]as usize;
    let width=h[1]as usize;
    let name=match width{1=>"point",_=>"window"};
    let phase=render(30,&[],&[["open","cold","warm"][h[2]as usize],name]);
    match action{
        1=>{
            drop(current.take());
            let started=Instant::now();
            let e=open.engine(label.layout);
            let fields=render(23,&[output::ns(started.elapsed())],&[&Traffic(e.store().take_io()).to_string(),&e.store().take_asked().to_string()]);
            label.line(out,&phase,format_args!("{fields}"))?;
            current=Some(e);
        }
        2|3=>{
            let engine=current.as_mut().unwrap();
            let started=Instant::now();
            let(elapsed,io)=if action==2{
                let row=engine.lookup(COLLECTION,&rows::key(first)).unwrap().unwrap();
                let elapsed=started.elapsed();
                let io=engine.store().take_io();
                assert_eq!(row,history.row(first));
                (elapsed,io)
            }else{
                let receipt=engine.open(rows::demand(first,width)).unwrap();
                let elapsed=started.elapsed();
                let io=engine.store().take_io();
                assert!(visible(engine,receipt.lease,first,width).eq((first..first+width).map(|id|history.row(id)).collect::<Vec<_>>().iter()));
                engine.close(receipt.lease).unwrap();
                (elapsed,io)
            };
            let fields=render(24,&[output::ns(elapsed),width as u64],&[&Traffic(io).to_string(),&engine.store().take_asked().to_string()]);
            label.line(out,&phase,format_args!("{fields}"))?;
        }
        4=>{drop(current.take());return reclaim(open,label,first,out)},
        _=>unreachable!()
    }
}
unreachable!()
// body arguments
let mut words=[0;11];
let mut value=&[][..];
loop{
    let command=k::col_probe_args(&mut words,args.len().try_into().unwrap(),value).unwrap();
    match command{
        0=>break,
        100..=110=>value=args[command as usize-100].as_bytes(),
        1=>return Err("choose a directory, mode, backend, shape, layout, session and row count".into()),
        2=>return Err("use layout inline or apart".into()),
        3=>return Err("use native or sqlite".into()),
        4=>return Err("use shape small, large or mixed".into()),
        5=>return Err("SESSION must be a nonnegative integer".into()),
        6=>return Err("use 3000 or 24000 rows".into()),
        7=>return Err("use pace, read or sync with the listed arguments".into()),
        8=>return Err("use edit field, body, resize or same".into()),
        9=>return Err("use width 100, or 1 or 10 for field".into()),
        10=>return Err("use interval 0, 200, 100 or 50 ms".into()),
        11=>return Err("REPLIES must be from 1 to 300".into()),
        _=>unreachable!()
    }
}
let [backend,shape,layout,session,rows,mode,edit,width,interval,count,_]=words;
let edits=match edit{4=>"none",i=>Edit::ALL[i as usize].name()};
let mode=match mode{
    0=>Mode::Pace(Edit::ALL[edit as usize],Schedule{width:width as usize,period:Duration::from_millis(interval),count:count as usize}),
    1=>Mode::Read,2=>Mode::Sync,_=>unreachable!()
};
Ok((Path::new(&args[0]),Label{backend:Backend::ALL[backend as usize],shape:[Shape::Small,Shape::Large,Shape::Mixed][shape as usize],layout:rows::Layout::ALL[layout as usize],session:session as usize,rows:rows as usize,edits},mode))
// body measured
let mut ack=None;
let mut step=0;
loop{
    step=k::col_probe_measure(false,step,true).unwrap();
    match step{
        2=>engine.store().measure(),
        4=>ack=Some(apply(engine,input)),
        5=>return (ack.unwrap(),engine.store().take_commit().expect("apply must offer a byte-store commit")),
        _=>unreachable!()
    }
}
// body barrier
let mut step=0;
loop{
    step=k::col_probe_measure(true,step,true).unwrap();
    match step{
        1=>{store.take_io();},
        2=>store.measure(),
        3=>{store.commit(&Default::default(),exact_store_api::Durability::Strict).unwrap();},
        5=>return store.take_commit().unwrap(),
        _=>unreachable!()
    }
}
// body pace
let (engine,mut history)=prepare(open,label,edit);
let mut handle=Some(engine);
let Schedule{width,period,count}=schedule;
let mut replies=Vec::with_capacity(count);
let mut between=Vec::new();
let mut origin=None;
let mut drain=Vec::new();
let mut cursor=[0;2];
let mut step=0;
let mut result=Ok(());
loop{
    step=k::col_probe_pace(&mut cursor,count as u64,step,result.is_ok()).unwrap();
    match step{
        0|5=>return result,
        1=>{
            let engine=handle.as_mut().unwrap();
            let index=cursor[0] as usize;
            let input=history.input(edit,width,index,Durability::Strict);
            let origin=*origin.get_or_insert_with(Instant::now);
            let mut background_wait_ns=0;
let mut more=true;
let arrival=loop{
    let mut delta=[0];
    let action=k::col_probe_wait(index as u64,output::ns(period),output::ns(origin.elapsed()),more,&mut delta).unwrap();
    let at=origin+Duration::from_nanos(delta[0]);
    match action{
        1=>break at,
        2=>{
            more=engine.maintain().unwrap();
            if let Some(event)=engine.store().take_maintenance(){
                background_wait_ns=k::col_probe_elapsed(delta[0],output::ns(event.end-origin)).unwrap();
                between.push(Between{before_batch:cursor[1] as usize,event})
            }
        },
        3=>{std::thread::sleep(at.saturating_duration_since(Instant::now()));break at},
        _=>unreachable!()
    }
};
            let started=Instant::now();
            let commit=edit_once(engine,&input,edit);
            let reply_ns=k::col_probe_elapsed(output::ns(arrival-origin),output::ns(origin.elapsed())).unwrap();
            replies.push(Reply{arrival,started,reply_ns,commit,background_wait_ns});
        }
        2=>drain=rest(&mut handle.take().unwrap().into_store()),
        3=>result=output::pace(label,out,width,period,origin.unwrap(),&replies,&between),
        4=>result=end_work(label,out,"edit-rest",origin.unwrap(),&drain),
        _=>unreachable!()
    }
}
// body sync
let mut engine=Some(open.engine(label.layout));
engine.as_ref().unwrap().store().take_io();
let mut totals=Totals::default();
let mut pages=Vec::new();
let mut barrier_commit=None;
let mut pending=None;
let mut store=None;
let mut drain=Vec::new();
let mut keys=[0;3];
let mut ns=0;
let mut h=[0;6];
let mut step=0;
let mut result=Ok(());
let started=Instant::now();
loop{
    step=k::col_probe_sync(&mut h,label.rows.try_into().unwrap(),label.shape as u32,step,result.is_ok()).unwrap();
    let index=h[5] as usize;
    match step{
        0|11=>return result,
        1=>{
            let range=h[1] as usize..h[2] as usize;
            let size=range.len();
            let at=Instant::now();
            let commit=page(engine.as_mut().unwrap(),label.shape,range,label.rows,h[0]);
            pending=Some((size,at.elapsed(),commit));
        }
        2=>{
            let e=engine.as_mut().unwrap();
            e.maintain().unwrap();
            let background=e.store().take_maintenance().unwrap();
            let (size,time,commit)=pending.take().unwrap();
            totals.add(&commit);
            count_io(&mut totals.io,background.io());
            pages.push((size,time,commit,background));
        }
        3=>{
            store=Some(engine.take().unwrap().into_store());
            let commit=barrier(store.as_mut().unwrap());
            totals.add(&commit);
            barrier_commit=Some(commit);
        }
        4=>{
            drain=rest(store.as_mut().unwrap());
            for call in &drain{count_io(&mut totals.io,call.io());}
            ns=output::ns(started.elapsed());
            drop(store.take());
        }
        5=>{
            let e=open.engine(label.layout);
            let resumed=e.resume(SOURCE).unwrap();
            assert!(k::col_probe_reopen(resumed.head,pages.len()as u64,label.rows.try_into().unwrap(),&resumed.tokens,&mut keys).unwrap());
            engine=Some(e);
        }
        6=>{
            let id=keys[index] as usize;
            let row=engine.as_ref().unwrap().lookup(COLLECTION,&rows::key(id)).unwrap().unwrap();
            assert_eq!(row,Version::default().row(label.shape,id));
        }
        7=>{
            let (rows,time,commit,background)=&pages[index];
            let mut pair=[0;2];
            assert!(k::col_probe_call(0,index as u64,&mut pair).unwrap());
            let batch=pair[0];
            let fields=render(27,&[batch,*rows as u64,output::ns(*time)],&[&commit.given.to_string(),&Traffic(commit.totals().1).to_string()]);
            result=label.line(out,"first-sync-page",format_args!("{fields}"))
                .and_then(|_|output::calls(label,out,"first-sync-service",batch as usize,started,0,commit))
                .and_then(|_|{
                    let fields=render(28,&[batch],&[&output::event(started,background)]);
                    label.line(out,"first-sync-between-service",format_args!("{fields}"))
                });
        }
        8=>result=output::calls(label,out,"first-sync-barrier",0,started,0,barrier_commit.as_ref().unwrap()),
        9=>result=end_work(label,out,"first-sync-rest",started,&drain),
        10=>{
            let fields=render(29,&[pages.len()as u64,ns],&[&totals.given.to_string(),&Traffic(totals.io).to_string()]);
            result=label.line(out,"first-sync-summary",format_args!("{fields}"));
        }
        _=>unreachable!()
    }
}
