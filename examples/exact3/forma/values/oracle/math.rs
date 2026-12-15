pub(super) fn to_packet(r:&Residual)->Vec<u8>{Packet::pack([r]).bytes}
type Event=(usize,String,(u32,Vec<u8>));
thread_local! { static EVENTS:RefCell<Vec<Event>>=const {RefCell::new(Vec::new())}; }
pub(super) fn depth_trace(tag:usize,n:u32){EVENTS.with_borrow_mut(|v|v.push((tag,String::new(),(n,vec![]))))}
fn note(tag:usize,key:&str,reply:(u32,Vec<u8>)){EVENTS.with_borrow_mut(|v|v.push((tag,key.into(),reply)))}
fn known(w:&str)->bool {
    let answer=matches!(w,"alias"|"-exact-body"|"space.md"|"space.lg");
    note(4,w,(answer as u32,vec![]));answer
}
struct Resolver;
impl fold::Names for Resolver{
    fn named(&mut self,s:&str)->Result<fold::Named,FoldError>{
        use fold::Named as N;
        let val=match s{
            "large"|"extra"=>{
                let mut v=Residual::px(0.);
                for i in 0..128{
                    v=v.plus(Residual::pick(vec![Residual::base("g"),Residual::px(i as f64)],false),1.)
                }
                if s=="extra"{v=v.plus(Residual::base("g"),1.)}
                N::Length(Length::Base(v))
            }
            "n"=>N::Number(3.),"p"=>N::Length(Length::Px(5.)),
            "rel"=>N::Length(Length::Rem(2.)),"em"=>N::Length(Length::Em(1.5)),
            "alias"=>N::Length(Length::Named("space.md".into())),
            "hair"=>N::Length(Length::Named("-exact-hairline".into())),
            "r"=>N::Length(Length::Base(Residual::base("space.md").plus(Residual::base("space.lg"),1.))),
            "caption"=>N::Shadow(Shadows{text:true,list:vec![]}),
            "shade"=>N::Shadow(Shadows{text:false,list:vec![]}),"t"=>N::Duration(1.),
            "f"=>N::Family("nice".into()),"color"=>N::Role("primary".into()),_=>N::Unknown
        };
        note(3,s,shadow_answer(&val));Ok(val)
    }
    fn base(&mut self,s:&str)->bool{
        let yes=s=="space.md"||s=="space.lg";note(5,s,(yes as u32,vec![]));yes
    }
}
fn arbitrary(op:usize,data:&[u8],x:&[u8],out:&[u8]){
    let mut d=vec![];u(&mut d,op);u(&mut d,data.len());d.extend(data);u(&mut d,x.len());d.extend(x);u(&mut d,out.len());d.extend(out);
    for b in d{print!("{b:02x}")}println!()
}
fn emit_math(op:usize,data:&[u8],want:Vec<u8>){
    let mut x=vec![];
    for (tag,s,reply) in EVENTS.take(){
        if tag!=13{
            let mut call=vec![];u(&mut call,tag);call.extend(s.as_bytes());
            arbitrary(op,data,&x,&call)
        }
        qreply(&mut x,reply)
    }
    arbitrary(op,data,&x,&want)
}
fn quantities(){
    let mut samples:BTreeSet<_>=include_str!("../inputs/math.txt").lines().map(str::to_string).collect();
    for key in ["n","p","rel","em","alias","hair","r","shade","t","f","color","space.md","-exact-body","missing"]{
        samples.insert(key.to_owned());samples.insert(format!("calc({key})"));
    }
    for op in [" + "," - "," * "," / "]{
        for a in ["n","p","r","space.md"]{
            for b in ["n","p","r","space.md"]{samples.insert(format!("calc({a}{op}{b})"));}
        }
    }
    for depth in [511,512] {
        let _guards=(0..depth).map(|_|crate::real_bound::deeper().unwrap()).collect::<Vec<_>>();
        let list=css::parse("calc(1)").unwrap();
        let mut data=vec![];qitems(&mut data,&list);
        EVENTS.take();
        let mut out=vec![];
        match measure::number(&list,&mut Resolver){
            Ok(v)=>{u(&mut out,0);u(&mut out,1);out.extend(v.to_le_bytes())}
            Err(e)=>{assert_eq!(e.id,"forma-reference-depth");u(&mut out,12);out.extend(e.message.as_bytes())}
        }
        emit_math(37,&data,out);
    }
    samples.extend(["calc(large)","calc(extra)","calc(large + space.md)","max(large, space.md)"].map(str::to_string));
    for text in samples{
        let list=if text.is_empty(){vec![]}else{css::parse(&text).unwrap()};
        let mut data=vec![];qitems(&mut data,&list);
        for op in 35..=37{
            if op!=36 && (text.contains("large") || text.contains("extra")){continue}
            EVENTS.take();
            let mut out=vec![];
            if op==35{u(&mut out,measure::inferred(&list,&known).map_or(9,|v|v as usize))}
            else{
                let result=if op==36{measure::length(&list,&mut Resolver,&known).map(|l|qlength(&l))}
                           else{measure::number(&list,&mut Resolver).map(|n|(1,n.to_le_bytes().to_vec()))};
                match result{
                    Ok((tag,bytes))=>{u(&mut out,0);u(&mut out,tag as usize);out.extend(bytes)}
                    Err(e)=>{u(&mut out,match e.id{"forma-kind"=>1,"forma-unknown-token"=>2,"forma-syntax"=>6,"forma-length-size"=>8,"forma-var"=>9,_=>panic!("{}",e.id)});out.extend(e.message.as_bytes())}
                }
            }
            emit_math(op,&data,out)
        }
    }
}
