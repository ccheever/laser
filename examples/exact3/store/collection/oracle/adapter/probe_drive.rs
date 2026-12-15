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
// body wait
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
                between.push(Between{before_batch:index+1,event})
            }
        },
        3=>{std::thread::sleep(at.saturating_duration_since(Instant::now()));break at},
        _=>unreachable!()
    }
};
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
