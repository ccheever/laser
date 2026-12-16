mod k { include!("abi/data.rs"); }
use std::str::from_utf8;
// HAPTICS
// VALIDATOR
struct Request {headers:Vec<(String,String)>}
struct Work {request:Request}
struct Issued {work:Work}
fn conditional(issued:&Issued)->bool {
    // CONDITION
    has_cond
}
#[derive(Clone,Debug,PartialEq,Eq)]
struct SurfaceMessage {target:String,text:String}
struct Window {surface_messages:Vec<SurfaceMessage>}
struct Engine {window:Window}
impl Engine {
    // TRANSFER
}
mod timers { // BOUND
}
#[derive(Copy,Clone,Debug)]
enum Due {Then(usize), Queue(usize), Timer(usize), Poll(usize), LiveTime}
struct Book {changes:Vec<(usize,bool)>}
impl Book {
    fn defer(&mut self,i:usize,value:bool)->bool{
        self.changes.push((i,value));
        i%3!=0
    }
}
struct State {data:Option<Book>}
struct Session<const DATA:bool> {state:Option<State>,items:Vec<(f64,Due,bool)>,next:usize}
impl<const DATA:bool> Session<DATA>{
    fn due(&self)->Option<(f64,Due)> {
        self.items.get(self.next).map(|&(t,d,_)|(t,d))
    }
    // VISIT
}
fn number(d:Due)->(u64,u64) {
    match d {Due::Then(i)=>(0,i as u64),Due::Queue(i)=>(1,i as u64),
        Due::Timer(i)=>(2,i as u64),Due::Poll(i)=>(3,i as u64),Due::LiveTime=>(4,0)}
}
fn visit<const DATA:bool>(items:Vec<(f64,Due,bool)>,through:f64,total:bool,live:bool){
    let mut s=Session::<DATA>{state:Some(State{data:Some(Book{changes:vec![]})}),items,next:0};
    let mut accepted=vec![];
    let completed=s.visit_due_bounded(through,total,|s,t,d|{
        let i=s.next;
        let ok=s.items[i].2;
        if ok && live {accepted.push((i as u64,number(d),t.to_bits()));}
        s.next+=1;
        ok
    });
    let mut f=[0;13];
    let mut rows=vec![];
    let mut op=k::ce_data_visit_begin(&mut f,through.to_bits(),DATA,total,live).unwrap();
    let mut calls=0;
    let mut changes=vec![];
    let mut fired=vec![];
    let mut credit=8*s.items.len()+10;
    while op!=0 {
        assert!(credit>0);
        credit-=1;
        let (a,b,c)=match op{
            1=>s.items.get(calls).map_or((5,0,0),|&(t,d,_)|{let (tag,id)=number(d);(tag,id,t.to_bits())}),
            2=>{
                let (t,d,ok)=s.items[calls];
                assert_eq!(((f[8],f[9]),f[10]),(number(d),t.to_bits()));
                calls+=1;
                ((!ok) as u64,calls as u64-1,0)
            }
            3|4=>{changes.push((f[9] as usize,op==3));((f[9]%3!=0) as u64,0,0)}
            5=>(1,0,0),
            6=>{fired.push((f[11],(f[8],f[9]),f[10]));(0,0,0)}
            7=>{rows.resize(f[6] as usize,0);(0,0,0)}
            _=>panic!("op {op} after {calls}"),
        };
        op=k::ce_data_visit_step(&mut f,&mut rows,op,a,b,c).unwrap();
    }
    assert_eq!((calls,f[7]!=0),(s.next,completed));
    assert_eq!(fired,accepted);
    assert_eq!(changes,s.state.unwrap().data.unwrap().changes);
}

fn rand(seed:&mut u64)->usize {
    *seed^=*seed<<13; *seed^=*seed>>7; *seed^=*seed<<17;
    *seed as usize
}
fn main(){
    let clock_inputs=clocks();
    let (max_ordered,min_ordered)=(ce_ordered_max(),ce_ordered_min());
    let mut seed=0x5ca1ab1e;
    let floats=[0.,-0.,f64::INFINITY,f64::NEG_INFINITY,f64::NAN,f64::from_bits(1),-1.,1.,2.,3.];
    let mut batches=0;
    for &at in &floats {
        for &cutoff in &floats {
            for mode in 0..8 {
                let mut items=vec![];
                for id in 0..64 {
                    let d=match rand(&mut seed)%5 {
                        0=>Due::Then(id),1=>Due::Queue(id),2=>Due::Timer(id),3=>Due::Poll(id),_=>Due::LiveTime
                    };
                    items.push((at,d,rand(&mut seed)%8!=0));
                }
                if mode&1==0 {visit::<true>(items,cutoff,mode&2!=0,mode&4!=0)}
                else {visit::<false>(items,cutoff,mode&2!=0,mode&4!=0)}
                batches+=1;
            }
        }
    }
    for n in 4095..=4097 {
        for &changed in &[false,true] {
            for &total in &[false,true] {
                let mut items=vec![(0.,Due::Timer(7),true);n];
                if changed {items[n-1].0=-0.;}
                visit::<true>(items,0.,total,true);
                batches+=1;
            }
        }
    }
    let names=["ETag","LAST-MODIFIED","If-None-Match","if-modified-since","vary","cache-control","","eTag","content-type"];
    let terms=[""," ","\r\n","*",", *","NO-STORE=0","public, No-Store ","\u{a0}x\u{a0}","a\0b","x\u{7f}","é","a,b"," no-storex ","\t","=\n","🍎","\\","\""];
    let mut stock=Engine{window:Window{surface_messages:vec![]}};
    let mut q=vec![];
    let mut buf=vec![];
    let mut messages=0;
    let mut headers=0;
    let mut invalid=0;
    let mut haptics=0;
    let mut keys=0;
    let mut bytes_seed=54321;
    for i in 0..1_000_000 {
        let mut kind=HAPTIC_KINDS[i%10].as_bytes().to_vec();
        let pos=rand(&mut bytes_seed)%kind.len();
        match (i/10)%6 {
            0=>kind.truncate(pos),
            1=>kind.push((i%256) as u8),
            2=>kind[pos]^=32,
            3=>kind.insert(pos,0),
            4=>kind[pos]=rand(&mut bytes_seed) as u8,
            _=>{}
        }
        let code=from_utf8(&kind).ok().and_then(|s|HAPTIC_KINDS.iter().position(|&n|n==s));
        assert_eq!(k::ce_take_haptics(&kind).unwrap(),code.map_or(255,|v|v as u32),"{i} {kind:?}");
        haptics+=1;
        let key:[u8;32]=std::array::from_fn(|_|rand(&mut bytes_seed) as u8);
        let mut saved=key;
        if i%2!=0 {saved[(i/2)%32]^=1;}
        let slot=if i%3==0 {1}else{0};
        assert_eq!(k::ce_data_revalidate(0,slot,&key,&saved).unwrap(),slot==0 && key==saved,"{i} {key:?} {saved:?}");
        keys+=1;
        let mut h=vec![];
        let mut raw=vec![];
        let mut ends=vec![];
        let count=if i%113==0 {17} else {rand(&mut seed)%5};
        for j in 0..count {
            let name=names[rand(&mut seed)%names.len()].to_owned();
            let value=if j==0 && i%43==0 {"a".repeat(511+i%3)}
                else {format!("{}{}",terms[rand(&mut seed)%terms.len()],terms[rand(&mut seed)%terms.len()])};
            for text in [&name,&value] {raw.extend_from_slice(text.as_bytes());ends.push(raw.len() as u32);}
            h.push((name,value));
        }
        let issued=Issued{work:Work{request:Request{headers:h}}};
        let h=&issued.work.request.headers;
        let mut offsets=[0;2];
        let flags=k::ce_data_headers(&raw,&ends,&mut offsets).unwrap();
        let read=|a:u64|(a!=0).then(||from_utf8(&raw[(a>>32) as usize..(a as u32) as usize]).unwrap().to_owned());
        assert_eq!(flags,forbids_keep(h) as u32 | ((conditional(&issued) as u32)<<1),"headers {i} {h:?}");
        assert_eq!((read(offsets[0]),read(offsets[1])),extract_validators(h),"validators {i} {h:?}");
        headers+=1;
        let first=terms[rand(&mut seed)%terms.len()].as_bytes();
        let mut text=terms[rand(&mut seed)%terms.len()].as_bytes().to_vec();
        if i%7==0 {text.push((i%256) as u8);}
        let valid=from_utf8(&text);
        loop {
            let need=k::ce_data_surface_push(&mut q,&mut buf,first,&text).unwrap();
            if need==u64::MAX {
                assert!(valid.is_err(),"unexpected refusal {i} {text:?}");
                invalid+=1;
                break;
            }
            if need==0 {
                stock.window.surface_messages.push(SurfaceMessage{target:from_utf8(first).unwrap().into(),text:valid.unwrap().into()});
                break;
            }
            q.resize(q.len().max((need>>32) as usize),0);
            buf.resize(buf.len().max(need as u32 as usize),0);
        }
        messages+=1;
        let all=i%31==30 || i==999999;
        if all || rand(&mut seed)%3==0 {
            let expected=if all {stock.take_surface_messages()} else {stock.pop_surface_message().into_iter().collect()};
            let mut out=vec![0;expected.len()+1];
            let n=k::ce_data_surface_drain(&mut q,all,&mut out).unwrap();
            assert_eq!(n as usize,expected.len(),"drain {i}");
            for (p,msg) in out.windows(2).zip(&expected) {
                let mid=(p[1]>>32) as usize;
                assert_eq!(&buf[p[0] as u32 as usize..mid],msg.target.as_bytes(),"target {i}");
                assert_eq!(&buf[mid..p[1] as u32 as usize],msg.text.as_bytes(),"text {i}");
            }
        }
        assert_eq!(k::ce_data_surface_count(&q).unwrap() as usize,stock.window.surface_messages.len(),"queue {i}");
    }
    println!("{{\"keys\":{keys},\"haptics\":{haptics},\"max_ordered\":{max_ordered},\"min_ordered\":{min_ordered},\"clock_inputs\":{clock_inputs},\"visits\":{batches},\"headers\":{headers},\"messages\":{messages},\"invalid_utf8\":{invalid}}}");
}
